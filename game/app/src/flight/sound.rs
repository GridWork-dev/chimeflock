mod ceremony;
mod contacts;
mod faders;
mod festival;
mod finale;
mod footfalls;
mod gestures;
mod music;
mod outing;
mod paper;
mod release;
mod wind;

use super::levels::Levels;
pub(super) use outing::score_age;

use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

// The engine owns the voice bank, the event transport and the device.
// The client names the cues and decides what each one plays.
use cf_runtime::audio::{
    self, Band, Consumer, ISOLATED, MUTED, Producer, Source, TABLE_SIZE, Weight, sine, unit_byte,
    unit_value, white,
};

type Controls = audio::Transport<Scene>;

/// Scene state the app thread publishes for the next audio callback.
#[derive(Default)]
struct Scene {
    theme: AtomicU8,
    motion: AtomicU32,
    levels: faders::Published,
}
impl Scene {
    fn set_theme(&self, theme: Theme) {
        self.theme.store(theme as u8, Ordering::Relaxed);
    }
    fn theme(&self) -> Theme {
        Theme::ALL[usize::from(self.theme.load(Ordering::Relaxed))]
    }
    fn set_motion(&self, speed: f32, vertical: f32, scatter: f32) {
        self.motion
            .store(motion(speed, vertical, scatter), Ordering::Relaxed);
    }
    fn motion(&self) -> Motion {
        Motion::from_word(self.motion.load(Ordering::Relaxed))
    }
}

type Strike = audio::Strike<Cue>;
type Voice = audio::Voice<Cue>;

// A charged relaunch through the inside turn can overlap 63 voices.
// A feint takes five more slots and a simultaneous repair takes three.
const VOICES: usize = 72;
const VOICE_SEED: u32 = 0x75c0_5341;
const RING_PHRASE: [f32; 8] = [392.0, 440.0, 523.25, 587.33, 659.25, 587.33, 523.25, 440.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Cue {
    Step,
    Jump,
    Split,
    Recall,
    WingFirst,
    WingSecond,
    WingHome,
    Land,
    LightLand,
    Ring,
    Complete,
    Reset,
    Hoof,
    Graze,
    Answer,
    Interrupt,
    Pulse,
    Stumble,
    Strike,
    Plant,
    Lead,
    Charge,
    Sweep,
    Meet,
    Shell,
    Close,
    Trust,
    Crack,
    Carry,
    LaunchReady,
    Wingbeat,
    Focus,
    Confirm,
    Jade,
    ShellChime,
    Check,
    Feint,
    CarpDive,
    CarpTurn,
    CarpLantern,
    CarpLost,
    CarpTrust,
    Ticket,
    Singer,
    Rope,
    Moon,
    Fold,
    Thread,
    Shoal,
    Slack,
    Spill,
    Bend,
    Mend,
    Favor,
    Boat,
    FanLow,
    FanHigh,
    FanDive,
    Brace,
    Silk,
    RecallOpen,
    LowCheck,
    DanceJoin,
    DanceFirst,
    DanceSecond,
    OxEcho,
    SquareEcho,
    DanceLeap,
    DanceHome,
    DanceBow,
    DanceEnd,
    // A performance direction for the existing bell, outside the audition list.
    SoloBell,
    #[cfg(feature = "dev-viewer")]
    BatFold,
    #[cfg(feature = "dev-viewer")]
    BatHome,
}

impl Cue {
    /// Use the accepted pivot at contact. A live audio callback may read
    /// the cue before the next frame has published its background theme.
    pub(super) fn sweep_travel(interrupted: bool) -> f32 {
        if interrupted { 0.56 } else { 1. }
    }

    fn decode(id: u8) -> Option<Self> {
        match id {
            n if n == Self::SoloBell as u8 => Some(Self::SoloBell),
            #[cfg(feature = "dev-viewer")]
            n if n == Self::BatFold as u8 => Some(Self::BatFold),
            #[cfg(feature = "dev-viewer")]
            n if n == Self::BatHome as u8 => Some(Self::BatHome),
            _ => Self::ALL.get(usize::from(id)).copied(),
        }
    }

    pub const ARRIVALS: [Self; 3] = [Self::WingFirst, Self::WingSecond, Self::WingHome];
    pub(super) const ALL: [Self; 71] = [
        Self::Step,
        Self::Jump,
        Self::Split,
        Self::Recall,
        Self::WingFirst,
        Self::WingSecond,
        Self::WingHome,
        Self::Land,
        Self::LightLand,
        Self::Ring,
        Self::Complete,
        Self::Reset,
        Self::Hoof,
        Self::Graze,
        Self::Answer,
        Self::Interrupt,
        Self::Pulse,
        Self::Stumble,
        Self::Strike,
        Self::Plant,
        Self::Lead,
        Self::Charge,
        Self::Sweep,
        Self::Meet,
        Self::Shell,
        Self::Close,
        Self::Trust,
        Self::Crack,
        Self::Carry,
        Self::LaunchReady,
        Self::Wingbeat,
        Self::Focus,
        Self::Confirm,
        Self::Jade,
        Self::ShellChime,
        Self::Check,
        Self::Feint,
        Self::CarpDive,
        Self::CarpTurn,
        Self::CarpLantern,
        Self::CarpLost,
        Self::CarpTrust,
        Self::Ticket,
        Self::Singer,
        Self::Rope,
        Self::Moon,
        Self::Fold,
        Self::Thread,
        Self::Shoal,
        Self::Slack,
        Self::Spill,
        Self::Bend,
        Self::Mend,
        Self::Favor,
        Self::Boat,
        Self::FanLow,
        Self::FanHigh,
        Self::FanDive,
        Self::Brace,
        Self::Silk,
        Self::RecallOpen,
        Self::LowCheck,
        Self::DanceJoin,
        Self::DanceFirst,
        Self::DanceSecond,
        Self::OxEcho,
        Self::SquareEcho,
        Self::DanceLeap,
        Self::DanceHome,
        Self::DanceBow,
        Self::DanceEnd,
    ];
}

impl From<Cue> for u8 {
    fn from(cue: Cue) -> Self {
        cue as u8
    }
}

impl Weight for Cue {
    // Let a quiet bell mode outlive a loud footstep, then yield as it
    // decays. The weights only affect admission at capacity.
    fn weight(self) -> f32 {
        match self {
            Cue::Answer | Cue::Graze | Cue::Strike | Cue::Meet | Cue::DanceBow => 8.,
            Cue::Brace
            | Cue::Silk
            | Cue::Mend
            | Cue::Rope
            | Cue::Moon
            | Cue::Fold
            | Cue::Thread
            | Cue::Shoal => 3.,
            Cue::Check | Cue::LowCheck | Cue::Feint | Cue::CarpTurn | Cue::CarpTrust => 2.,
            Cue::Step => 0.25,
            _ => 1.,
        }
    }
}

/// A scene changes the instrumentation. Events still land at the instant
/// the simulation sends them. Study leaves the original exercises unscored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Theme {
    #[default]
    Study,
    Aviary,
    Street,
    Square,
    Charge,
    Sweep,
    Bow,
    Garden,
    Canal,
    Home,
    Parade,
    Inside,
    CanalSong,
    Opera,
    OperaScore,
    Gather,
    Dance,
    Chorus,
    Coda,
}

impl Theme {
    const ALL: [Self; 19] = [
        Self::Study,
        Self::Aviary,
        Self::Street,
        Self::Square,
        Self::Charge,
        Self::Sweep,
        Self::Bow,
        Self::Garden,
        Self::Canal,
        Self::Home,
        Self::Parade,
        Self::Inside,
        Self::CanalSong,
        Self::Opera,
        Self::OperaScore,
        Self::Gather,
        Self::Dance,
        Self::Chorus,
        Self::Coda,
    ];
}

const OPERA_BPM: u32 = 72;
// Three and four eighths from the west catch. Both the stagehand and the
// sound use the pull as their origin, independent of the current bar.
pub(super) const SCORE_TAPS: [f32; 2] = [90. / OPERA_BPM as f32, 120. / OPERA_BPM as f32];

pub(super) struct Sound {
    controls: Arc<Controls>,
    stream: Option<audio::Output>,
    // The app thread is the only producer. The audio thread owns its own read cursor.
    producer: Producer,
}

impl Sound {
    pub fn new() -> Self {
        let (controls, producer, consumer) = Controls::live();
        let controls = Arc::new(controls);
        let stream = audio::start(&controls, consumer, Mixer::new);
        Self {
            controls,
            stream,
            producer,
        }
    }

    pub fn play(&self, cue: Cue, strength: f32, pan: f32) {
        if self.available() {
            self.controls.push(&self.producer, cue, strength, pan);
        }
    }

    pub fn motion(&self, speed: f32, vertical: f32, scatter: f32) {
        self.controls.host().set_motion(speed, vertical, scatter);
    }
    pub(super) fn transition(&self, muted: bool, isolated: bool, flush: bool) {
        self.controls
            .transition(&self.producer, muted, isolated, flush);
    }
    pub fn theme(&self, theme: Theme) {
        self.controls.host().set_theme(theme);
    }
    /// Publish before a transition opens the room, so its first sample
    /// already plays at these levels.
    pub fn levels(&self, levels: Levels) {
        self.controls.host().levels.set(levels);
    }

    pub fn available(&self) -> bool {
        self.stream.is_some() && !self.controls.failed()
    }
}

fn motion(speed: f32, vertical: f32, scatter: f32) -> u32 {
    u32::from(unit_byte(speed / 32.0))
        | (u32::from(unit_byte(vertical / 18.0)) << 8)
        | (u32::from(unit_byte(-vertical / 26.0)) << 16)
        | (u32::from(unit_byte(scatter)) << 24)
}

#[derive(Clone, Copy, Default)]
struct Motion {
    speed: f32,
    climb: f32,
    dive: f32,
    scatter: f32,
}

impl Motion {
    fn from_word(word: u32) -> Self {
        let [speed, climb, dive, scatter] = word.to_le_bytes();
        Self {
            speed: unit_value(speed),
            climb: unit_value(climb),
            dive: unit_value(dive),
            scatter: unit_value(scatter),
        }
    }

    fn follow(&mut self, target: Self, rate: f32) {
        self.speed += (target.speed - self.speed) * rate;
        self.climb += (target.climb - self.climb) * rate;
        self.dive += (target.dive - self.dive) * rate;
        self.scatter += (target.scatter - self.scatter) * rate;
    }
}

// Short, unequal reflections from the two rows of eaves. Only voices feed
// the taps. Every delayed copy dies after one pass, avoiding extra chimes.
struct Reflections {
    history: Box<[[f32; 2]]>,
    taps: [usize; 4],
    position: usize,
    filled: usize,
    filter: [f32; 2],
    rate: f32,
}

impl Reflections {
    fn new(hz: u32) -> Self {
        let taps = [0.031, 0.047, 0.078, 0.113].map(|t| ((t * hz as f32) as usize).max(1));
        Self {
            history: vec![[0.; 2]; taps[3] + 1].into_boxed_slice(),
            taps,
            position: 0,
            filled: 0,
            filter: [0.; 2],
            rate: 1. - (-TAU * 3900. / hz as f32).exp(),
        }
    }
    fn clear(&mut self) {
        self.filled = 0;
        self.filter = [0.; 2];
    }
    fn sample(&mut self, dry: [f32; 2]) -> [f32; 2] {
        let len = self.history.len();
        let [a, b, c, d] = self.taps.map(|delay| {
            if self.filled < delay {
                [0.; 2]
            } else {
                self.history[(self.position + len - delay) % len]
            }
        });
        for (filtered, input) in self.filter.iter_mut().zip(dry) {
            *filtered += self.rate * (input - *filtered);
        }
        self.history[self.position] = self.filter;
        self.position = (self.position + 1) % len;
        self.filled = (self.filled + 1).min(len);
        [
            dry[0] + a[1] * 0.153 + b[0] * 0.075 - c[0] * 0.082 + d[1] * 0.043,
            dry[1] + b[0] * 0.146 + a[1] * 0.067 + c[1] * 0.065 - d[0] * 0.051,
        ]
    }
}

impl audio::Render<Scene> for Mixer {
    fn render<T: audio::Sample + audio::FromSample<f32>>(
        &mut self,
        controls: &Controls,
        consumer: &mut Consumer,
        output: &mut [T],
        channels: usize,
    ) {
        Mixer::render(self, controls, consumer, output, channels);
    }
}

struct Mixer {
    seconds_per_sample: f32,
    music: music::Music,
    sine: audio::Table,
    voices: [Voice; VOICES],
    retiring: [f32; 2],
    wind: wind::Wind,
    reflections: Reflections,
    release: release::Release,
    faders: faders::Faders,
    rng: u32,
    frame: u64,
    ring_at: Option<u64>,
    ring_note: usize,
    mode: u32,
    cut: u32,
    bed_level: f32,
    solo_frames: u32,
}

impl Mixer {
    fn new(sample_rate: u32) -> Self {
        let seconds_per_sample = 1.0 / sample_rate as f32;
        Self {
            seconds_per_sample,
            music: music::Music::new(sample_rate),
            sine: audio::table(),
            voices: [Voice::SILENT; VOICES],
            retiring: [0.; 2],
            wind: wind::Wind::new(seconds_per_sample),
            reflections: Reflections::new(sample_rate),
            release: release::Release::new(sample_rate),
            faders: faders::Faders::new(seconds_per_sample),
            rng: VOICE_SEED,
            frame: 0,
            ring_at: None,
            ring_note: 0,
            mode: 0,
            cut: 0,
            bed_level: 0.0,
            solo_frames: 0,
        }
    }

    fn render<T: audio::Sample + audio::FromSample<f32>>(
        &mut self,
        controls: &Controls,
        consumer: &mut Consumer,
        output: &mut [T],
        channels: usize,
    ) {
        if controls.failed() {
            output.fill(T::EQUILIBRIUM);
            return;
        }

        self.receive(controls, consumer);
        let motion = controls.host().motion();
        let muted = self.mode & MUTED != 0;
        audio::interleave(output, channels, || self.sample(motion, muted));
    }

    fn receive(&mut self, controls: &Controls, consumer: &mut Consumer) {
        // Bound the drain to the producer's published cursor at buffer start.
        let (pending, mode, cut) = controls.published(consumer);
        let theme = controls.host().theme();
        self.faders.aim(controls.host().levels.get());
        if mode & MUTED != 0 || self.frame == 0 {
            self.faders.jump();
        }
        if mode != self.mode {
            // A second listen in rain replaces the foreground alone. Leave
            // the bed at full level and on the very same sample of rain.
            let keep_rain = (mode | self.mode) & (MUTED | ISOLATED) == 0
                && theme == Theme::Study
                && self.music.theme == theme
                && self.wind.settled();
            self.solo_frames = 0;
            self.release.begin(keep_rain);
            self.voices.fill(Voice::SILENT);
            self.retiring = [0.; 2];
            self.ring_at = None;
            self.reflections.clear();
            if !keep_rain {
                self.faders.jump();
                // Menu navigation has its own voices while the world stops.
                // A live mute keeps the simulation moving, so discard any
                // pending reply instead of playing it late on unmute.
                // A menu can also open and close between two callbacks.
                // Keep the reply unless this callback skips live music
                // (mute outside a menu) or receives an explicit cut.
                let keep_reply = cut == self.cut && mode & (MUTED | ISOLATED) != MUTED;
                self.music.clear(keep_reply);
                if cut != self.cut {
                    // Seek and loop from the same first downbeat and gust.
                    // A simple pause keeps the beat where it stopped.
                    self.music.rewind();
                    self.wind = wind::Wind::new(self.seconds_per_sample);
                    self.rng = VOICE_SEED;
                } else {
                    self.wind.reset();
                }
                self.bed_level = 0.;
            }
            self.cut = cut;
            self.mode = mode;
        }

        if mode & ISOLATED == 0 {
            if self.music.theme.in_finale() && !theme.in_finale() {
                // An arch can take us out mid-answer. Leave the scheduled
                // steps and the shared bell behind in the Square.
                for voice in &mut self.voices {
                    if matches!(
                        voice.cue(),
                        Some(Cue::OxEcho | Cue::SquareEcho | Cue::DanceHome | Cue::DanceBow)
                    ) {
                        voice.release(self.seconds_per_sample / 0.009);
                    }
                }
            }
            self.music.visit(theme);
        }
        for _ in 0..pending {
            let Some(event) = controls.next_event(consumer) else {
                break;
            };
            if mode & MUTED == 0
                && event.mode == mode
                && let Some(cue) = Cue::decode(event.cue)
            {
                self.cue(cue, event.strength, event.pan);
            }
        }
        controls.mark_read(consumer);
    }

    fn sample(&mut self, target: Motion, muted: bool) -> [f32; 2] {
        self.frame = self.frame.wrapping_add(1);
        if muted {
            return self.release.mix([0.; 2], [0.; 2]);
        }

        // Even in overload, taper any displaced waveform from its last
        // sample before it reaches the echo taps. No extra oscillator bank.
        let dry = audio::mix(
            &mut self.voices,
            &mut self.retiring,
            &self.sine,
            &mut self.rng,
            self.seconds_per_sample,
        );
        let [effects, ambience, music] = self.faders.sample();
        let voices = self.reflections.sample(dry).map(|voice| voice * effects);
        let bed = if self.mode & ISOLATED == 0 {
            // The player may strike immediately after opening the room.
            // Only the weather and score fade in, never the new transient.
            self.bed_level = (self.bed_level + self.seconds_per_sample / 0.014).min(1.);
            if self.solo_frames > 0 {
                self.solo_frames -= 1;
                self.bed_level = 0.;
            }
            let weather = self.wind.sample(target, self.music.rain, &self.sine);
            let score = self.music.sample(&self.sine);
            std::array::from_fn(|ear| {
                self.bed_level * (weather[ear] * ambience + score[ear] * music)
            })
        } else {
            [0.; 2]
        };
        self.release.mix(voices, bed)
    }

    fn room(&self) -> Theme {
        if self.mode & ISOLATED == 0 {
            self.music.theme
        } else {
            Theme::Study
        }
    }

    fn cue(&mut self, cue: Cue, strength: f32, pan: f32) {
        if matches!(cue, Cue::SoloBell) {
            self.release.begin(false);
            self.voices.fill(Voice::SILENT);
            self.retiring = [0.; 2];
            self.reflections.clear();
            self.solo_frames =
                (60. / (Theme::Charge.bpm() as f32 * self.seconds_per_sample)).round() as u32;
        } else if self.solo_frames > 0 {
            return;
        }
        // The shorter check still earns the same reply from the band.
        let accent = if cue == Cue::LowCheck {
            Cue::Check
        } else {
            cue
        };
        self.music.duck(accent);
        self.wind.make_room(accent);
        let hit = Strike {
            cue,
            delay: 0.0,
            gain: 0.5 + strength * 0.5,
            pan,
        };
        match cue {
            Cue::Lead => self.lead(hit),
            Cue::Charge => self.charge(hit),
            Cue::Sweep => self.sweep(hit, strength),
            Cue::Meet => self.meet(hit),
            Cue::Shell => self.shell(hit, strength),
            Cue::Close => self.fold(hit),
            Cue::Jade => self.eave(hit, false),
            Cue::ShellChime => self.eave(hit, true),
            Cue::Trust => self.trust(hit),
            Cue::Crack => self.crack(hit),
            Cue::Carry => self.carry(hit),
            Cue::LaunchReady => self.taut(hit),
            Cue::Wingbeat => self.downstroke(hit),
            Cue::Focus => self.paper(hit),
            Cue::Confirm => self.seal(hit),
            Cue::Step => self.step(hit, strength),
            Cue::Jump => {
                self.drum(hit.layer(0.15, 0.0, 0.0), 106.0, 48.0, 0.055);
                self.tone(hit.layer(0.067, 0.016, 0.0), 294.0, -76.0, 0.006, 0.066);
                self.friction(
                    hit.layer(0.23, 0.019, 0.0),
                    [320.0, 1900.0],
                    [0.029, 0.075],
                    0.0,
                );
            }
            Cue::Split => self.unfurl(hit, strength),
            #[cfg(feature = "dev-viewer")]
            Cue::BatFold => {
                // Two tiny descending chirps, the second further away.
                for (delay, gain, side) in [(0., 0.062, -0.22), (0.047, 0.039, 0.24)] {
                    self.tone(hit.layer(gain, delay, side), 2310., -1130., 0.002, 0.014);
                }
                self.friction(hit.layer(0.15, 0., 0.), [870., 4200.], [0.005, 0.026], 0.);
            }
            #[cfg(feature = "dev-viewer")]
            Cue::BatHome => {
                // Soft cloth snapping shut over a low, rising squeak.
                self.friction(hit.layer(0.29, 0., 0.), [210., 1580.], [0.012, 0.027], 38.);
                self.tone(hit.layer(0.059, 0.009, 0.), 510., 620., 0.004, 0.022);
            }
            Cue::Recall => {
                // One inward breath. The flight rules own the number and timing
                // of answers, including a call cut short by a second slip.
                self.tone(hit.layer(0.057, 0., 0.), 415., 128., 0.005, 0.026);
                self.friction(hit.layer(0.35, 0., 0.), [360., 3300.], [0.021, 0.025], 0.);
                self.friction(
                    hit.layer(0.22, 0.013, -0.21),
                    [190., 1200.],
                    [0.015, 0.026],
                    0.,
                );
            }
            Cue::WingFirst => self.arrival(hit, 739.99, 0.033),
            Cue::WingSecond => self.arrival(hit, 987.77, 0.030),
            Cue::WingHome => self.arrival(hit, 1318.51, 0.039),
            Cue::LightLand => self.light_land(hit),
            Cue::Land => self.land(hit, strength),
            Cue::Ring => {
                let gap = self
                    .ring_at
                    .map_or(u64::MAX, |at| self.frame.wrapping_sub(at));
                if gap as f32 * self.seconds_per_sample > 2.2 {
                    self.ring_note = 0;
                }
                let pitch = RING_PHRASE[self.ring_note];
                self.ring_note = (self.ring_note + 1) % RING_PHRASE.len();
                self.ring_at = Some(self.frame);
                self.bronze(hit.layer(0.23, 0.0, 0.0), pitch);
            }
            Cue::Complete => {
                // Give the sixth strike a deeper body. Its bloom must leave
                // room for the next player input, even an immediate recall.
                self.tone(hit.layer(0.128, 0., -0.25), 293.66, 4., 0.007, 0.19);
                self.tone(hit.layer(0.09, 0.004, 0.26), 440.7, 3., 0.009, 0.23);
                self.tone(hit.layer(0.039, 0.012, 0.), 884.2, 0., 0.012, 0.152);
                self.ring_at = None;
            }
            Cue::Reset => {
                self.friction(
                    hit.layer(0.19, 0.0, 0.0),
                    [240.0, 1500.0],
                    [0.026, 0.094],
                    0.0,
                );
                self.drum(hit.layer(0.19, 0.032, 0.0), 72.0, 21.0, 0.078);
                self.tone(hit.layer(0.060, 0.048, 0.0), 196.0, 20.0, 0.012, 0.10);
                self.ring_at = None;
            }
            Cue::Hoof => {
                // The two steps share a shoulder. A split toe lands just
                // after each heel and the second step carries more weight.
                for (delay, gain, pitch) in [(0., 0.83, 149.), (0.174, 1., 121.)] {
                    let step = hit.layer(gain, delay, 0.);
                    self.tone(step.layer(0.20, 0., 0.), pitch, 54., 0.0016, 0.034);
                    self.tone(step.layer(0.11, 0.003, 0.), pitch * 2.67, 20., 0.001, 0.018);
                    self.tone(
                        step.layer(0.096, 0.019, 0.),
                        pitch * 4.1,
                        29.,
                        0.0007,
                        0.011,
                    );
                    self.friction(step.layer(0.51, 0., 0.), [170., 2500.], [0.001, 0.016], 0.);
                    self.friction(
                        step.layer(0.24, 0.011, 0.),
                        [120., 900.],
                        [0.006, 0.037],
                        0.,
                    );
                }
                // The yoke strains just after the second step.
                self.tone(hit.layer(0.059, 0.208, 0.), 351., -58., 0.018, 0.058);
                self.tone(hit.layer(0.026, 0.213, 0.), 985., -41., 0.022, 0.057);
                self.friction(
                    hit.layer(0.19, 0.203, 0.),
                    [520., 2350.],
                    [0.013, 0.052],
                    15.,
                );
            }
            Cue::Plant => {
                // The weight shift sinks into the paving before the low wave.
                self.tone(hit.layer(0.18, 0., 0.), 111., 51., 0.002, 0.067);
                self.tone(hit.layer(0.104, 0.007, 0.), 218., 21., 0.005, 0.046);
                self.tone(hit.layer(0.054, 0.01, 0.), 712., -9., 0.002, 0.03);
                self.friction(hit.layer(0.40, 0., 0.), [141., 1630.], [0.001, 0.023], 0.);
                self.friction(hit.layer(0.20, 0.025, 0.), [122., 750.], [0.004, 0.074], 0.);
            }
            Cue::Graze => self.graze(hit),
            Cue::Answer | Cue::SoloBell => self.ox_bell(hit),
            Cue::Interrupt => self.check_stride(hit),
            Cue::Pulse => {
                // A soft front and a low swell. The upper pair spreads out
                // after the center has sounded, leaving the warning audible in mono.
                self.tone(hit.layer(0.084, 0., 0.), 294., -12., 0.014, 0.089);
                self.tone(hit.layer(0.24, 0., 0.), 98., -19., 0.098, 0.221);
                self.tone(hit.layer(0.11, 0.019, 0.), 195.2, -15., 0.079, 0.192);
                for side in [-1., 1.] {
                    self.tone(
                        hit.layer(0.064, 0.042, side * 0.63),
                        249. + side * 1.7,
                        0.,
                        0.112,
                        0.169,
                    );
                    self.friction(
                        hit.layer(0.21, 0.058, side * 0.71),
                        [100., 1390.],
                        [0.083, 0.115],
                        0.,
                    );
                }
            }
            Cue::Stumble => self.chip(hit),
            Cue::Strike => self.sleeve(hit),
            Cue::Check | Cue::LowCheck => self.sleeve_check(hit),
            Cue::RecallOpen => self.recall_open(hit),
            Cue::Feint => self.feint(hit),
            Cue::CarpDive => self.carp_glide(hit, false),
            Cue::CarpTurn => self.carp_glide(hit, true),
            Cue::CarpLantern => self.lantern(hit),
            Cue::CarpLost => self.carp_lost(hit),
            Cue::CarpTrust => self.carp_trust(hit),
            Cue::Ticket => self.ticket(hit),
            Cue::Singer => self.singer(hit),
            Cue::Rope => self.rigging(hit, false),
            Cue::Moon => self.rigging(hit, true),
            Cue::Fold => self.weaver(hit),
            Cue::Thread => self.thread(hit),
            Cue::Shoal => self.shoal(hit),
            Cue::Slack => self.unravel(hit, false),
            Cue::Spill => self.unravel(hit, true),
            Cue::Bend => self.bend(hit),
            Cue::Mend => self.mend(hit),
            Cue::Favor => self.favor(hit),
            Cue::Boat => self.boat(hit),
            Cue::FanLow => self.rain_fan(hit, 440.),
            Cue::FanHigh => self.rain_fan(hit, 659.25),
            Cue::FanDive => self.rain_fan(hit, 587.33),
            Cue::Brace => self.reel(hit, false),
            Cue::Silk => self.reel(hit, true),
            Cue::DanceJoin => self.join_ring(hit),
            Cue::DanceFirst | Cue::DanceSecond => self.sole(hit, cue == Cue::DanceSecond),
            Cue::OxEcho | Cue::SquareEcho => self.echo(hit, cue == Cue::SquareEcho),
            Cue::DanceLeap => self.lift(hit),
            Cue::DanceHome => self.replies(hit),
            Cue::DanceBow => self.bow(hit),
            Cue::DanceEnd => self.depart(hit),
        }
    }

    fn arrival(&mut self, hit: Strike, pitch: f32, decay: f32) {
        // A short pitched barb inside each real flutter. Three different
        // registers carry arrival order even when both channels are summed.
        self.tone(
            hit.layer(0.114, 0., 0.),
            pitch,
            -pitch * 0.068,
            0.003,
            decay,
        );
        self.tone(
            hit.layer(0.038, 0.002, 0.),
            pitch * 2.036,
            -pitch * 0.095,
            0.002,
            0.016,
        );
        self.friction(hit.layer(0.43, 0., 0.), [170., 1950.], [0.005, 0.032], 0.);
        self.friction(
            hit.layer(0.21, 0.016, 0.14),
            [950., 5100.],
            [0.007, 0.022],
            13.,
        );
    }

    fn drum(&mut self, strike: Strike, pitch: f32, bend: f32, decay: f32) {
        self.tone(strike, pitch, bend, 0.004, decay);
        self.tone(
            strike.layer(0.29, 0.0, 0.0),
            pitch * 1.81,
            bend,
            0.002,
            decay * 0.33,
        );
    }

    fn ceramic(&mut self, strike: Strike, pitch: f32) {
        self.tone(strike, pitch, 0.0, 0.002, 0.026);
        self.tone(
            strike.layer(0.52, 0.0, 0.0),
            pitch * 1.683,
            0.0,
            0.001,
            0.014,
        );
        self.tone(
            strike.layer(0.22, 0.0, 0.0),
            pitch * 2.49,
            0.0,
            0.001,
            0.008,
        );
    }

    fn bronze(&mut self, strike: Strike, pitch: f32) {
        self.tone(strike, pitch, 0.0, 0.003, 0.245);
        // A rim hit has a bright inharmonic edge and a slower beating pair.
        self.tone(
            strike.layer(0.21, 0.002, 0.21),
            pitch * 1.012,
            0.,
            0.008,
            0.177,
        );
        self.tone(
            strike.layer(0.218, 0., -0.13),
            pitch * 4.064,
            9.,
            0.001,
            0.056,
        );
        self.tone(
            strike.layer(0.149, 0., 0.21),
            pitch * 5.393,
            12.,
            0.001,
            0.033,
        );
        self.friction(
            strike.layer(0.56, 0., 0.),
            [920., 6300.],
            [0.0008, 0.014],
            0.,
        );
        self.tone(
            strike.layer(0.46, 0.0, 0.0),
            pitch * 1.499,
            0.0,
            0.003,
            0.151,
        );
        self.tone(
            strike.layer(0.29, 0.0, 0.0),
            pitch * 2.117,
            0.0,
            0.002,
            0.099,
        );
        self.tone(
            strike.layer(0.21, 0.0, 0.0),
            pitch * 2.821,
            0.0,
            0.002,
            0.047,
        );
        // A softer, offset reflection across the wet square.
        self.tone(
            strike.layer(0.19, 0.051, -strike.pan * 1.4),
            pitch * 1.003,
            0.0,
            0.019,
            0.17,
        );
    }

    fn tone(&mut self, strike: Strike, pitch: f32, bend: f32, attack: f32, decay: f32) {
        let source = Source::mode(self.seconds_per_sample, pitch, bend);
        self.add(strike, attack, decay, source);
    }

    fn friction(&mut self, strike: Strike, band: [f32; 2], envelope: [f32; 2], flutter: f32) {
        let phase = (white(&mut self.rng) + 1.0) * 0.5;
        let source = Source::friction(self.seconds_per_sample, band, phase, flutter);
        self.add(strike, envelope[0], envelope[1], source);
    }

    fn add(&mut self, strike: Strike, attack: f32, decay: f32, source: Source) {
        let voice = Voice::new(strike, attack, decay, source, self.seconds_per_sample);
        audio::admit(&mut self.voices, &mut self.retiring, voice);
    }
}

#[cfg(any(feature = "dev-viewer", test))]
/// Offline counterpart of the output device. It gives a recorded clip the same
/// samples every time.
pub(super) struct Score {
    mixer: Mixer,
    controls: Controls,
    producer: Producer,
    consumer: Consumer,
}
#[cfg(any(feature = "dev-viewer", test))]
impl Score {
    pub fn new() -> Self {
        let (controls, producer, consumer) = Controls::new();
        Self {
            mixer: Mixer::new(48_000),
            controls,
            producer,
            consumer,
        }
    }
    pub fn play(&self, cue: Cue, weight: f32, pan: f32) {
        self.controls.push(&self.producer, cue, weight, pan);
    }
    pub fn theme(&self, theme: Theme) {
        self.controls.host().set_theme(theme);
    }
    #[cfg(test)]
    pub(super) fn levels(&self, levels: Levels) {
        self.controls.host().levels.set(levels);
    }

    pub(super) fn solo(&self, isolated: bool) {
        let muted = self.controls.mode() & MUTED != 0;
        self.controls
            .transition(&self.producer, muted, isolated, false);
    }
    pub fn mix(&mut self, speed: f32, rise: f32, scatter: f32, output: &mut [f32]) {
        self.controls.host().set_motion(speed, rise, scatter);
        self.mixer
            .render(&self.controls, &mut self.consumer, output, 2);
    }
}

#[cfg(test)]
mod tests {
    mod contacts;
    mod festival;
    mod finale;
    mod gestures;
    mod levels;
    mod night;
    mod outing;
    mod pressure;
    mod transition;
    use super::*;
    use cf_runtime::audio::{NEXT_GENERATION, QUEUE_SIZE};

    pub(super) const RATE: u32 = 48_000;
    // Allow less than three milliseconds to taper the previous output.
    // The rest of any isolated or muted buffer must be exactly silent.
    pub(super) const AFTER_RELEASE: usize = 2 * 3 * RATE as usize / 1000;

    pub(super) fn assert_released(buffer: &[f32]) {
        assert!(buffer.len() > AFTER_RELEASE);
        assert!(buffer[AFTER_RELEASE..].iter().all(|v| *v == 0.));
    }

    #[test]
    fn double_turn_bell_has_a_single_beat_to_itself() {
        let mut score = Score::new();
        score.theme(Theme::Charge);
        score.play(Cue::SoloBell, 1., 0.);
        score.play(Cue::Hoof, 1., 0.);
        let beat = (48_000_f32 * 60. / 112.).round() as usize;
        let mut audio = vec![0.; 2 * beat];
        score.mix(12., 0., 0.5, &mut audio);
        assert!(audio.iter().any(|x| x.abs() > 0.01));
        assert_eq!(score.mixer.bed_level, 0.);
        assert_eq!(score.mixer.solo_frames, 0);
        score.mix(12., 0., 0.5, &mut [0.; 128]);
        assert!(score.mixer.bed_level > 0.);
    }
    #[test]
    fn solo_drops_old_events_tails_and_wind_but_keeps_the_new_cue() {
        let mut score = Score::new();
        let mut buffer = vec![0.; RATE as usize / 2];
        score.mix(30., -25., 1., &mut buffer);
        assert!(buffer.iter().any(|v| v.abs() > 0.02));
        score.play(Cue::Ring, 1., 0.);
        score.mix(30., -25., 1., &mut buffer[..960]);
        score.play(Cue::Land, 1., 0.);
        score.solo(true);
        score.mix(30., -25., 1., &mut buffer);
        assert_released(&buffer);

        score.play(Cue::Hoof, 1., 0.);
        score.solo(true); // The window resends its mode on each input.
        score.mix(30., -25., 1., &mut buffer[..960]);
        assert!(buffer[..960].iter().any(|v| v.abs() > 0.05));
        score.solo(false);
        score.mix(0., 0., 0., &mut buffer);
        assert!(score.mixer.voices.iter().all(|v| v.level() == 0.));
        assert!(buffer.iter().any(|v| *v != 0.));

        // Both changes can happen before the next device callback.
        score.solo(true);
        score.play(Cue::Ring, 1., 0.);
        score.mix(0., 0., 0., &mut buffer[..960]);
        score.solo(false);
        score.solo(true);
        score.mix(0., 0., 0., &mut buffer);
        assert_released(&buffer);
    }

    #[test]
    fn mute_overrides_solo_and_a_full_landing_leaves_room_for_the_bell() {
        let mut score = Score::new();
        let mut buffer = vec![0.; RATE as usize];
        score.controls.set_quiet(&score.producer, true);
        score.solo(true);
        score.play(Cue::Ring, 1., 0.);
        score.mix(0., 0., 0., &mut buffer);
        assert!(buffer.iter().all(|v| *v == 0.));
        score.controls.set_quiet(&score.producer, false);
        score.solo(true);
        score.mix(0., 0., 0., &mut buffer);
        assert!(buffer.iter().all(|v| *v == 0.));
        for cue in [Cue::WingHome, Cue::Interrupt, Cue::Land] {
            score.play(cue, 1., 0.);
        }
        score.mix(0., 0., 0., &mut buffer);
        let peak = buffer.iter().map(|s| s.abs()).fold(0., f32::max);
        assert!((0.5..0.8).contains(&peak), "combined peak {peak}");
    }

    fn isolated(cue: Cue) -> Vec<f32> {
        let mut score = Score::new();
        score.solo(true);
        score.play(cue, 1., 0.);
        let mut buffer = vec![0.; 2 * RATE as usize];
        score.mix(0., 0., 0., &mut buffer);
        assert!(
            buffer.iter().all(|v| v.is_finite() && v.abs() < 0.7),
            "{cue:?}"
        );
        assert!(
            score.mixer.ring_at.is_none(),
            "{cue:?} advanced the chime phrase"
        );
        buffer
            .chunks_exact(2)
            .map(|s| (s[0] + s[1]) * 0.5)
            .collect()
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn bats_have_two_short_quiet_voices() {
        let mut peaks = Vec::new();
        for cue in [Cue::BatFold, Cue::BatHome] {
            let mono = isolated(cue);
            let peak = mono.iter().copied().map(f32::abs).fold(0., f32::max);
            let rms = power(&mono, 0, 150).sqrt();
            eprintln!("{cue:?} mono peak {peak:.4}, RMS over 150 ms {rms:.4}");
            assert!((0.002..0.16).contains(&peak));
            assert!(power(&mono, 180, 300) < rms * rms * 0.01);
            peaks.push(peak);
        }
        assert_ne!(peaks[0], peaks[1]);
    }

    fn power(mono: &[f32], start_ms: usize, end_ms: usize) -> f32 {
        let ms = RATE as usize / 1000;
        let window = &mono[start_ms * ms..end_ms * ms];
        window.iter().map(|s| s * s).sum::<f32>() / window.len() as f32
    }

    // Power of one material resonance in the mono signal.
    pub(super) fn resonance(mono: &[f32], hz: f32, start_ms: usize, end_ms: usize) -> f32 {
        let ms = RATE as usize / 1000;
        let window = &mono[start_ms * ms..end_ms * ms];
        let mut x = 0.;
        let mut y = 0.;
        for (index, value) in window.iter().enumerate() {
            let (sin, cos) = (TAU * index as f32 * hz / RATE as f32).sin_cos();
            x += value * cos;
            y += value * sin;
        }
        2. * (x * x + y * y) / (window.len() as f32).powi(2)
    }

    #[test]
    fn running_steps_leave_space_for_the_early_landing() {
        let step = power(&isolated(Cue::Step), 0, 75);
        let tap = power(&isolated(Cue::LightLand), 0, 75);
        assert!(step * 4. < tap, "step {step} against landing {tap}");
    }

    #[test]
    fn ox_rhythm_and_bell_lengths_remain_distinct_in_mono() {
        let hoof = isolated(Cue::Hoof);
        let gap = power(&hoof, 120, 160);
        assert!(power(&hoof, 0, 40) > 15. * gap);
        assert!(power(&hoof, 175, 215) > 15. * gap);
        for cue in [Cue::Graze, Cue::Stumble, Cue::Strike] {
            let dry = isolated(cue);
            assert!(power(&dry, 0, 45) > 0.000_1, "{cue:?}");
            assert!(power(&dry, 230, 320) < power(&dry, 0, 45) * 0.01, "{cue:?}");
        }
        let answer = isolated(Cue::Answer);
        let stop = isolated(Cue::Interrupt);
        assert!(power(&answer, 230, 320) > 0.000_1);
        assert!(power(&stop, 65, 220) > power(&answer, 65, 220));
        // The interrupt can arrive with the last wing. A second bell
        // attack here would audibly double a single scored contact.
        assert!(power(&stop, 0, 18) < power(&answer, 0, 18) * 0.65);
        let pulse = isolated(Cue::Pulse);
        assert!(power(&pulse, 80, 160) > power(&pulse, 0, 30));
    }

    #[test]
    fn the_struck_bronze_keeps_its_upper_partials_above_the_low_hum() {
        // A lone 220 Hz decay sounds plucked. Check the brightness left
        // half a second later, after the lip noise has gone. At 48 kHz
        // a pure 350 Hz tone gives a slope-to-power ratio of 0.0021.
        let bell = isolated(Cue::Answer);
        let tail = &bell[RATE as usize / 2..RATE as usize * 4 / 5];
        let slope: f32 = tail.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        let energy: f32 = tail.iter().map(|v| v * v).sum();
        assert!(
            slope > 0.0021 * energy,
            "upper modes faded too early: {}",
            slope / energy
        );
    }

    #[test]
    fn a_beetle_on_the_basin_is_quieter_than_a_plate_closing_on_the_sleeve() {
        let strike = |strength| {
            let mut mixer = Mixer::new(RATE);
            mixer.mode = ISOLATED;
            mixer.cue(Cue::Shell, strength, 0.);
            energy(&mut mixer, Motion::default(), 4800)
        };
        let step = strike(0.25);
        assert!(step > 0.000_02);
        assert!(strike(0.85) > 6. * step);
    }

    #[test]
    fn the_far_shoulder_reaches_the_other_ear_before_the_bells_meet() {
        let mut score = Score::new();
        score.solo(true);
        score.play(Cue::Sweep, 1., 0.85);
        let mut samples = vec![0.; RATE as usize];
        score.mix(0., 0., 0., &mut samples);
        let left = samples.iter().step_by(2).copied().collect::<Vec<_>>();
        let right = samples
            .iter()
            .skip(1)
            .step_by(2)
            .copied()
            .collect::<Vec<_>>();
        assert!(power(&left, 0, 40) > 1.5 * power(&right, 0, 40));
        assert!(power(&right, 180, 300) > 1.5 * power(&left, 180, 300));

        for cue in [Cue::Answer, Cue::Meet] {
            let mut score = Score::new();
            score.solo(true);
            score.play(cue, 1., 0.);
            let mut decay = vec![0.; 2 * RATE as usize * 3];
            score.mix(0., 0., 0., &mut decay);
            let mono: Vec<_> = decay.chunks_exact(2).map(|s| (s[0] + s[1]) * 0.5).collect();
            let tail = power(&mono, 2100, 2550);
            if cue == Cue::Meet {
                assert!(tail > 0.000_001);
            } else {
                assert_eq!(tail, 0.);
            }
        }
    }

    #[test]
    fn live_callback_waits_for_the_saved_audio_preference() {
        let mut mix = Mixer::new(RATE);
        let (controls, producer, mut reader) = Controls::live();
        let mut stereo = [1.0f32; 2048];
        mix.render(&controls, &mut reader, &mut stereo, 2);
        assert!(stereo.iter().all(|&sample| sample == 0.));
        controls.set_quiet(&producer, false);
        mix.render(&controls, &mut reader, &mut stereo, 2);
        assert!(stereo.iter().any(|sample| sample.abs() > 0.00001));
    }

    #[test]
    fn muted_startup_outputs_equilibrium_in_both_device_formats() {
        let mut mix = Mixer::new(RATE);
        let (controls, _, mut reader) = Controls::live();
        let mut signed = [1.0f32; 1024];
        let mut unsigned = [0u16; 1024];
        mix.cue(Cue::Ring, 1., 0.);
        mix.render(&controls, &mut reader, &mut signed, 2);
        mix.render(&controls, &mut reader, &mut unsigned, 2);
        assert!(signed.iter().all(|&n| n == 0.));
        assert!(unsigned.iter().all(|&n| n == 32768));
        assert_eq!(mix.frame, 1024);
    }

    fn energy(mixer: &mut Mixer, motion: Motion, frames: usize) -> f32 {
        let mut sum = 0.0;
        for _ in 0..frames {
            for sample in mixer.sample(motion, false) {
                assert!(sample.is_finite() && sample.abs() < 1.0);
                sum += sample * sample;
            }
        }
        sum / frames as f32
    }

    #[test]
    fn recall_alone_cannot_pretend_the_flock_or_the_drum_has_arrived() {
        let mut mix = Mixer::new(RATE);
        mix.cue(Cue::Recall, 1., 0.);
        for voice in mix.voices.iter().filter(|voice| voice.level() > 0.) {
            assert!(
                voice.delay() < RATE / 25,
                "there is a scheduled response without a group"
            );
            if let Source::Mode { step, .. } = voice.source() {
                assert!(step * RATE as f32 > 180., "low drum before touchdown");
            }
        }
    }

    #[test]
    fn the_last_footfall_needs_all_groups_for_a_drum() {
        for cue in [Cue::Land, Cue::LightLand] {
            let mut mix = Mixer::new(RATE);
            mix.cue(cue, 1., 0.);
            let drum = mix.voices.iter().any(|v| {
                let Source::Mode { step, .. } = v.source() else {
                    return false;
                };
                v.level() > 0. && step * (RATE as f32) < 115.
            });
            assert_eq!(drum, cue == Cue::Land);
        }
    }

    #[test]
    fn the_audio_queue_carries_every_cue_and_a_pause_clears_the_reflections() {
        for (i, cue) in Cue::ALL.into_iter().enumerate() {
            assert_eq!(cue as usize, i);
        }
        let (controls, producer, mut reader) = Controls::new();
        let mut mix = Mixer::new(RATE);
        let mut loud = false;
        for i in 0..(RATE / 8) {
            let dry = if i == 0 { [0., 1.] } else { [0.; 2] };
            let output = mix.reflections.sample(dry);
            if i > 0 && output[0].abs() > 0.02 {
                loud = true;
            }
        }
        assert!(loud);
        controls.set_quiet(&producer, true);
        mix.receive(&controls, &mut reader);
        mix.reflections.sample([1., 1.]);
        controls.set_quiet(&producer, false);
        mix.receive(&controls, &mut reader);
        for _ in 0..(RATE / 8) {
            assert_eq!(mix.reflections.sample([0.; 2]), [0.; 2]);
        }
    }

    #[test]
    fn every_cue_speaks_above_the_rain_and_decays() {
        for rate in [44_100, RATE] {
            let onset_frames = (rate * 75 / 1000) as usize;
            let room = energy(&mut Mixer::new(rate), Motion::default(), onset_frames);
            for cue in Cue::ALL {
                let mut mixer = Mixer::new(rate);
                mixer.cue(cue, 0.65, 0.25);
                let start = energy(&mut mixer, Motion::default(), onset_frames);
                assert!(
                    start > 6.0 * room,
                    "cue {} onset energy: {start}, rain: {room}",
                    cue as u8
                );
                // The final pair keeps beating through the shared bow.
                // The rest of the cues must leave the room within two seconds.
                let tail = match cue {
                    Cue::Meet => 5,
                    Cue::DanceBow => 6, // Bells enter two beats after the return.
                    _ => 2,
                };
                energy(&mut mixer, Motion::default(), (rate * tail) as usize);
                assert!(
                    mixer.voices.iter().all(|voice| voice.level() == 0.0),
                    "{cue:?}"
                );
            }
        }
    }

    #[test]
    fn speed_and_dive_raise_wind_and_touchdown_weight_raises_impact() {
        let mut room = Mixer::new(RATE);
        let idle = energy(&mut room, Motion::default(), 9_600);
        let climb = energy(
            &mut room,
            Motion {
                speed: 0.85,
                climb: 0.8,
                scatter: 1.0,
                ..Motion::default()
            },
            9_600,
        );
        let dive = energy(
            &mut room,
            Motion {
                speed: 0.85,
                dive: 0.9,
                scatter: 1.0,
                ..Motion::default()
            },
            9_600,
        );
        assert!(climb > 4.0 * idle);
        assert!(dive > 1.3 * climb);

        let mut light = Mixer::new(RATE);
        let mut heavy = Mixer::new(RATE);
        light.cue(Cue::Land, 0.15, 0.0);
        heavy.cue(Cue::Land, 1.0, 0.0);
        assert!(
            energy(&mut heavy, Motion::default(), 4_800)
                > 5.0 * energy(&mut light, Motion::default(), 4_800)
        );
    }

    #[test]
    fn hoop_strikes_advance_the_phrase_and_a_gap_restarts_it() {
        let mut mixer = Mixer::new(RATE);
        for (index, pitch) in RING_PHRASE.into_iter().enumerate() {
            mixer.cue(Cue::Ring, 1.0, 0.0);
            assert!(mixer.voices.iter().any(|voice| {
                let Source::Mode { step, .. } = voice.source() else {
                    return false;
                };
                voice.level() == 0.23 && (step * RATE as f32 - pitch).abs() < 0.01
            }));
            assert_eq!(mixer.ring_note, (index + 1) % RING_PHRASE.len());
            mixer.frame += u64::from(RATE / 2);
        }
        mixer.cue(Cue::Ring, 1.0, 0.0);
        mixer.cue(Cue::Ring, 1.0, 0.0);
        mixer.frame += u64::from(RATE * 3);
        mixer.cue(Cue::Ring, 1.0, 0.0);
        assert_eq!(mixer.ring_note, 1);
    }

    #[test]
    fn pause_flushes_old_events_and_preserves_new_ones() {
        let (controls, cursor, mut reader) = Controls::new();
        let mut mixer = Mixer::new(RATE);
        controls.push(&cursor, Cue::Ring, 1.0, 0.2);
        controls.set_quiet(&cursor, true);
        controls.set_quiet(&cursor, true);
        controls.set_quiet(&cursor, false);
        controls.push(&cursor, Cue::Step, 1.0, -1.0);

        let mut output = [0.0_f32; 2048];
        mixer.render(&controls, &mut reader, &mut output, 2);
        let [mut left, mut right] = [0.0, 0.0];
        for frame in output.chunks_exact(2) {
            left += frame[0] * frame[0];
            right += frame[1] * frame[1];
        }
        assert!(left > 10.0 * right);
        assert!(mixer.ring_at.is_none());

        controls.set_quiet(&cursor, true);
        mixer.render(&controls, &mut reader, &mut output, 2);
        assert!(output[1536..].iter().all(|sample| *sample == 0.0));
        controls.fail();
        let mut unsigned = [0_u16; 22];
        mixer.render(&controls, &mut reader, &mut unsigned, 1);
        assert!(unsigned.iter().all(|sample| *sample == 32768));
    }

    #[test]
    fn queue_wraps_and_overflow_preserves_published_events() {
        let start = usize::MAX - 1;
        let (controls, cursor, mut reader) = Controls::starting_at(start);
        let mut mixer = Mixer::new(RATE);

        for _ in 0..QUEUE_SIZE {
            controls.push(&cursor, Cue::WingFirst, 0.5, 0.0);
        }
        let full = start.wrapping_add(QUEUE_SIZE);
        assert_eq!(controls.published(&reader).0, QUEUE_SIZE);
        controls.push(&cursor, Cue::Ring, 1.0, 0.0);
        assert_eq!(controls.published(&reader).0, QUEUE_SIZE);
        mixer.receive(&controls, &mut reader);
        assert_eq!(reader.position(), full);
        assert!(mixer.ring_at.is_none());

        controls.push(&cursor, Cue::Ring, 1.0, 0.0);
        mixer.receive(&controls, &mut reader);
        assert!(mixer.ring_at.is_some());
    }
}

//! Wind at the mask and the rain beyond it. Keep the weather's noise
//! stream independent of how many contact voices happen to be playing.
use super::{Band, Cue, Motion, TABLE_SIZE, sine, white};

pub(super) struct Wind {
    dt: f32,
    rain: [Band; 2],
    air: [Band; 2],
    cloth: [Band; 2],
    drops: [f32; 2],
    drop_decay: f32,
    breeze: f32,
    flutter: f32,
    wingbeat: f32,
    flow: Motion,
    motion: Motion,
    rng: u32,
    dip: f32,
    depth: f32,
    recovery: f32,
}

impl Wind {
    pub(super) fn new(dt: f32) -> Self {
        Self {
            dt,
            rain: [Band::new(dt, 580., 3400.); 2],
            air: [Band::new(dt, 75., 280.); 2],
            cloth: [Band::new(dt, 1150., 5400.); 2],
            drops: [0.; 2],
            drop_decay: (-dt * 78.).exp(),
            breeze: 0.,
            flutter: 0.,
            wingbeat: 0.45,
            flow: Motion::default(),
            motion: Motion::default(),
            rng: 0x45a3_05e7,
            dip: 0.,
            depth: 0.,
            recovery: (-dt / 0.118).exp(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.dip = 0.;
        self.depth = 0.;
        self.flow = Motion::default();
        self.motion = Motion::default();
        self.drops = [0.; 2];
    }

    pub(super) fn settled(&self) -> bool {
        let m = self.motion;
        m.speed + m.climb + m.dive + m.scatter < 0.001
    }

    pub(super) fn make_room(&mut self, cue: Cue) {
        // Several things can happen together. Take the deepest request
        // once, without compounding attenuation for a simultaneous stop.
        let depth = match cue {
            // Falling calls on a missed line sit low in the rush of a dive.
            Cue::Meet | Cue::Crack | Cue::Moon | Cue::CarpLost | Cue::Slack => 0.75,
            Cue::Sweep | Cue::Graze | Cue::Lead | Cue::Answer | Cue::Interrupt => 0.61,
            Cue::WingFirst
            | Cue::WingSecond
            | Cue::WingHome
            | Cue::Shell
            | Cue::Check
            | Cue::Feint
            | Cue::CarpTurn
            | Cue::Singer
            | Cue::Rope
            | Cue::Fold
            | Cue::Thread
            | Cue::Shoal
            | Cue::Brace
            | Cue::Silk
            | Cue::Mend
            | Cue::CarpTrust => 0.49,
            Cue::LaunchReady
            | Cue::Wingbeat
            | Cue::Recall
            | Cue::LightLand
            | Cue::Ring
            | Cue::Jade
            | Cue::ShellChime
            | Cue::CarpDive
            | Cue::CarpLantern
            | Cue::Ticket
            | Cue::Spill
            | Cue::Bend
            | Cue::FanLow
            | Cue::FanHigh
            | Cue::FanDive
            | Cue::Boat
            | Cue::Favor
            | Cue::Trust => 0.37,
            _ => return,
        };
        self.dip = self.dip.max(depth);
    }

    pub(super) fn sample(
        &mut self,
        target: Motion,
        wet: f32,
        table: &[f32; TABLE_SIZE + 1],
    ) -> [f32; 2] {
        let dt = self.dt;
        // Two short ramps smooth a sudden pitch reversal without a step in
        // the wind's slope. The foreground stroke still speaks immediately.
        self.flow.follow(target, (dt * 72.).min(1.));
        self.motion.follow(self.flow, (dt * 30.).min(1.));
        let Motion {
            speed,
            climb,
            dive,
            scatter,
        } = self.motion;

        // Ease into a short opening for the next cue. Only the near rush
        // of feathers and air pulls back. The rain never follows the beat.
        self.depth += (self.dip - self.depth) * (dt * 164.).min(1.);
        self.dip *= self.recovery;
        if self.dip < 0.000_01 {
            self.dip = 0.;
        }

        self.breeze = (self.breeze + dt * 0.42).fract();
        let gust = sine(table, self.breeze);
        self.flutter = (self.flutter + dt * (3.5 + speed * 5.1 + gust * 0.69)).fract();
        self.wingbeat = (self.wingbeat + dt * (4.2 + speed * 6.8 - gust * 0.46)).fract();
        let primary = sine(table, self.flutter);
        let secondary = sine(table, self.wingbeat);

        // A dive weights the body of the rush. The exposed edge brightens
        // on a climb. Each sleeve catches on a slightly different stroke.
        let pressure = (0.013 + 0.144 * speed * speed + 0.157 * dive) * (1. + gust * 0.095);
        let edge = dt * (1300. + 2800. * speed + 4000. * climb);
        let vane = scatter * (0.01 + 0.026 * speed + 0.021 * climb);
        std::array::from_fn(|ear| {
            let grain = white(&mut self.rng);
            let rain = self.rain[ear].sample(grain);
            if white(&mut self.rng) > 1. - dt * 19. {
                self.drops[ear] = 0.008 + 0.026 * grain.abs();
            }
            self.drops[ear] *= self.drop_decay;
            let fall = rain * (0.0135 + 0.0013 * gust + self.drops[ear]) * wet;
            self.air[ear].set_upper_rate(edge.min(0.9));
            let wind = self.air[ear].sample(white(&mut self.rng));
            let flutter = if ear == 0 {
                0.5 + 0.31 * primary + 0.19 * secondary
            } else {
                0.5 + 0.19 * primary + 0.31 * secondary
            };
            let silk = self.cloth[ear].sample(white(&mut self.rng)) * vane * flutter * flutter;
            fall + (wind * pressure + silk) * (1. - self.depth)
        })
    }
}

//! The presentation of a campaign tick. Saving, device I/O and wall time
//! stay outside the simulation, including during replays and recordings.
use super::{
    archive::{Danced, Profile},
    camera::{Camera, View},
    panel::Panel,
    session::Session,
    sound::{Cue, Theme},
    wake::Wake,
};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    DT, Events, Input, Release,
    ceremony::{Lesson, Phase},
    journey::{CarpCue, Favor, Journey, KITE, Moment, Place, Progress, StreetChime, lotus},
    wrap,
};
use glam::{Quat, Vec3, vec3};

pub(super) fn district(place: Place) -> &'static str {
    match place {
        Place::Aviary => "The Aviary",
        Place::Street => "Lantern Street",
        Place::Square => "Festival Square",
        Place::Garden => "Porcelain Gardens",
        Place::Canal => "Silk Canal",
        Place::Opera => "Drowned Opera",
    }
}
fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn accent(t: f32) -> f32 {
    smooth(t / 0.035) * (1. - smooth((t - 0.035) / 0.15))
}

// A straight camera track can run through the subject when a player
// finishes looking back at the Ox. Orbit around the moving point of focus
// on the shorter arc and settle before the two bells meet.
fn arc(from: View, to: View, progress: f32) -> View {
    if progress >= 1. {
        return to;
    }
    let a = from.eye - from.aim;
    let b = to.eye - to.aim;
    let angle = a.x.atan2(a.z);
    let turn = wrap(b.x.atan2(b.z) - angle);
    let (sin, cos) = (angle + progress * turn).sin_cos();
    let radius = a.with_y(0.).length() * (1. - progress) + b.with_y(0.).length() * progress;
    let aim = from.aim.lerp(to.aim, progress);
    View {
        eye: aim + vec3(sin * radius, a.y + (b.y - a.y) * progress, cos * radius),
        aim,
        fov: from.fov + (to.fov - from.fov) * progress,
        aspect: to.aspect,
    }
}

impl Session {
    #[cfg(any(feature = "dev-viewer", test))]
    pub fn welcome(profile: Profile, notice: Option<&'static str>) -> Self {
        Self::welcome_with_records(profile, Default::default(), notice)
    }

    pub fn welcome_with_records(
        profile: Profile,
        mut records: super::records::Records,
        notice: Option<&'static str>,
    ) -> Self {
        // A checkpoint can hold the paper ox while the records do not. Copy
        // it at the title, before New Night can replace that checkpoint.
        records.toy |= profile.journey.is_some_and(|p| p.toy);
        let mut s = Self::default();
        s.records = records;
        s.options = profile.options;
        s.keys = profile.keys;
        // The saved zoom may come from a wider tuned range. Open it within
        // the range this camera runs with, and remember the saved value so
        // the clamp alone is not a change to save.
        let zoom = s.camera.tune.distance;
        s.camera.distance = profile.distance.clamp(zoom.min, zoom.max);
        s.opened_zoom = Some((profile.distance, s.camera.distance));
        s.save_note = notice;
        s.checkpoint = profile.journey;
        s.front();
        s
    }
    pub fn front(&mut self) {
        let (n, game) = Journey::resume_in(Progress::default(), &self.layout);
        self.night = Some(n);
        self.game = game;
        self.game.feel = self.feel;
        self.title = true;
        self.gesture = Default::default();
        self.comparison = None;
        self.title_age = 0.;
        #[cfg(feature = "dev-viewer")]
        {
            self.inspect = None;
            self.rival = None;
        }
        self.run = None;
        self.new_best = false;
        self.practice = None;
        self.want_mouse = false;
        self.wake = Wake::default();
        self.presented = None;
        self.hidden = false;
        self.pause(true);
    }
    /// A zoom the player asked for, by wheel, key or menu. From now on the
    /// camera's distance is the player's zoom, wherever it lands, even
    /// against a limit, so the saved zoom stops standing in for it. A step
    /// of zero, one that is not a number, or one too small to move the
    /// camera before its range applies asks for nothing and changes nothing.
    pub(super) fn zoom_by(&mut self, lines: f32) {
        let asked = self.camera.distance - lines * self.camera.tune.distance.scroll_step;
        if !asked.is_finite() || asked == self.camera.distance {
            return;
        }
        self.opened_zoom = None;
        self.camera.scroll(lines);
    }
    #[cfg(any(debug_assertions, feature = "live-tuning", test))]
    /// Keep the zoom inside the camera's range after the range changes. An
    /// untouched saved zoom is re-clamped from the saved value and still
    /// stands in for the profile; the player's own zoom is clamped.
    pub(super) fn reclamp_zoom(&mut self) {
        let range = self.camera.tune.distance;
        match &mut self.opened_zoom {
            Some((saved, shown)) => {
                *shown = saved.clamp(range.min, range.max);
                self.camera.distance = *shown;
            }
            None => self.camera.distance = self.camera.distance.clamp(range.min, range.max),
        }
    }
    /// The adventure file's own contents. It cannot hold the closing dance,
    /// and the store refuses a record that does not read back the same.
    pub fn profile(&self) -> Profile {
        let journey = self.checkpoint.map(|mut p| {
            p.outing.danced = false;
            p
        });
        Profile {
            journey,
            keys: self.keys,
            options: self.options,
            distance: match self.opened_zoom {
                Some((saved, shown)) if self.camera.distance == shown => saved,
                _ => self.camera.distance,
            },
        }
    }
    pub(super) fn danced(&self) -> Danced {
        Danced(self.checkpoint.is_some_and(|p| p.outing.danced))
    }
    /// Join the two files again after loading the adventure.
    pub(super) fn remember_dance(&mut self, stored: Danced) {
        let danced = Danced::of(self.checkpoint, stored).0;
        if let Some(p) = &mut self.checkpoint {
            p.outing.danced = danced;
        }
    }
    pub fn root_panel(&self) -> Panel {
        if self.title {
            if self.checkpoint.is_some() {
                Panel::Title
            } else {
                Panel::First
            }
        } else if self.run.is_some() {
            Panel::Trial
        } else if self.night.as_ref().is_some_and(Journey::broken) {
            Panel::Broken
        } else if self.comparison_done() {
            Panel::Finish
        } else if self.comparison.is_some() {
            Panel::Pass
        } else if self.night.is_some() {
            Panel::Journey
        } else {
            Panel::Square
        }
    }
    pub fn resume_journey(&mut self, p: Progress) {
        let (n, game) = Journey::resume_in(p, &self.layout);
        self.enter_scene(n, game);
        // The checkpoint can hold the child's ox while the records do not.
        self.records.toy |= p.toy;
        self.saved = f32::from(self.checkpoint != Some(p)) * 1.7;
        self.checkpoint = Some(p);
    }
    pub(super) fn enter_scene(&mut self, n: Journey, game: cf_gameplay::flight::Flight) {
        let mut s = Self::default();
        #[cfg(feature = "dev-viewer")]
        {
            s.gallery.study = self.gallery.study;
            s.gallery.study.grid = false;
        }
        s.game = game;
        // A new scene starts a run. It takes the latest tuning.
        s.feel = self.feel;
        s.game.feel = self.feel;
        // The flight was built from the session layout; keep it for the next run.
        s.layout = self.layout;
        s.camera = Camera::with(self.camera.tune);
        #[cfg(any(debug_assertions, feature = "live-tuning", test))]
        {
            s.watch = std::mem::take(&mut self.watch);
        }
        s.night = Some(n);
        s.checkpoint = self.checkpoint;
        s.keys = self.keys;
        s.records = self.records;
        s.options = self.options;
        s.levels = self.levels;
        s.camera.distance = self.camera.distance;
        s.opened_zoom = self.opened_zoom;
        s.camera.yaw = s.game.pose.yaw;
        s.pad = self.pad;
        s.activity = self.activity.wrapping_add(1);
        s.cut_audio = true;
        s.audio_available = self.audio_available;
        s.want_mouse = self.want_mouse;
        s.save_note = self.save_note;
        *self = s;
    }
    pub fn theme(&self) -> Theme {
        #[cfg(feature = "dev-viewer")]
        if let Some(theme) = self.viewer_theme() {
            return theme;
        }
        if self.root_panel() == Panel::Broken {
            return Theme::Study;
        }
        let Some(n) = &self.night else {
            return Theme::Study;
        };
        if let Some(f) = n.finale {
            return Theme::finale(f);
        }
        match n.progress.place {
            Place::Aviary if n.progress.trusted => Theme::Home,

            Place::Square => match n.ox.as_ref().map(|o| o.phase) {
                Some(Phase::Charge) => Theme::Charge,
                Some(Phase::Pivot | Phase::Sweep)
                    if n.ox.as_ref().is_some_and(|o| o.interrupted) =>
                {
                    Theme::Inside
                }
                Some(Phase::Pivot | Phase::Sweep) => Theme::Sweep,
                Some(Phase::Bow | Phase::Complete) => Theme::Bow,
                None => Theme::Parade,
                _ => Theme::Square,
            },

            Place::Canal if n.progress.outing.song => Theme::CanalSong,

            Place::Opera => Theme::opera(n),
            other => super::districts::theme(other),
        }
    }
    // Only a Focus request can start alignment, including a bend around
    // a side pier. Manual aim immediately cancels both parts of the pan.
    pub fn face_target(&mut self) {
        use cf_gameplay::flight::journey::opera::{Act, reprise};
        let from_hover = self.controls.slow() || self.coach.just_hovered();
        self.begin_quay_turn();
        let marker = self.focus_point();
        // The pearl and tassel are level with the cradle. When explicitly
        // focusing from a hover, retire the steep climb that got us there.
        // Free flight and an unbraked turn keep the player's pitch.
        let level = from_hover
            && self.night.as_ref().is_some_and(|n| {
                n.progress.place == Place::Opera
                    && self.game.slipping()
                    && ((n.hall.act == Act::Braced && marker == Some(reprise::TURN))
                        || (reprise::at_cradle(self.game.pose) && marker == Some(reprise::EYE)))
            });
        // The landing needs the same view down as the last fan but no
        // dive gauge. Hold the line for Drop instead of aiming below it.
        let carpet = self.night.as_ref().is_some_and(|n| {
            n.progress.place == Place::Opera && matches!(n.hall.act, Act::Race { gates: 3, .. })
        });
        if !level
            && let Some(at) = marker
            && (carpet || self.flight_opening(at))
        {
            self.camera.frame_opening(self.game.pose, at);
            return;
        }
        let keep_pitch =
            self.mouse_aim() && !level && (self.game.slipping() || self.gesture.charging());
        self.camera.center(self.game.pose, marker, keep_pitch);
    }
    pub(super) fn focus_point(&self) -> Option<Vec3> {
        self.goal(self.game.pose).at
    }
    pub fn story_view(&mut self, standard: View, center: Vec3) -> View {
        if self.title {
            let yaw = self.title_age * 0.34;
            let focus = vec3(0.18, 1.47, 20.79);
            let eye = vec3(-1.51 + 0.09 * yaw.sin(), 1.7 + 0.054 * yaw.cos(), 18.35);
            let right = (focus - eye).cross(Vec3::Y).normalize_or_zero();
            // A fixed-width menu takes half of a 4:3 frame. Give the bird
            // room to sit in the palm while keeping the mask's crown visible.
            let narrow = ((1.6 - standard.aspect) / (1.6 - 4. / 3.)).clamp(0., 1.);
            return View {
                eye,
                aim: focus - right * ((0.235 * standard.aspect).max(0.32) + narrow * 0.115),
                fov: (21.2 * (1.62 / standard.aspect).max(1.) + narrow * 2.4)
                    .min(38.)
                    .to_radians(),
                ..standard
            };
        }
        if let Some(test) = self.practice.as_ref()
            && !self.options.steady
            && let Some(t) = test.effects.ring_time()
        {
            use cf_gameplay::flight::drill::Answer;
            let lag = (1. - self.debt as f32).clamp(0., 1.) * DT;
            let strength = if test.drill.answer == Answer::Rescue {
                1.57
            } else {
                1.13
            };
            let stopped = test.drill.answer == Answer::Interrupt;
            let pulse = f32::from(stopped) * 0.91 * accent(test.drill.time - lag)
                - strength * accent(self.game.pose.time - t - lag);
            return View {
                fov: standard.fov + pulse.to_radians(),
                ..standard
            };
        }
        let Some(n) = self.night.as_ref() else {
            return standard;
        };
        if let Some(o) = &n.ox
            && o.phase == Phase::Bow
        {
            // Freeze the actual chase arm and dancer on the same rendered
            // frame. A live camera aims just one metre ahead. Extend that
            // ray to the mask before orbiting or it sweeps past the landing.
            let (lens, at) = *self.bow_start.get_or_insert_with(|| {
                let gaze = (standard.aim - standard.eye).normalize();
                let depth = (center - standard.eye).dot(gaze).max(1.);
                let aim = standard.eye + gaze * depth;
                (View { aim, ..standard }, center)
            });
            let o = o.sampled(self.debt as f32);
            let travel = center - at;
            let side = (lens.eye.x - o.origin().x).signum();
            let start = View {
                eye: lens.eye + travel,
                aim: lens.aim + travel,
                ..lens
            };
            let end = View {
                eye: o.origin() + vec3(side * 9.1, 3.08, 9.2),
                aim: o.origin() + vec3(0., 2.12, 3.05),
                fov: 42f32.to_radians(),
                ..standard
            };
            if self.options.steady {
                return end;
            }
            let time = o.time;
            return arc(start, end, smooth(time / 0.92));
        }
        if self.options.steady {
            return standard;
        }
        // Hold the sight line. Only the focal length breathes on contact,
        // and the player is still steering on every single physics step.
        let lag = (1. - self.debt as f32).clamp(0., 1.) * DT;
        let mut pulse = 1.44 * accent(1.7 - n.hurt - lag);
        if let Some(o) = &n.ox {
            let o = o.sampled(self.debt as f32);
            let weight = if o.last.is_some_and(|c| c.group.is_none()) {
                1.57
            } else {
                1.13
            };
            pulse += 0.91 * accent(o.interrupt_age())
                - weight * accent(o.ring_age())
                - 0.81 * accent(o.check_age());
        }
        View {
            fov: standard.fov + pulse.clamp(-1.6, 1.6).to_radians(),
            ..standard
        }
    }
    #[cfg(any(feature = "dev-viewer", test))]
    pub fn travel(
        &mut self,
        i: Input,
        strike: bool,
        group: bool,
        play: &mut impl FnMut(Cue, f32, f32),
    ) -> Events {
        // Rehearsal tracks carry resolved flight commands. A release in
        // these takes has no held stick unless the live pilot supplies it.
        let release = Release {
            yaw: i.yaw,
            coast: i.coast,
            ..Release::default()
        };
        self.travel_line((i, release), strike, group, play)
    }

    pub(super) fn travel_line(
        &mut self,
        (mut i, returning): (Input, Release),
        strike: bool,
        group: bool,
        play: &mut impl FnMut(Cue, f32, f32),
    ) -> Events {
        let Some(n) = &mut self.night else {
            return Events::default();
        };
        // The same remappable edge chooses a perch at home or sends one
        // group on a flight. A rejected feint never changes the perch.
        let by_perch = n.at_perch(self.game.pose) || n.pending_group().is_some();
        if group
            && (n.ox.is_some()
                || matches!(n.progress.place, Place::Canal | Place::Opera)
                || (self.game.slipping() || i.launch)
                    && !by_perch
                    && matches!(n.progress.place, Place::Aviary | Place::Square))
        {
            i.feint = true;
        } else if group
            && n.progress.place == Place::Aviary
            && n.progress.trusted
            && self.comparison.is_none()
        {
            n.select(1);
        }
        let encore = n.ox.as_ref().is_some_and(|ox| ox.mends());
        let double = n.ox.as_ref().is_some_and(|ox| ox.double_turn);
        let tick = n.step_with_return(&mut self.game, i, strike, returning);
        self.coach.observe(tick, self.game.home(), self.pad);
        let mut e = tick.flight;
        let p = self.game.pose;
        let progress = n.progress;
        let ping = tick.bell;
        // Launch is latched until recall. Neither that latch nor a tap
        // during the shared bow may throw the player into the procession.
        // Keep the latch across an arch, where flight is continuous.
        if ping.bow || ping.complete || tick.spilled {
            self.gesture = Default::default();
        } else if tick.entered {
            self.gesture.cancel_preparation();
        }
        if tick.entered {
            self.bow_start = None;
            let distance = self.camera.distance;
            self.camera = Camera::with(self.camera.tune);
            self.camera.distance = distance;
            self.camera.yaw = p.yaw;
            self.wake = Wake::default();
            self.presented = None;
        }
        self.wake.imprints.observe(n, tick, p);
        if let Some(test) = &mut self.comparison {
            test.observe(ping);
        } else if self.checkpoint != Some(progress) {
            self.checkpoint = Some(progress);
            self.saved = 1.7;
        } else if n.ending <= 1.5 {
            self.saved = (self.saved - DT).max(0.);
        }
        let pan = |point: Vec3| {
            let right = Quat::from_rotation_y(i.yaw) * Vec3::X;
            ((point - p.center()).dot(right) / 8.).clamp(-0.94, 0.94)
        };
        if progress.place == Place::Street {
            let clock = n.age.rem_euclid(3.6);
            let [left, right] = super::aviary::CHILDREN;
            let lead = if progress.wins.is_multiple_of(2) {
                right
            } else {
                left
            };
            for (when, cue, gain, at) in [
                (0.39, Cue::Step, 0.65, left),
                (0.75, Cue::Step, 0.76, right),
                (1., Cue::Lead, 0.37, lead + Vec3::Y),
            ] {
                if clock >= when && clock < when + DT {
                    let proximity = 1. - smooth((at.distance(p.center()) - 6.) / 10.);
                    if proximity > 0. {
                        play(cue, gain * proximity, pan(at));
                    }
                }
            }
        }
        let mut tip = ping
            .short_call
            .then_some("Fly farther. Let the flock spread.");
        if let Some(event) = tick.dance {
            let (cue, gain) = Cue::dance(event, n.finale.map_or(1., |f| f.joined()));
            play(cue, gain, 0.);
        }
        if tick.flight.feint {
            play(Cue::Feint, 0.76, self.game.feint_target().map_or(0., pan));
        }
        if let Some(event) = tick.carp {
            let (cue, weight, text) = match event {
                CarpCue::Dive => (Cue::CarpDive, 0.72, None),
                CarpCue::Turn => (
                    Cue::CarpTurn,
                    0.80,
                    Some("It follows. Lead it through the lights."),
                ),
                CarpCue::Lantern => (Cue::CarpLantern, 0.78, Some("One more lantern")),
                CarpCue::Lost => (Cue::CarpLost, 0.60, Some("Circle back for another dive")),
                CarpCue::Trust => (Cue::CarpTrust, 0.90, Some("The wind carp trusts you")),
            };
            play(cue, weight, pan(n.carp.position()));
            tip = text.or(tip);
        }
        if let Some(o) = &n.ox {
            let side = pan(o.target());
            if ping.check {
                let cue = if o.double_turn {
                    Cue::LowCheck
                } else {
                    Cue::Check
                };
                play(cue, 0.90, o.checked_hoof().map_or(0., pan));
                tip = Some(if o.double_turn {
                    "Launch under the shoulder"
                } else {
                    "Step met"
                });
            }
            if ping.feint {
                tip = Some("The Ox follows your feint");
            }
            if ping.ready {
                play(Cue::Lead, 0.8, side);
            }
            if ping.step
                && let Some(hoof) = o.stamping_hoof()
            {
                play(Cue::Plant, 0.83, pan(hoof));
            }
            // One call per stamp, and only while the jade opening may show.
            // A checked hoof carries the low route, which needs no recall.
            if ping.step {
                self.recall_told = false;
            }
            if o.double_turn
                && !self.recall_told
                && o.release_now()
                && o.check_age() >= self.game.feel.ox.hoof_carry
                && self.options.guidance.marks()
            {
                self.recall_told = true;
                play(Cue::RecallOpen, 0.8, side);
            }
            if ping.charge {
                play(Cue::Charge, 0.88, side);
            }
            if ping.pivot {
                play(Cue::Sweep, Cue::sweep_travel(o.interrupted), side);
            }
            if ping.sweep {
                play(Cue::Pulse, 0.64, side);
            }
            if ping.graze {
                play(Cue::Graze, 0.84, side);
            }
            if ping.rescue {
                play(Cue::Strike, 0.92, o.last.map_or(side, |c| pan(c.target)));
            }
            if ping.ring && !o.double_turn {
                play(Cue::Answer, 0.94, o.last.map_or(side, |c| pan(c.target)));
                tip = Some(if ping.rescue {
                    "Saved in passing"
                } else {
                    "The bell answers"
                });
            }
            if ping.interrupt && o.double_turn {
                play(Cue::SoloBell, 1., pan(o.target()));
                tip = Some(if o.low_stop {
                    "Low launch stopped the charge"
                } else {
                    "High recall stopped the charge"
                });
            } else if ping.interrupt {
                play(Cue::Interrupt, 0.83, pan(o.planted_hoof()));
                tip = Some("Charge stopped. More time to cross.");
            }
            if ping.missed {
                // Recovery keeps the two facts from the pass just lost.
                // Either can arrive first, including in the linked lesson.
                tip = Some(match o.departed() {
                    _ if o.double_turn => "Missed. Regroup for the other shoulder.",
                    Some((Phase::Sweep, ..)) if o.answered => "The bell rang. Keep flying past it.",
                    Some((Phase::Sweep, ..)) if o.crossed => {
                        "You crossed. Recall through the far bell."
                    }
                    Some((Phase::Sweep, ..)) => "Cross the sweep and ring the far bell.",
                    _ if o.lesson == Lesson::Final => "Ring the lead bell to start the pass.",
                    _ => "Put the lit bell between you and the flock",
                });
            }
            if ping.meet {
                play(Cue::Meet, 0.98, 0.);
            }
        }
        if tick.tap {
            play(Cue::Shell, 0.25, pan(n.trust.guide()));
        }
        if tick.strip {
            play(Cue::Ring, 0.52, 0.);
        }
        for _ in 0..tick.shells {
            play(Cue::Shell, 0.85, -0.18);
        }
        e.wings = e.wings.saturating_sub(tick.shells);
        if let Some(moment) = tick.moment {
            tip = match moment {
                Moment::Children if !progress.opened() => {
                    Some("Two steps. Watch which shoulder drops.")
                }
                Moment::Children => None,
                // The third arrival already plays WingHome in emit().
                Moment::Sill => Some("The stray follows your call"),
                Moment::Gap => {
                    play(Cue::Ring, 0.85, 0.);
                    Some("Through the paper")
                }
                Moment::MissedGap => Some("Turn back, then slip low through the tear"),
                Moment::PaperOx => {
                    self.records.toy = true;
                    play(Cue::Complete, 0.64, 0.);
                    Some("The little ox joins the parade")
                }
                Moment::Follow => {
                    play(Cue::Shell, 0.4, 0.);
                    Some("A ticking beyond the rain")
                }
                Moment::Fold => {
                    play(Cue::Close, 0.73, 0.);
                    Some("It folds shut. Meet it back at the bend.")
                }
                Moment::Trust => {
                    play(Cue::Trust, 0.9, 0.);
                    Some("The beetles choose your sleeve")
                }
                Moment::Perch => {
                    play(Cue::Shell, 0.88, 0.);
                    Some("Porcelain settles into the cloak")
                }
                Moment::Spiders => {
                    play(Cue::Silk, 0.72, 0.);
                    Some("Silk spiders lace the cloak. Bank to set their line.")
                }
                Moment::Starlings => {
                    play(Cue::WingSecond, 0.84, 0.);
                    Some("The starlings return")
                }
                Moment::Queued => Some("Recall to bring the last group home"),
                Moment::ClearPaper => Some("Both ribbons are still. Call as you pass one."),
                Moment::NewBody => {
                    play(Cue::Trust, 1., 0.);
                    None
                }
                Moment::Nick => {
                    play(Cue::Stumble, 0.9, 0.);
                    Some("A hairline crack")
                }
                Moment::Break => {
                    play(Cue::Crack, 0.92, 0.);
                    None
                }
                Moment::Rematch if n.ox.as_ref().is_some_and(|o| o.double_turn) => {
                    Some("Watch the false turn. Meet the second step.")
                }
                Moment::Rematch => Some("A quicker step. Watch the raised bell."),
                Moment::JoinParade if self.comparison.is_some() => None,
                // Both circles rest until the dance, so offer neither.
                Moment::JoinParade if n.finale.is_some() => {
                    self.records.encore |= encore;
                    Some("Everyone is gathering for one last dance.")
                }
                Moment::JoinParade if progress.wins == 2 => {
                    self.records.encore |= encore;
                    Some("The jade circle offers the Bell Ox encore.")
                }
                Moment::JoinParade => {
                    self.records.encore |= encore;
                    Some(if double {
                        "Double turn answered"
                    } else if encore {
                        "High sweep answered"
                    } else {
                        "Walk beside me"
                    })
                }
                Moment::HaveCompany => Some("A child's paper ox lies along the left wall"),
                Moment::Bridge => {
                    play(Cue::Ring, 0.58, 0.);
                    None
                }
            };
        }
        if let Some(chime) = tick.chime {
            let (cue, note) = match chime {
                StreetChime::Jade if progress.groups.contains(&Species::Beetle) => {
                    (Cue::Jade, "Call the beetles through the white chime")
                }
                StreetChime::Jade => (Cue::Jade, "Jade sings. Dive for the arch."),
                StreetChime::Shell => (Cue::ShellChime, "Porcelain answers jade"),
            };
            play(cue, 0.6, pan(chime.at()));
            tip = Some(note);
        }
        if self.comparison.is_none()
            && let Some(favor) = tick.favor
        {
            let reward = match favor {
                Favor::Kite => {
                    self.records.kite = true;
                    play(Cue::Complete, 0.67, pan(KITE));
                    Some("The swallow flies free")
                }
                Favor::Pace(3) => {
                    self.records.parade = true;
                    play(Cue::Complete, 0.81, pan(n.parade()));
                    Some("Three steps together")
                }
                Favor::Pace(index) => {
                    play(
                        if index == 1 { Cue::Hoof } else { Cue::Plant },
                        0.68,
                        pan(n.parade()),
                    );
                    None
                }
                Favor::Lotus => {
                    self.records.lotus = true;
                    play(Cue::Trust, 0.83, pan(lotus(progress.upstream)));
                    Some("The river catches light")
                }
            };
            tip = tip.or(reward);
        }
        // A short reply marks the exact opening of a rematch. The keeper
        // stays quiet when the player is far away or still lining up.
        if n.hall.stitch_ready && n.hall.keeper.rematch && n.hall.keeper.window() == 1. {
            play(
                Cue::Brace,
                0.62,
                pan(cf_gameplay::flight::journey::opera::reprise::SEAM),
            );
        }
        if let Some(event) = tick.outing {
            use cf_gameplay::flight::journey::opera::{Beat, reprise};
            use cf_gameplay::flight::journey::{FERRY, Hall, LANDING, OutingCue::*, waters};
            if matches!(
                event,
                Performance(Beat::Time | Beat::Rail | Beat::Landed(_))
            ) {
                self.camera.end_framing();
            }
            let (cue, gain) = Cue::outing(event);
            let at = match event {
                Thread if progress.place == Place::Opera => n.hall.page(n.age, false),
                Fold | Weaver | Thread => n.waters.weaver.foot(),
                Flash => n.hall.crescent(n.age, false),
                East => Hall::EAST,
                Moon => Hall::WEST,
                Ticket => FERRY,
                Landing => LANDING,
                Song => waters::PAPER,
                Fish => waters::FAR_BANK,
                Performance(Beat::Gate(i)) => reprise::GATES[usize::from(i.clamp(1, 3) - 1)],
                Performance(Beat::Braced | Beat::Cast | Beat::Challenge) => reprise::EYE,
                Performance(Beat::Mended) => reprise::SEAM,
                Performance(Beat::Shadow) => Hall::WEST,
                Performance(Beat::Curtain) => Hall::EAST,
                _ => p.center(),
            };
            play(cue, gain, pan(at));
            tip = Some(match event {
                Performance(beat) => match beat {
                    Beat::Ready => "Three fans, then a running landing on the west rail.",
                    Beat::Boat => "The boat is away.",
                    Beat::Gate(1) => "Climb left through the crane fan.",
                    Beat::Gate(2) => "Dive left through the pearl fan.",
                    Beat::Gate(_) => "Three fans. Watch the west carpet.",
                    Beat::Landed(t) if progress.outing.rain_best == t => {
                        "Your best crossing. The boat lights the rail."
                    }
                    Beat::Landed(_) => "Across before the boat.",
                    Beat::Time => "The boat arrived first. Try again at the doors.",
                    Beat::Rail => "Fly through all three fans and land on the west rail.",
                    Beat::Challenge => "A rematch. This time the seam keeps moving.",
                    Beat::Cast => "Let the scout touch the pearl.",
                    Beat::Braced => "Caught. Carry the thread to the tassel.",
                    Beat::Mended if n.hall.keeper.rematch => {
                        "Right on the beat. The keeper takes a bow."
                    }
                    Beat::Mended => "Silk spiders trust you. Fit them at the Aviary.",
                    Beat::Slipped => super::guidance::outing::recovery(n.hall.keeper.slip),
                    Beat::Rest => "The sisters will hold your place here.",
                    Beat::Resume if n.hall.pulls[1].is_some() => {
                        "The west rope still holds. Catch the east."
                    }
                    Beat::Resume => "The sisters are ready. Catch the west rope.",
                    Beat::Overture => "The sisters trade places. Start on the west.",
                    Beat::Shadow => "A shadow on the moon. Now the east rope.",
                    Beat::Curtain => "Both voices carry across the water.",
                },
                Ticket => "Your seal. An old promise to bring the singer home.",
                Landing => "Two tickets, one seal. The boat is ready.",
                Audience => "Two sisters share one voice. Lower the moon.",
                East => "East rope caught. The west loop is low.",
                Moon => "The moon is down. Take the sisters home.",
                Home => "The sisters sing together again.",
                Song => "A lost verse returns to the ferry.",
                Fish => "The tail surfaces. A new knot for your sash.",
                Roof => "The shutters open to a faster way back.",
                Weaver => "The lantern is free. Silk for a new mantle.",
                Score => "A dry page for the sisters.",
                Secret => "The prompter's box opens.",
                Curve => "River bend learned. Hold a feint to turn it.",
                Mend => "One crack closes. The mend is spent.",
                Fold if n.waters.weaver.time() < 1. => "First tap. Feint or wait for the foot.",
                Fold if n.waters.weaver.drawn() => "Take the open side, then recall.",
                Fold => "Second tap. Strike beside the foot.",
                Spill if progress.place == Place::Opera => {
                    "A false wake. Look for the white crests."
                }
                Spill => "The fold dropped you. Watch the next footfall.",
                Thread if progress.place == Place::Opera => {
                    "The page rises. Bring your flock through."
                }
                Thread if n.waters.weaver.drawn() => "Foot turned. Fly through after the snap.",
                Thread => "Launch now. Call beyond the knot.",
                Miss if progress.place == Place::Opera && n.hall.vane_miss == Some(n.age) => {
                    if progress.outing.curve {
                        "Bend the scout right around the glass."
                    } else {
                        "Learn River bend from the canal carp first."
                    }
                }
                Miss if progress.place == Place::Opera && n.hall.spill == Some(n.age) => {
                    "The page fell. Skim another crescent."
                }
                Miss if progress.place == Place::Opera => super::wording::correction(n.hall.retry),
                Miss => "Take the lower awning back to the crown.",
                Flash => "The shoal turns. Climb over the page.",
            });
        }
        let broken = n.broken();
        self.finish_quay_turn(i);
        if broken || self.comparison_done() {
            self.pause(true);
            self.want_mouse = false;
        }
        if let Some(t) = tip {
            self.tell(t);
        }
        e
    }
}

#[cfg(test)]
mod tests;

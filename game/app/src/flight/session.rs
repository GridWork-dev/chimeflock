//! Owns the play session. The clock, window, controller drivers and audio device
//! are external so the same control path works in tests and captured runs.
use super::{
    bindings::Bindings,
    camera::{Camera, LEVEL, View},
    comparison::Comparison,
    gesture::Gesture,
    input::{Action, Controls, MAX_FRAME, Timeline},
    levels::Levels,
    panel::{Options, Panel},
    practice::Practice,
    records::Records,
    scene::World,
    sound::Cue,
    wake::Wake,
};
#[cfg(feature = "dev-viewer")]
use super::{inspect::Inspection, listen::AuditionState};
use cf_gameplay::flight::{
    CHIMES, Court, DT, Events, Feel, Flight, HZ, Impulse, Pose,
    journey::{Journey, Progress},
    lantern::Run,
    layout::Layout,
};
use glam::{Vec2, vec2};
#[cfg(test)]
use winit::keyboard::KeyCode as Key;

pub(super) struct Session {
    /// Entering a new activity or resetting bindings rearms physical axes.
    pub(super) activity: u32,
    pub game: Flight,
    pub night: Option<Journey>,
    pub checkpoint: Option<Progress>,
    pub title: bool,
    pub(super) title_age: f32,
    pub fracture_age: f32,
    pub keys: Bindings,
    pub binding: Option<usize>,
    pub reserved: bool,
    pub save_note: Option<&'static str>,
    pub saved: f32,
    pub camera: Camera,
    pub(super) presented: Option<View>,
    /// The last displayed yaw and pitch before the next fixed step.
    preview_aim: Option<Vec2>,
    /// Fraction of a held turn already committed when a menu interrupted it.
    committed_turn: f32,
    /// Command under the displayed lens, including unconsumed mouse motion.
    pub(super) aim_lift: f32,
    pub(super) bow_start: Option<(View, glam::Vec3)>,
    pub controls: Controls,
    pub options: Options,
    pub levels: Levels,
    pub records: Records,
    pub menu: Option<usize>,
    pub panel: Panel,
    pub folio: super::folio::Folio,
    #[cfg(feature = "dev-viewer")]
    pub audio: AuditionState,
    #[cfg(feature = "dev-viewer")]
    pub(super) listen_from: Option<(Panel, usize)>,
    #[cfg(feature = "dev-viewer")]
    pub(super) inspect_from: Option<(Panel, Option<usize>, bool)>,
    /// Device availability is transient and must not overwrite saved preferences.
    pub audio_available: bool,
    #[cfg(feature = "dev-viewer")]
    pub inspect: Option<Inspection>,
    #[cfg(feature = "dev-viewer")]
    pub gallery: super::gallery::Gallery,
    pub practice: Option<Practice>,
    #[cfg(feature = "dev-viewer")]
    pub rival: Option<super::rival::Bout>,
    pub comparison: Option<Comparison>,
    pub gesture: Gesture,
    pub coach: super::guidance::Coach,
    pub run: Option<Run>,
    pub new_best: bool,
    pub prior_best: Option<u32>,
    pub wake: Wake,
    pub hidden: bool,
    pub pad: bool,
    pub idle: f32,
    pub want_mouse: bool,
    pub quit: bool,
    pub reset_cue: bool,
    /// The double turn has already called out this opening. Banking can
    /// lose and regain the same line, so only the next stamp rearms it.
    pub(super) recall_told: bool,
    /// Cut the previous attempt's mix even when the checkpoint has no reset cue.
    pub cut_audio: bool,
    notice: Option<(&'static str, f32)>,
    pub(super) debt: f64,
    pub(super) timeline: Timeline,
    /// Rules tuning for the next run. A run keeps the copy it started with.
    pub(super) feel: Feel,
    /// The zoom read from the save and the zoom the camera opened at, after
    /// clamping to the running range. Until the player changes the zoom the
    /// profile reports the saved value, so showing a clamped zoom never
    /// rewrites the save.
    pub(super) opened_zoom: Option<(f32, f32)>,
    /// District collision for the next run, kept the same way as `feel`.
    pub(super) layout: Layout,
    /// Development builds watch the tuning files. Release builds have no watcher.
    #[cfg(any(debug_assertions, feature = "live-tuning", test))]
    pub(super) watch: super::tuning::Watch,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            activity: 0,
            game: Flight::default(),
            night: None,
            checkpoint: None,
            title: false,
            title_age: 0.,
            fracture_age: 0.,
            keys: Bindings::default(),
            binding: None,
            reserved: false,
            save_note: None,
            saved: 0.,
            camera: Camera::default(),
            presented: None,
            preview_aim: None,
            committed_turn: 0.,
            aim_lift: 0.,
            bow_start: None,
            controls: Controls::default(),
            options: Options::default(),
            levels: Levels::default(),
            records: Records::default(),
            menu: None,
            hidden: false,
            panel: Panel::Square,
            folio: Default::default(),
            #[cfg(feature = "dev-viewer")]
            audio: AuditionState::default(),
            #[cfg(feature = "dev-viewer")]
            listen_from: None,
            #[cfg(feature = "dev-viewer")]
            inspect_from: None,
            audio_available: true,
            #[cfg(feature = "dev-viewer")]
            inspect: None,
            #[cfg(feature = "dev-viewer")]
            gallery: Default::default(),
            practice: None,
            #[cfg(feature = "dev-viewer")]
            rival: None,
            comparison: None,
            gesture: Gesture::default(),
            coach: Default::default(),
            run: None,
            new_best: false,
            prior_best: None,
            wake: Wake::default(),
            timeline: Timeline::default(),
            pad: false,
            idle: 5.,
            want_mouse: false,
            quit: false,
            reset_cue: false,
            recall_told: false,
            cut_audio: false,
            notice: None,
            debt: 0.,
            feel: Feel::default(),
            opened_zoom: None,
            layout: Layout::default(),
            #[cfg(any(debug_assertions, feature = "live-tuning", test))]
            watch: Default::default(),
        }
    }
}

impl Session {
    pub fn reset(&mut self) {
        if self.transition_committed() {
            return;
        }
        self.timeline.pause(&mut self.controls);
        let held = std::mem::take(&mut self.controls).retry();
        self.restart();
        self.want_mouse &= !self.pad;
        self.controls = held;
    }
    /// A fresh activity takes no held input from the previous one.
    pub(super) fn restart(&mut self) {
        #[cfg(feature = "dev-viewer")]
        if self.rival.as_ref().is_some_and(|b| b.comparing_scouts)
            || (self.practice.is_some() && self.game.bats()[2])
        {
            return self.bat_trial(self.rival.is_some(), self.game.bats()[2]);
        }
        #[cfg(feature = "dev-viewer")]
        if self.rival.is_some() {
            return self.face_rival();
        }
        if let Some(c) = &self.comparison {
            if c.double_turn {
                self.double_turn();
            } else {
                self.compare(c.style);
            }
            return;
        }
        if let Some(run) = &self.run {
            self.start_run(run.place);
            self.reset_cue = true;
            return;
        }
        if self.night.is_some() {
            self.resume_journey(self.checkpoint.unwrap_or_default());
            return;
        }
        self.activity = self.activity.wrapping_add(1);
        self.cut_audio = true;
        let bell = self.practice.is_some();
        self.game = if bell {
            cf_gameplay::flight::drill::practice_flight()
        } else {
            Flight::default()
        };
        self.game.feel = self.feel;
        // Free flight and the bell practice use the square's collision.
        self.game.layout = self.layout;
        self.game.court = Court::square(&self.layout.square);
        self.practice = bell.then(Practice::default);
        self.gesture = Gesture::default();
        self.wake = Wake::default();
        #[cfg(feature = "dev-viewer")]
        {
            self.inspect = None;
        }
        self.panel = Panel::Square;
        self.timeline.clear();
        let zoom = self.camera.distance;
        self.camera = Camera::with(self.camera.tune);
        self.presented = None;
        self.preview_aim = None;
        self.committed_turn = 0.;
        self.camera.distance = zoom;
        self.controls = Controls::default();
        self.debt = 0.;
        self.menu = None;
        self.reset_cue = true;
        self.idle = 5.;
        self.notice = None;
    }
    pub fn notice(&self) -> Option<&'static str> {
        self.notice.map(|t| t.0)
    }
    pub fn tell(&mut self, tip: &'static str) {
        self.notice = Some((tip, 1.8));
    }
    pub(super) fn age_notice(&mut self, elapsed: f32) {
        if let Some((tip, left)) = self.notice {
            self.notice = (left > elapsed).then_some((tip, left - elapsed));
        }
    }
    pub(super) fn look_scale(&self) -> Vec2 {
        vec2(1., if self.options.invert { -1. } else { 1. }) * self.options.sensitivity
    }
    pub fn turn(&mut self, delta: Vec2) {
        if delta.is_finite() && delta.length_squared() > 1e-10 && self.menu.is_none() {
            self.coach.cancel_quay_turn();
            self.camera.turn(delta * self.look_scale());
            self.idle = 0.;
        }
    }
    /// A menu can open after another mouse packet but before its redraw.
    /// Commit the angle we actually showed, then discard the unseen inputs.
    pub(super) fn pause_controls(&mut self) {
        if let Some(aim) = self.preview_aim.take() {
            self.coach.reset_focus();
            self.camera
                .turn(vec2(self.camera.yaw - aim.x, aim.y - self.camera.elevation));
        }
        // Account for elapsed time even when a mouse turn exactly opposed
        // the held rate. A paused redraw must not add that rate back.
        self.committed_turn = self.debt.fract() as f32;
        self.timeline.pause(&mut self.controls);
    }
    pub fn advance(
        &mut self,
        seconds: f64,
        aspect: f32,
        #[cfg_attr(not(feature = "dev-viewer"), allow(unused_mut))] mut play: impl FnMut(Cue, f32, f32),
    ) -> (Pose, View) {
        if self.journal_open() {
            return self.journal_view(seconds.clamp(0., MAX_FRAME) as f32, aspect);
        }
        if self.title && !self.viewing() && !self.options.steady && self.panel.root() {
            self.title_age += seconds.clamp(0., MAX_FRAME) as f32;
        }
        if self.menu.is_some() && self.panel == Panel::Broken {
            self.fracture_age = (self.fracture_age + seconds.clamp(0., MAX_FRAME) as f32).min(3.);
        }
        #[cfg(feature = "dev-viewer")]
        if let Some(frame) = self.advance_viewer(seconds, aspect, &mut play) {
            return frame;
        }
        let scale = self.look_scale();
        let seconds = self.advance_live(seconds, play);
        let mut pose = self.game.interpolated(self.debt as f32);
        if self.title {
            pose.time = self.title_age;
        }
        // Show the accumulated angle immediately, including the fraction of
        // a tick that has not yet changed the player's heading.
        let court = self.night.as_ref().map_or(&self.game.court, |n| &n.scenery);
        let fraction = (self.debt as f32 - self.committed_turn).max(0.);
        let orbit = self.controls.orbit() * (DT * fraction);
        let fixed = vec2(self.camera.yaw, self.camera.elevation);
        let view = self
            .camera
            .preview(self.timeline.pending_look(), scale, |camera| {
                // Stick and arrow rates cancel Focus directly. Only mouse
                // motion passes through its accidental-movement threshold.
                camera.turn(orbit * scale);
                let aim = vec2(camera.yaw, camera.elevation);
                self.preview_aim = (aim != fixed).then_some(aim);
                self.aim_lift = if self.controls.slow() {
                    0.
                } else {
                    flight_lift(camera.elevation)
                };
                camera.update(pose, court, aspect, seconds as f32, self.options.steady)
            });
        let view = self.chase_lens(view, pose);
        let view = self.story_view(view, pose.center());
        #[cfg(feature = "dev-viewer")]
        let view = self.rival_view(view, pose.center());
        self.presented = Some(view);
        (pose, view)
    }
    /// Advance active play independently of obtaining a drawable. A surface
    /// retry can consume timed inputs and cues without presenting a new aim.
    pub(super) fn advance_live(
        &mut self,
        seconds: f64,
        mut play: impl FnMut(Cue, f32, f32),
    ) -> f64 {
        if self.menu.is_some() || self.viewing() {
            return 0.;
        }
        let seconds = self.timeline.advance(seconds);
        self.debt += seconds * f64::from(HZ);
        while self.debt + 1e-9 >= 1. {
            let preview = self.preview_aim.take();
            if std::mem::take(&mut self.reset_cue) {
                play(Cue::Reset, 0.8, 0.);
            }
            self.debt = (self.debt - 1.).max(0.);
            let (delta, recenter) = self.timeline.apply(&mut self.controls);
            self.coach.route_step(self.pad, recenter);
            if recenter {
                self.face_target();
            }
            let motion = self.camera.manual_motion(delta);
            let remaining = 1. - std::mem::take(&mut self.committed_turn);
            let turn = motion + self.controls.orbit() * (DT * remaining);
            if !recenter
                && turn.y == 0.
                && let Some(seen) = preview
            {
                self.camera.finish_pitch_preview(seen.y);
            }
            self.turn(turn);
            self.coach.note_hover(self.controls.slow());
            let point = if self.camera.following() {
                self.focus_point()
            } else {
                None
            };
            // Read the grip before the pan can level the view, but steer
            // with the heading reached on this same simulation step.
            let mut input = self.controls.sample(self.camera.yaw);
            let call = self.controls.take_recall();
            let grip = input.launch && self.mouse_aim() && !call && !input.land;
            self.camera.recenter_step(self.game.pose.feet, point, grip);
            input.yaw = self.camera.yaw;
            let strike = self.controls.take_strike();
            let group = self.controls.take_group();
            let ready = self.gesture.wind >= 1.;
            // Consume grip edges while the bow directs the dancer. A held
            // trigger must not wind the cloak or score a full draw here.
            if self.night.as_ref().is_some_and(Journey::in_bow) {
                input = Default::default();
            } else if self.rival_holds() {
                // The robe's bow takes the stick as well. A press made before
                // or during it must not leave the player flying on foot.
                input = Default::default();
                self.gesture = Default::default();
            } else {
                self.gesture.drive(self.style(), &mut input, call);
            }
            if !ready && self.gesture.wind >= 1. {
                play(Cue::LaunchReady, 0.78, 0.);
            }
            // Shorten the running stride while drawing the cloak so the
            // wind-up does not consume the lane to the second shoulder.
            if self.gesture.charging() && self.game.grounded() {
                input.movement *= 0.38 - 0.26 * self.gesture.wind;
            }
            if let Some(test) = &mut self.comparison {
                test.begin(input, strike);
                if test.waiting {
                    self.age_notice(DT);
                    continue;
                }
            }
            // Aim through the opening even if a quick call is already
            // pending. A physical hold alone never takes off in Launch.
            input.coast = self.mouse_aim()
                && self.style() == super::gesture::Style::Launch
                && !self.controls.slow();
            // A call keeps the physical stick and walking speed. Save that
            // line before the lens adds its automatic glide to the slip.
            let returning = cf_gameplay::flight::Release {
                movement: if self.controls.slow() {
                    input.movement * 0.18
                } else {
                    input.movement
                },
                yaw: input.yaw,
                turn: -self.controls.orbit().x * DT * self.look_scale().x,
                coast: input.coast,
            };
            // A buffered takeoff must not add the pilot's automatic
            // forward input to a return that is still in progress.
            let flying = self.game.opening()
                || ((input.held || input.launch) && !self.game.settling_return());
            if flying && self.mouse_aim() {
                pilot(
                    &mut input,
                    self.camera.elevation,
                    self.controls.slow(),
                    self.game.rounding_shoulder(),
                );
            } else if self.controls.slow() && !flying {
                // Keep walking through a jump or a return. Waiting for
                // touchdown here would turn a hover strafe into a sprint.
                input.movement = returning.movement;
            }
            #[cfg(feature = "dev-viewer")]
            if let Some(bout) = &mut self.rival {
                bout.guide(&self.game, &mut input, group, returning);
            }
            let before = self.game.pose;
            let mut e = if self.run.is_some() {
                self.fly_run(input, &mut play)
            } else if self.night.is_some() {
                self.travel_line((input, returning), strike, group, &mut play)
            } else {
                self.game.step(input)
            };
            if e.wall.is_some() {
                self.coach.remind();
            }
            if self.menu.is_some() {
                self.debt = 0.;
                break;
            }
            #[cfg(feature = "dev-viewer")]
            self.answer_rival(&mut e, input.yaw, &mut play);
            #[cfg(feature = "dev-viewer")]
            if (0..3).any(|i| self.game.just_folded(i)) {
                play(Cue::BatFold, 0.7, 0.);
            }
            if let Some(practice) = &mut self.practice {
                // Chimes are dormant for the duration of the bell exercise.
                e.rings = 0;
                e.complete = false;
                let feedback = practice.step(
                    &mut self.game,
                    before,
                    e,
                    strike,
                    (input, returning),
                    &mut play,
                );
                if feedback.short_call {
                    self.tell("Fly farther. Let the flock spread.");
                } else if feedback.hit {
                    self.tell("Caught by the wave");
                } else if feedback.interrupt {
                    self.tell("Charge interrupted");
                } else if feedback.rescue {
                    self.tell("Bell rescued");
                } else if feedback.ring {
                    self.tell("Bell answered");
                }
            }
            self.wake.observe(&self.game, e);
            if input.movement != Vec2::ZERO
                || input.held
                || input.lift != 0.
                || e.jump
                || e.impact > 0.
            {
                self.idle = 0.;
            } else {
                self.idle = (self.idle + DT).min(10.);
            }
            emit(e, &self.game, &mut play);
            // Voice the accepted impulse. Taps that are buffered or too
            // close together should not play a second downstroke.
            match self.game.pulse() {
                Some((Impulse::Beat, 0.)) => play(Cue::Wingbeat, 0.9, 0.),
                Some((Impulse::Carry, 0.)) => play(Cue::Carry, 0.72, 0.),
                _ => {}
            }
            self.age_notice(DT);
        }
        seconds
    }
    /// Wind in, let the downstroke open the view, absorb the heel landing.
    /// Sample the same curves as the dancer, without feeding an extra
    /// impulse back into the camera spring or altering the direction of aim.
    fn chase_lens(&self, mut view: View, pose: Pose) -> View {
        if self.options.steady || self.title {
            return view;
        }
        let wind = self.gesture.stance(self.debt as f32);
        // Hold a little space for the loose cloak after the launch pulse.
        // Its last fraction closes with the flock, even on a partial recall.
        let mut degrees = 0.30 * pose.scatter - 0.96 * wind - 0.49 * pose.landing;
        if let Some((stroke, age)) = self.wake.stroke(pose.time) {
            let peak = match stroke {
                Impulse::Launch(charge) => (0.78 + 1.04 * charge) * pose.scatter,
                Impulse::Beat => 0.72,
                Impulse::Carry => 0.41,
                Impulse::None => 0.,
            };
            let t = stroke.progress(age);
            let pulse = (t / 0.31).min((1. - t) / 0.69);
            degrees += peak * pulse * pulse * (3. - 2. * pulse);
        }
        view.fov += degrees.to_radians();
        view
    }
    // Use the same unrung chime or swinging bell for both the HUD and
    // a requested turn. A spent shoulder is no longer a target.
    pub(super) fn exercise_marker(&self, p: Pose) -> Option<glam::Vec3> {
        use cf_gameplay::flight::drill::{Answer, Phase};
        #[cfg(feature = "dev-viewer")]
        if let Some(bout) = &self.rival {
            return Some(bout.rival.pose.center());
        }
        if let Some(practice) = &self.practice {
            let d = &practice.drill;
            return (d.answer == Answer::Loose
                || (d.phase == Phase::Windup && d.answer == Answer::None))
                .then(|| d.target(p.time));
        }
        CHIMES
            .get(super::guidance::next_chime(self.game.chimes))
            .map(|chime| chime.center)
    }
    /// The frame as play shows it. The Dev viewer starts here and swaps in
    /// its own take.
    pub(super) fn live_world(&self) -> World<'_> {
        World {
            study: Default::default(),
            title: self.title,
            guidance: self.options.guidance,
            route_help: self.fade(self.game.pose).route,
            fitting: self.fitting(),
            steady: self.options.steady,
            wind: self.gesture.stance(self.debt as f32),
            run: self.run.as_ref(),
            night: self.night.as_ref(),
            game: &self.game,
            wake: &self.wake,
            practice: self.practice.as_ref(),
            #[cfg(feature = "dev-viewer")]
            rival: self.rival.as_ref(),
            effects: super::gpu::Effects {
                inspection: self.fitting().is_some(),
                ..self.options.effects
            },
            stage: Default::default(),
        }
    }
    // An edge received late in a long redraw must not steer earlier steps
    // or rescue a bell that expired while the previous frame was drawn.
    fn input_step(&self, since_redraw: f64) -> Option<usize> {
        if self.menu.is_some() || self.viewing() || !since_redraw.is_finite() {
            return None;
        }
        let elapsed = self.debt + self.timeline.elapsed(since_redraw) * f64::from(HZ);
        Some(((elapsed - 1e-9).ceil() as usize).saturating_sub(1))
    }
    pub fn queue(&mut self, action: Action, since_redraw: f64) {
        if self.menu.is_some() || self.viewing() {
            self.controls.release(action);
        } else if let Some(step) = self.input_step(since_redraw) {
            if let Action::RightMouse(down) = action
                && self.separate_call()
            {
                if down {
                    self.timeline.push(step, Action::Recall);
                }
            } else {
                self.timeline.push(step, action);
            }
        }
    }
    pub fn mouse_look(&mut self, delta: Vec2, since_redraw: f64) {
        if let Some(step) = self.input_step(since_redraw)
            && delta.is_finite()
        {
            self.timeline.motion(step, delta);
            self.pad = false;
        }
    }
}

// Flight follows the lens. Pitch still works when steering
// sideways or backwards. A deliberate brake gives the mask a fixed perch
// for looking around, with a slow strafe available to adjust the line.
/// Regular has no viewer and no sound desk. Shared host code asks and hears no.
#[cfg(not(feature = "dev-viewer"))]
impl Session {
    pub(super) fn viewing(&self) -> bool {
        false
    }
    pub fn listening(&self) -> bool {
        false
    }
    pub fn reel_audio(&self) -> Option<(u64, bool)> {
        None
    }
    pub fn mouse_drag(&mut self, _: Vec2) {}
    pub(super) fn viewer_button(&mut self, _: gilrs::Button) {}
    pub(super) fn viewer_text(&mut self, _: Option<&str>) -> bool {
        false
    }
    pub(super) fn viewer_wheel(&mut self, _: Option<Vec2>, _: Vec2, _: f32) -> bool {
        false
    }
    pub fn world(&self) -> World<'_> {
        self.live_world()
    }
}

fn pilot(input: &mut cf_gameplay::flight::Input, elevation: f32, brake: bool, rounding: bool) {
    if brake {
        input.hover = true;
        input.lift = 0.;
        input.movement *= 0.22;
        return;
    }
    // A resting stick means fly forward. Blend in small deflections so
    // drifting across the dead zone never changes forward speed abruptly.
    // During a sleeve turn the horizontal line belongs to the check.
    // Actual stick or key input can still steer out. Keep mouse pitch live.
    if !rounding {
        let steer = (input.movement.length() / 0.55).min(1.);
        let bearing = Vec2::Y.lerp(input.movement, steer * steer * (3. - 2. * steer));
        // Sideways deflection is a bank at cruise speed. Ease the original
        // throttle back in only when pulling aft, before the reversal.
        let back = (-input.movement.y / 0.22).clamp(0., 1.);
        input.movement = bearing
            .normalize_or_zero()
            .lerp(bearing, back * back * (3. - 2. * back));
    }
    input.lift = flight_lift(elevation);
    // Keep the low pass and normal banks at full speed. Near vertical,
    // spend more of the motion on height so looking nearly straight up
    // doesn't carry the Saint half a street past a high lantern.
    let steep = (((LEVEL - elevation).abs() - 0.73) / 0.5).clamp(0., 1.);
    input.movement *= 1. - 0.82 * steep * steep * (3. - 2. * steep);
    // A resting stick has already become forward flight. Only a deliberate
    // pullback can cancel it here. Suppress the neutral takeoff glide even
    // if the launch is buffered, leaving a sleeve's own turn alone.
    input.hover = !rounding && input.movement.length_squared() < 0.0004;
}

fn flight_lift(elevation: f32) -> f32 {
    let pitch = LEVEL - elevation;
    // Frame a low bell from just above without accidentally diving into
    // the stones. True horizontal and the normal chase view are both level.
    let (zone, extent) = if pitch > 0. {
        (0.14, 0.53)
    } else {
        (0.175, 0.62)
    };
    let lean = ((pitch.abs() - zone) / extent).clamp(0., 1.);
    lean * (0.76 + 0.24 * lean) * pitch.signum()
}

pub(super) fn emit(e: Events, game: &Flight, mut play: impl FnMut(Cue, f32, f32)) {
    let p = game.pose;
    if e.step {
        play(
            Cue::Step,
            (p.horizontal_speed() / 10.).clamp(0.2, 1.),
            p.stride.cos().signum() * 0.08,
        );
    }
    if e.jump {
        play(Cue::Jump, 0.76, 0.);
    }
    if e.split {
        let draw = match game.pulse() {
            Some((Impulse::Launch(draw), 0.)) => draw,
            _ => 0.45,
        };
        play(Cue::Split, draw, 0.);
    }
    if e.anchored {
        // Keep this short enough to hear the next call or a warning.
        play(Cue::Brace, 0.42, 0.);
    }
    if e.recall {
        play(Cue::Recall, 0.85, 0.);
    }
    let count = p.home.iter().filter(|&&h| h).count();
    #[cfg(feature = "dev-viewer")]
    let mut arrivals = game
        .bats()
        .into_iter()
        .enumerate()
        .filter_map(|(i, bat)| game.just_arrived(i).then_some(bat));
    for i in count.saturating_sub(e.wings as usize)..count {
        #[cfg(feature = "dev-viewer")]
        if arrivals.next() == Some(true) {
            play(Cue::BatHome, 0.76, [-0.42, 0.38, 0.][i]);
            continue;
        }
        play(
            Cue::ARRIVALS[i],
            0.55 + i as f32 * 0.22,
            [-0.42, 0.38, 0.][i],
        );
    }
    if e.impact > 0. {
        play(
            if count == 3 {
                Cue::Land
            } else {
                Cue::LightLand
            },
            e.impact,
            0.,
        );
    }
    for (i, ring) in CHIMES.iter().enumerate() {
        if e.rings & (1 << i) != 0 {
            let pan = (ring.center - p.center()).dot(p.forward().cross(glam::Vec3::Y)) * 0.24;
            play(Cue::Ring, 0.97, pan.clamp(-0.6, 0.6));
        }
    }
    if e.complete {
        play(Cue::Complete, 1., 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::super::panel::Choice;
    use super::*;
    fn route(fps: u32) -> Session {
        let mut s = Session::default();
        for j in 0..fps * 4 {
            if j == 0 {
                s.key(Key::KeyW, true);
            }
            if j == fps / 2 {
                s.key(Key::ShiftLeft, true);
                s.key(Key::ShiftLeft, false);
                s.mouse_look(vec2(0., -0.67), 0.);
            }
            if j == fps {
                s.key(Key::ArrowRight, true);
                s.mouse_look(vec2(0., 0.67), 0.);
            }
            if j == fps * 2 {
                s.key(Key::ArrowRight, false);
                s.mouse_look(vec2(0., 0.73), 0.);
            }
            if j == fps * 5 / 2 {
                s.queue(Action::RightMouse(true), 0.);
                s.mouse_look(vec2(0., -0.73), 0.);
            }
            s.advance(1. / f64::from(fps), 1.6, |_, _, _| {});
        }
        s
    }
    #[test]
    fn same_flown_bank_at_30_60_120_and_144_hz() {
        let a = route(120);
        assert_eq!(a.game.ticks, 480);
        assert!(a.game.grounded());
        for fps in [30, 60, 144] {
            let b = route(fps);
            assert_eq!(a.game.pose, b.game.pose);
            assert_eq!(a.game.chimes, b.game.chimes);
            assert_eq!(a.camera.yaw, b.camera.yaw);
        }
    }
    #[test]
    fn forced_pause_discards_elapsed_time_and_releases_inputs() {
        let mut s = Session::default();
        s.key(Key::KeyW, true);
        s.advance(0.05, 1.6, |_, _, _| {});
        s.suspend();
        let old = s.game.pose;
        s.advance(10., 1.6, |_, _, _| {});
        assert_eq!(s.game.pose, old);
        s.key(Key::Escape, true);
        s.advance(0.05, 1.6, |_, _, _| {});
        assert!(s.game.pose.horizontal_speed() < old.horizontal_speed());
        assert_eq!(s.game.ticks, 12);
    }
    #[test]
    fn changing_light_and_guides_preserves_the_active_flight() {
        let mut s = route(60);
        let p = s.game.pose;
        s.key(Key::Escape, true);
        s.panel = Panel::Picture;
        s.menu = s
            .panel
            .rows()
            .iter()
            .position(|&item| item == Choice::Bloom);
        s.choose(1, true);
        assert!(!s.options.effects.bloom);
        s.panel = Panel::Controls;
        s.menu = s
            .panel
            .rows()
            .iter()
            .position(|&item| item == Choice::Guidance);
        // One row steps through Full, Light and Off.
        use crate::flight::guidance::Level;
        s.choose(1, true);
        assert_eq!(s.options.guidance, Level::Light);
        s.choose(1, false);
        assert_eq!(s.options.guidance, Level::Off);
        assert_eq!(s.game.pose, p);
        s.reset();
        assert_eq!(s.options.guidance, Level::Off);
        assert!(s.menu.is_none() && s.game.ticks == 0);
    }

    #[test]
    fn centering_while_holding_forward_has_one_line_at_every_frame_rate() {
        let play = |fps| {
            let mut s = Session::default();
            s.turn(vec2(1.49, 0.35));
            s.key(Key::Tab, true);
            s.key(Key::KeyW, true);
            s.key(Key::ShiftLeft, true);
            s.key(Key::ShiftLeft, false);
            for _ in 0..fps {
                s.advance(1. / f64::from(fps), 1.6, |_, _, _| {});
            }
            s.game.pose.feet
        };
        for fps in [30, 60, 144] {
            assert_eq!(play(120), play(fps));
        }
    }
    #[cfg(feature = "dev-viewer")]
    #[test]
    fn freezing_under_the_deck_keeps_the_camera_and_cannot_orbit_through_the_span()
    -> super::super::Result<()> {
        let mut s = Session::default();
        s.key(Key::KeyW, true);
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
        for _ in 0..220 {
            s.advance(1. / 120., 1.6, |_, _, _| {});
            if s.game.pose.feet.z < -2. {
                break;
            }
        }
        s.camera.elevation = 60f32.to_radians();
        let (mask, live) = s.advance(1. / 120., 1.6, |_, _, _| {});
        assert!((mask.feet.z + 2.).abs() < 0.35);
        s.key(Key::KeyI, true);
        let (_, frozen) = s.advance(0.01, 1.6, |_, _, _| {});
        assert_eq!(
            live.matrix(),
            frozen.matrix(),
            "entering inspection must keep the view"
        );
        let study = s.inspect.as_mut().ok_or("Missing inspection")?;
        for _ in 0..72 {
            study.turn(vec2(0.087, 0.002));
            let v = study.view(1.6);
            assert!(v.matrix().is_finite());
            assert!(
                study.sample.court.camera_limit(mask.center(), v.eye, 0.07) > 0.998,
                "deck occluded mask at eye {:?}",
                v.eye
            );
        }
        study.reset();
        assert_eq!(live.matrix(), study.view(1.6).matrix());
        Ok(())
    }
    #[test]
    fn pause_keeps_the_visible_aim_and_discards_unseen_input() {
        for key in [
            Key::Escape,
            Key::Enter,
            #[cfg(feature = "dev-viewer")]
            Key::KeyI,
            #[cfg(feature = "dev-viewer")]
            Key::KeyO,
        ] {
            let mut s = Session::default();
            s.resume_journey(Default::default());
            s.options.sensitivity = 1.5;
            s.options.invert = true;
            s.mouse_look(vec2(0.06, -0.12), 0.006);
            let (_, shown) = s.advance(1. / 144., 1.6, |_, _, _| {});
            assert_eq!(s.game.ticks, 0);
            assert_eq!(s.camera.yaw, 0.);
            s.mouse_look(vec2(0.11, 0.2), 0.0001);
            s.key_at(Key::Space, true, 0.00015);
            s.key_at(key, true, 0.00025);
            let (_, paused) = s.advance(0.05, 1.6, |_, _, _| {});
            s.key(if key == Key::KeyO { key } else { Key::Escape }, true);
            let (_, resumed) = s.advance(0.003, 1.6, |cue, _, _| assert_ne!(cue, Cue::Jump));
            for view in [paused, resumed] {
                assert!(
                    (shown.aim - shown.eye).angle_between(view.aim - view.eye) < 0.0001,
                    "{key:?}"
                );
            }
            assert!((s.camera.yaw + 0.09).abs() < 1e-5);
            assert!((s.camera.elevation - 0.307).abs() < 1e-5);
            assert!(s.game.grounded());
        }
    }

    #[test]
    fn fractional_turns_fill_high_refresh_frames_without_changing_fixed_steps() {
        for stick in [false, true] {
            let mut reference = None;
            for fps in [120, 30, 60, 90, 144] {
                let mut s = Session::default();
                s.options.steady = true;
                if stick {
                    s.queue(Action::Axis(gilrs::Axis::RightStickX, 1.), 0.);
                } else {
                    s.key(Key::ArrowRight, true);
                }
                let (_, mut previous) = s.advance(0., 1.6, |_, _, _| {});
                let mut repeated = 0;
                let mut cues = vec![];
                for i in 0..fps {
                    let aspect = if i < fps / 2 { 1.6 } else { 4. / 3. };
                    let (_, view) =
                        s.advance(1. / f64::from(fps), aspect, |cue, _, _| cues.push(cue));
                    let turn = (previous.aim - previous.eye)
                        .with_y(0.)
                        .angle_between((view.aim - view.eye).with_y(0.))
                        .to_degrees();
                    repeated += usize::from(turn < 0.001);
                    previous = view;
                }
                assert!(
                    repeated <= 1,
                    "{fps}Hz, stick {stick}, {repeated} repeated frames"
                );
                assert_eq!(s.game.ticks, 120);
                let result = (s.game.pose, s.camera.yaw, cues);
                if let Some(expected) = &reference {
                    assert_eq!(&result, expected);
                } else {
                    reference = Some(result);
                }
            }
        }
    }

    #[test]
    fn a_paused_fractional_orbit_counts_once_even_if_released_in_the_menu() {
        for released in [false, true] {
            let mut s = Session::default();
            s.key(Key::ArrowRight, true);
            s.advance(1.5 / f64::from(HZ), 1.6, |_, _, _| {});
            s.pause(true);
            assert!((s.camera.yaw + 1.5 * 3. * DT).abs() < 1e-5);
            if released {
                s.key(Key::ArrowRight, false);
            }
            s.pause(false);
            s.advance(0.5 / f64::from(HZ), 1.6, |_, _, _| {});
            let expected = if released { 1.5 } else { 2. };
            assert!((s.camera.yaw + expected * 3. * DT).abs() < 1e-5);
        }
    }
}

//! A second camera and isolated samples. The live journey never advances here.
mod studies;
use super::{camera::View, wake::Wake};
use cf_gameplay::flight::{
    CHIMES, Court, Flight, HZ, Input, OX, Pose,
    journey::{Journey, rehearsal::outing::OutingReel},
    wrap,
};
use glam::{Quat, Vec2, Vec3, vec3};
use std::f32::consts::PI;

mod framing;
mod outing;
mod replay;
mod story;
mod subjects;
use super::{session::Session, sound::Cue};
use Subject::*;
use replay::Replay;
pub(in crate::flight) use subjects::Subject;

const BELL_TAKE: u16 = 6 * HZ as u16;

pub(in crate::flight) struct Inspection {
    pub subject: Subject,
    pub sample: Flight,
    pub colony: usize,
    pub night: Option<Journey>,
    pub wake: Wake,
    pub playing: bool,
    pub tick: u16,
    pub frozen: Pose,
    pub yaw: f32,
    pub elevation: f32,
    pub distance: f32,
    pub held: bool,
    original: View,
    steady: bool,
    scenery: Court,
    anchor: Vec3,
    adjusted: bool,
    framing: Option<framing::Framing>,
    debt: f64,
    rate: f64,
    reel: Option<Replay>,
    // Changes only at discontinuities in the timeline. The window uses it
    // to cut old voices before queuing the first sound of a new take.
    pub generation: u64,
    cues: Vec<(Cue, f32, f32)>,
}
impl Inspection {
    pub fn new(frozen: Pose, original: View, scenery: &Court, steady: bool) -> Self {
        // Preserve the actual perspective through a freeze, including the
        // retracted boom and automatic tilt. Orbit the point on the same sight
        // line that is closest to the held pose.
        let ray = (original.aim - original.eye).normalize();
        let distance = (frozen.center() - original.eye).dot(ray).max(0.57);
        let anchor = original.eye + ray * distance;
        let mut study = Self {
            subject: Moment,
            sample: Flight::default(),
            colony: 0,
            night: None,
            scenery: scenery.clone(),
            wake: Wake::default(),
            playing: false,
            tick: 0,
            frozen,
            yaw: 0.,
            elevation: 0.,
            distance,
            held: false,
            original,
            steady,
            anchor,
            adjusted: false,
            framing: None,
            debt: 0.,
            rate: 1.,
            reel: None,
            generation: 0,
            cues: Vec::new(),
        };
        study.reset();
        study
    }
    pub fn cycle(&mut self, step: i32) {
        let count = Subject::ALL.len() as i32;
        let index = (self.subject as i32 + step.rem_euclid(count)) % count;
        self.select(Subject::ALL[index as usize]);
    }
    pub fn select(&mut self, subject: Subject) {
        self.subject = subject;
        self.reset();
    }
    pub fn replay(&self) -> Option<&Session> {
        self.reel.as_ref().map(Replay::session)
    }
    pub fn drain_cues(&mut self, mut play: impl FnMut(Cue, f32, f32)) {
        for (cue, weight, pan) in self.cues.drain(..) {
            play(cue, weight, pan);
        }
    }
    pub fn rate(&self) -> f64 {
        self.rate
    }
    pub fn set_rate(&mut self, rate: f64) {
        if matches!(rate, 0.25 | 0.5 | 1. | 2.) {
            self.rate = rate;
        }
    }
    pub fn following(&self) -> bool {
        !self.adjusted
    }
    pub fn detail(&self) -> bool {
        self.subject != Moment || self.adjusted
    }
    fn rewind(&mut self) {
        self.tick = 0;
        self.wake = Wake::default();
        self.reel = Replay::new(self.subject, self.steady);
        if matches!(self.subject, Pearl | SilkTurn | LanternBoat) {
            let (night, game) = outing::detail(self.subject);
            self.night = Some(night);
            self.sample = game;
        } else if matches!(
            self.subject,
            Tailor | Float | Beetle | Mixed | Bow | Children | Spectators
        ) && let Some((game, night)) = story::bookmark(self.subject)
        {
            self.sample = game;
            self.night = Some(night);
        } else {
            self.sample = Flight::default();
            if self.subject == Motion {
                use cf_gameplay::flight::Species;
                self.sample.groups = Species::ALL
                    .get(self.colony)
                    .map_or(Species::ALL, |&s| [s; 3]);
            }
            self.night = None;
        }
    }
    fn cut(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.cues.clear();
    }
    pub fn reset(&mut self) {
        self.cut();
        self.rewind();
        self.held = false;
        self.debt = 0.;
        self.playing = self.subject != Moment;
        let opening = self.subject.clip().map_or(0, |clip| clip.opening);
        for _ in 0..opening {
            self.simulate();
        }
        self.recenter();
    }
    pub fn recenter(&mut self) {
        self.held = false;
        self.adjusted = false;
        self.framing = None;
        (self.yaw, self.elevation, self.distance) = match self.subject {
            Moment => {
                let arm = self.original.eye - self.anchor;
                (
                    arm.x.atan2(arm.z),
                    arm.y.atan2(arm.with_y(0.).length()),
                    arm.length(),
                )
            }
            Saint => (PI + 0.42, 0.12, 3.65),
            Mask => (PI + 0.22, 0.03, 1.09),
            Motion => (1.9, 0.16, 5.95),
            Flock => (-1.05, 0.32, 6.4),
            Guardian => (-0.47, 0.18, 11.6),
            Bell => (1.20, 0.09, 3.5),
            Chime => (0.36, 0.13, 8.9),
            Lantern => (-1.1, 0.04, 3.35),
            Carp => (0.41, 0.20, 10.1),
            Square => (0.20, 0.48, 32.),
            Tailor => (0.24, 0.14, 3.65),
            Float => (0.39, 0.17, 11.2),
            Beetle => (2.23, 0.52, 2.48),
            Pearl => (-0.37, 0.095, 3.63),
            LanternBoat => (2.09, 0.205, 2.94),
            SilkTurn => (-0.26, 0.135, 7.4),
            Mixed => (-2.34, 0.54, 8.4),
            Bow => (1.17, 0.18, 10.85),
            Children => (0.15, 0.18, 8.35),
            Spectators => (1.24, 0.14, 4.7),
            _ => self.reel.as_ref().map_or((0., 0., 5.), Replay::orbit),
        };
    }
    fn detach(&mut self) {
        if !self.adjusted
            && let Some(reel) = &self.reel
        {
            (self.yaw, self.elevation, self.distance) = reel.orbit();
        }
        self.adjusted = true;
    }
    pub fn turn(&mut self, delta: Vec2) {
        if delta.is_finite() && delta.length_squared() > 1e-12 {
            self.detach();
            self.yaw = wrap(self.yaw - delta.x);
            self.elevation = (self.elevation + delta.y).clamp(-1.38, 1.46);
        }
    }
    pub fn zoom(&mut self, amount: f32) {
        if amount.is_finite() && amount.abs() > 1e-6 {
            self.detach();
            self.distance = (self.distance * (-0.115 * amount).exp()).clamp(0.57, 64.);
        }
    }
    pub fn play(&mut self) {
        if self.subject == Moment {
            self.subject = Motion;
            self.reset();
        } else {
            self.playing = !self.playing;
            self.cut();
        }
    }
    fn simulate(&mut self) {
        if self
            .subject
            .clip()
            .is_some_and(|clip| self.tick >= clip.last)
        {
            // This redraw may include the previous ending and the next
            // opening. Only carry cues from the take that is visible.
            self.cut();
            if self.reel.as_mut().and_then(|r| r.restore(self.tick, 0)) == Some(0) {
                self.tick = 0;
            } else {
                self.rewind();
            }
            return;
        }
        let tick = self.tick;
        if let Some(reel) = &mut self.reel {
            let audible = self.playing;
            let cues = &mut self.cues;
            if let Err(reason) = reel.step(tick, &mut |cue, weight, pan| {
                if audible {
                    cues.push((cue, weight, pan));
                }
            }) {
                self.playing = false;
                self.debt = 0.;
                self.cues.clear();
                eprintln!("Stopped {} at tick {tick}: {reason}", self.subject.name());
                return;
            }
            self.tick = self.tick.saturating_add(1);
            return;
        }
        let input = match self.subject {
            Motion => Input {
                movement: if (12..245).contains(&tick) {
                    Vec2::Y
                } else {
                    Vec2::ZERO
                },
                launch: tick == 67,
                held: (67..151).contains(&tick),
                lift: if (67..86).contains(&tick) { 1. } else { 0. },
                ..Default::default()
            },
            SilkTurn => Input {
                launch: tick == 0,
                held: tick < 83,
                movement: if tick < 45 {
                    Vec2::Y
                } else if tick < 65 {
                    Vec2::X
                } else if tick < 83 {
                    // Ease out before reaching the hanging cloth.
                    Vec2::new(0.48, 0.62)
                } else {
                    Vec2::ZERO
                },
                lift: if tick < 28 { 0.82 } else { 0. },
                ..Input::default()
            },
            // Release beyond the post. Only a genuine return can flick the strips.
            Mixed => Input {
                movement: Vec2::Y,
                launch: tick == 0,
                held: self.sample.pose.feet.z > -1.42,
                ..Default::default()
            },
            Flock => Input {
                launch: tick == 0,
                held: true,
                lift: if tick < 26 { 1. } else { 0. },
                ..Default::default()
            },
            _ => Input::default(),
        };
        let e = if let Some(night) = &mut self.night {
            // Follow the oarsman through the race with the same inputs
            // as the wide shot. Detail studies are always silent.
            let (input, strike) = if self.subject == LanternBoat {
                OutingReel::RainGallery.input(tick, night, &self.sample)
            } else {
                (input, false)
            };
            night.step(&mut self.sample, input, strike).flight
        } else {
            self.sample.step(input)
        };
        self.wake.step(self.sample.pose, e);
        self.tick = self.tick.saturating_add(1);
    }
    pub fn advance(&mut self, seconds: f64) {
        self.cues.clear();
        if !self.playing || !seconds.is_finite() {
            return;
        }
        let rate = self.subject.base_rate();
        self.debt += seconds.clamp(0., 0.1) * f64::from(HZ) * rate * self.rate;
        while self.playing && self.debt + 1e-9 >= 1. {
            self.simulate();
            self.debt = (self.debt - 1.).max(0.);
        }
    }
    pub fn nudge(&mut self, dir: i32) {
        if self.subject.clip().is_none() {
            self.subject = Motion;
            self.reset();
        }
        let count = i32::from(self.subject.last_tick().unwrap_or(0)) + 1;
        self.seek(((i32::from(self.tick) + dir.rem_euclid(count)) % count) as u16);
    }
    // Sample the rehearsed input, including the landing of this colony.
    // A colony change preserves an orbit and the current frame.
    pub fn cloak(&mut self, landing: bool, keep: bool) {
        let tick = if keep && self.subject == Motion {
            let tick = self.tick;
            self.rewind();
            tick
        } else {
            self.select(Motion);
            73
        };
        self.seek(tick);
        if landing {
            let last = Motion.last_tick().unwrap_or_default();
            while self.tick < last && self.pose().landing <= 0. {
                self.simulate();
            }
            self.seek(self.tick.saturating_add(6));
        }
    }

    pub fn seek(&mut self, tick: u16) {
        self.playing = false;
        self.cut();
        self.debt = 0.;
        let Some(last) = self.subject.last_tick() else {
            return;
        };
        let next = tick.min(last);
        if let Some(reel) = &mut self.reel
            && let Some(restored) = reel.restore(self.tick, next)
        {
            self.tick = restored;
        } else if next < self.tick {
            self.rewind();
        }
        while self.tick < next {
            let before = self.tick;
            self.simulate();
            if before == self.tick {
                break;
            }
        }
    }
    pub fn pose(&self) -> Pose {
        let replay = self.replay();
        let sample = replay.map_or(&self.sample, |s| &s.game);
        if self.subject == Moment {
            self.frozen
        } else if self.playing && replay.is_none_or(|s| s.menu.is_none()) {
            sample.interpolated(self.debt as f32)
        } else {
            sample.pose
        }
    }
    pub fn view(&self, aspect: f32) -> View {
        if !self.detail() {
            return View {
                aspect,
                ..self.original
            };
        }
        let p = self.pose();
        if let Some(reel) = &self.reel {
            return reel.view(
                aspect,
                p,
                self.adjusted
                    .then_some((self.yaw, self.elevation, self.distance)),
            );
        }
        let aim = match self.subject {
            Moment => {
                let c = p.center();
                c.lerp(self.anchor, self.scenery.camera_limit(c, self.anchor, 0.17))
            }
            Saint => p.feet + Vec3::Y * 0.94,
            Mask => p.feet + Vec3::Y * 1.58,
            Motion => p.feet + Vec3::Y,
            Flock => p.center() - p.forward() * 0.6,
            Guardian => OX + Vec3::Y * 2.42,
            Bell => OX + vec3(2.5, 2.1, -0.25),
            Chime => CHIMES[0].center,
            Lantern => vec3(23.27, 2.74, 0.),
            Carp => vec3(-29.6, 18.5, -27.7),
            Square => vec3(0., 5., -3.),
            Tailor => vec3(-2.72, 1.09, 17.1),
            Children => vec3(0.15, 1., 16.87),
            Spectators => vec3(-21.8, 1.26, -18.66),
            Float => self.sample.float_center().unwrap_or_default() + Vec3::Y * 2.22,
            Beetle => self.night.as_ref().map_or(p.center(), |n| n.beetle(p)),
            // Track the outside group so the camera keeps its long arc as
            // the first two groups collapse into the caller.
            Mixed => p.center().lerp(p.flock[2], 0.48),
            Pearl => cf_gameplay::flight::journey::opera::reprise::EYE + vec3(-0.06, 0.354, -0.95),
            SilkTurn => p.center().lerp(p.flock[0], 0.49),
            LanternBoat => self.night.as_ref().map_or(p.center(), |n| {
                super::opera::boat_position(n, &self.sample, p) + Vec3::Y * 0.55
            }),
            Bow => self
                .night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .map_or(p.center(), |o| o.origin() + vec3(0., 2.08, 1.66)),
            _ => p.center(),
        };
        let axis =
            Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.elevation) * Vec3::Z;
        let mut eye = aim + axis * self.distance;
        if self.subject == Moment {
            // A free orbit may otherwise put the viewer above the bridge
            // looking down at the roof, or inside the Ox.
            let court = &self.scenery;
            eye = aim.lerp(eye, court.camera_limit(aim, eye, 0.14));
            let c = p.center();
            eye = c.lerp(eye, court.camera_limit(c, eye, 0.13));
        }
        eye.y = eye.y.max(0.16);
        let degrees: f32 = if self.subject == Pearl { 44. } else { 39. };
        let mut fov = degrees.to_radians();
        if self.subject == Moment {
            fov = self.original.fov;
        } else if self.night.is_some() && aspect < 16. / 9. {
            // Retain the horizontal field for both partners and both routes
            // as the window narrows. Orbit and zoom use the same world units.
            fov = 2. * ((fov * 0.5).tan() * (16. / 9.) / aspect.max(0.5)).atan();
        }
        View {
            eye,
            aim,
            aspect,
            fov,
        }
    }
}
#[cfg(test)]
mod tests;

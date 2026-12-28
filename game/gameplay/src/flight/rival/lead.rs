//! The third exchange. The robe flies one of four lines, sends its own bird
//! ahead, passes it, calls it home along that line and lands open.
use super::{Act, Feedback, Flight, Rival, STRIDE, TOUCH, Vec3, beats, body, ease, phase, turns};
use crate::flight::{DT, HZ, approach, damp, wrap};

/// The four lines join into one circuit, so a miss leads straight into a
/// different line. Each has its own heading, bend and distance. All of them
/// cross the open paving south of the bridge, with room behind for a lens.
pub(super) const MARKS: [Vec3; 4] = [
    Vec3::new(11., 0., 18.),
    Vec3::new(-11., 0., 20.),
    Vec3::new(9., 0., 22.),
    Vec3::new(-9., 0., 22.),
];
const BENDS: [Vec3; 4] = [
    Vec3::new(0., 0., 13.),
    Vec3::new(0., 0., 34.),
    Vec3::new(0., 0., 22.),
    Vec3::new(2., 0., 6.),
];
/// Beats from takeoff to landing, and how long it then stays open.
const FLIGHT: f32 = 4.;
pub(super) const OPEN: f32 = 6.;
const SEND: f32 = 1.;
const PASS: f32 = 2.;
const CALL: f32 = 3.;
/// Low enough for the Saint's own level pass to follow.
const HEIGHT: f32 = 0.9;
/// The Saint has to come this close before the robe leaves.
const COMPANY: f32 = 10.5;
const BIRD: f32 = 31.;
/// Flying the same way with the robe this close ahead is flying after it.
/// A beat of that earns the opening. Hanging in the air nearby does not.
const AFTER: f32 = 12.;
const KEPT: f32 = 1.;

/// The robe's own scout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bird {
    pub at: Vec3,
    pub previous: Vec3,
    from: Vec3,
    /// How far along the robe's line it waits, or has come home.
    along: f32,
    /// The robe has passed it and it now comes home along the line.
    pub homing: bool,
    passed: bool,
}

impl Bird {
    pub fn waiting(&self) -> bool {
        self.passed && !self.homing
    }

    pub(super) fn along(&self) -> f32 {
        self.along.min(1.)
    }
}

/// Position on a line, from its mark at zero to the next mark at one.
pub(super) fn path(leg: usize, t: f32) -> Vec3 {
    let [a, b] = [leg, leg + 1].map(|i| MARKS[i % MARKS.len()]);
    let bend = BENDS[leg % BENDS.len()];
    let u = 1. - t;
    let rise = ease(t / 0.16) * (1. - ease((t - 0.84) / 0.16));
    (a * (u * u) + bend * (2. * u * t) + b * (t * t)).with_y(HEIGHT * rise)
}

/// The same line at the height of the robe's chest.
fn over(leg: usize, t: f32) -> Vec3 {
    path(leg, t) + Vec3::Y * 1.1
}

/// Leave and land gently at an even pace between.
fn pace(time: f32) -> f32 {
    const IN: f32 = 0.14;
    const OUT: f32 = 0.2;
    let t = time.clamp(0., 1.);
    let full = 1. - (IN + OUT) / 2.;
    let area = if t < IN {
        t * t / (2. * IN)
    } else if t < 1. - OUT {
        t - IN / 2.
    } else {
        full - (1. - t) * (1. - t) / (2. * OUT)
    };
    area / full
}

impl Rival {
    fn heading(&self) -> Vec3 {
        path(self.leg, 0.05) - path(self.leg, 0.)
    }

    pub(super) fn lead(&mut self, game: &Flight, exposed: bool, out: &mut Feedback) {
        let saint = game.pose;
        match self.act {
            Act::Cross => {
                let mark = MARKS[self.leg];
                let far = self.held.feet.distance(mark);
                let span = (far / 13. * HZ).max(f32::from(beats(1.)));
                let t = (f32::from(self.age) / span).min(1.);
                let hop = 4. * t * (1. - t) * (far * 0.11).clamp(0.2, 2.6);
                let next = self.held.feet.lerp(mark, ease(t)) + Vec3::Y * hop;
                // Round whatever stands between, which can take longer.
                let next = body::reach(self.pose.feet, next, STRIDE, &game.court);
                self.carry(next, far > 2.5 && (0.06..0.9).contains(&t));
                if t >= 1. && self.pose.feet.distance(mark) < 0.05 {
                    self.enter(Act::Ready);
                }
            }
            Act::Ready => {
                self.carry(MARKS[self.leg], false);
                self.turn_to(self.heading());
                let near = saint.feet.distance(self.pose.feet) < COMPANY;
                if near && !exposed && out.beat && self.age >= beats(1.) {
                    self.enter(Act::Steps);
                }
            }
            Act::Steps => {
                self.carry(MARKS[self.leg], false);
                self.turn_to(self.heading());
                self.chased = 0;
                self.struck = false;
                if self.age >= beats(2.) {
                    self.enter(Act::Fly);
                }
            }
            Act::Fly => self.fly(game, exposed, out),
            Act::Open => {
                let rest = MARKS[(self.leg + 1) % MARKS.len()];
                self.carry(rest, false);
                self.home();
                if self.age >= beats(OPEN) {
                    self.move_on();
                }
            }
            _ => {}
        }
    }

    /// The next line starts where this one ended.
    pub(super) fn move_on(&mut self) {
        self.leg = (self.leg + 1) % MARKS.len();
        self.bird = None;
        self.gate = None;
        self.enter(Act::Ready);
    }

    fn fly(&mut self, game: &Flight, exposed: bool, out: &mut Feedback) {
        let beat = self.since();
        let was = phase(f32::from(self.age) - 1.);
        let at = |mark: f32| was < mark && beat >= mark;
        let t = beat / FLIGHT;
        self.carry(path(self.leg, pace(t)), (0.04..0.93).contains(&t));
        let gap = self.pose.feet - game.pose.feet;
        let on = self.pose.forward();
        let after = exposed
            && !game.grounded()
            && gap.length() < AFTER
            && gap.dot(on) > 0.
            && game.pose.velocity.dot(on) > 6.;
        self.chased += u16::from(after);
        if at(SEND) {
            let from = self.pose.center();
            out.sent = true;
            self.bird = Some(Bird {
                at: from,
                previous: from,
                from,
                along: pace(PASS / FLIGHT),
                homing: false,
                passed: false,
            });
        }
        let leg = self.leg;
        if let Some(bird) = &mut self.bird {
            bird.previous = bird.at;
            let hears = turns(game, 2) * DT / super::BEAT;
            bird.passed |= beat >= PASS;
            if at(CALL) {
                out.called = true;
            }
            if beat >= CALL + hears {
                bird.homing = true;
            } else {
                bird.at = bird
                    .from
                    .lerp(over(leg, bird.along), ease((beat - SEND) / 0.8));
            }
        }
        self.home();
        if t >= 1. {
            out.landed = true;
            self.pose.landing = 0.8;
            // It rests only for a Saint who flew after it and was off the
            // line when its bird came home.
            if self.chased >= beats(KEPT) && !self.struck {
                self.enter(Act::Open);
            } else {
                out.left = true;
                self.move_on();
            }
        }
    }

    /// How much of its line the robe has flown.
    pub(super) fn flown(&self) -> f32 {
        match self.act {
            Act::Fly => pace(self.since() / FLIGHT),
            _ => 1.,
        }
    }

    // Back along the marked line, bends included, and then to the robe.
    fn home(&mut self) {
        let robe = self.pose.center();
        let (leg, flown) = (self.leg, self.flown());
        if let Some(bird) = &mut self.bird
            && bird.homing
        {
            bird.previous = bird.at;
            let slope = (over(leg, bird.along + 0.01) - over(leg, bird.along)).length() / 0.01;
            bird.along += BIRD * DT / slope.max(1.);
            if bird.along < flown {
                bird.at = over(leg, bird.along);
                return;
            }
            let gap = robe - bird.at;
            bird.at += gap.clamp_length_max(BIRD * DT);
            if gap.length() < TOUCH * 0.4 {
                self.bird = None;
            }
        }
    }

    // Move the whole robe to an authored point and pose it from the motion.
    fn carry(&mut self, next: Vec3, open: bool) {
        let p = &mut self.pose;
        let step = body::inside(next) - p.feet;
        p.feet += step;
        let v = step / DT;
        p.velocity = v;
        let speed = v.with_y(0.).length();
        let mut turn = 0.;
        if speed > 0.8 {
            turn = wrap((-v.x).atan2(-v.z) - p.yaw);
            p.yaw = wrap(p.yaw + turn * damp(15.));
        }
        let up = f32::from(u8::from(open));
        p.gait_speed = approach(p.gait_speed, speed, 14.);
        p.scatter = approach(p.scatter, up, if open { 13. } else { 18. });
        p.airborne = approach(p.airborne, up, 20.);
        p.pitch = approach(p.pitch, (v.y / speed.max(8.)).clamp(-0.6, 0.6) * up, 12.);
        p.bank = approach(p.bank, (turn * 0.8).clamp(-0.8, 0.8) * up, 12.);
        p.landing = approach(p.landing, 0., 7.);
        *p = p.gathered();
    }
}

//! An input-only player for the recording, the viewer and the rule tests.
//! It reads the exercise and answers with a stick, a grip and two buttons.
use super::{Act, Gate, Rival, beats};
use crate::flight::{Flight, Input, ease};
use glam::{Vec2, Vec3, vec2, vec3};

/// Close enough for a scout to fly well past the landed robe.
const REACH: f32 = 7.6;
/// The lanes run along the south of the court, clear of the bridge. The
/// second leaves more room to turn.
const LANES: [f32; 2] = [24., 27.];
const END: f32 = 22.;
/// Walk this far in from an end before looking round.
const ROOM: f32 = 15.;
/// How far to turn across the robe in the second exchange, in radians.
const ACROSS: f32 = 1.15;

#[derive(Clone, Debug, Default)]
pub struct Pilot {
    /// Steps to stand still before each takeoff.
    rest: u16,
    /// Steps between seeing the light change and calling.
    pub(super) react: u16,
    /// Call the first time while the light is still gold, and miss. Stop to
    /// wait for the robe the second time, and take a crack.
    early: bool,
    /// Fly the second exchange straight once, and watch the call miss.
    straight: bool,
    /// Stay on the robe's own line once, and take the crack.
    stay: bool,
    /// The flight step of the last answer. Every count below is in steps, so
    /// a slow frame rate does not slow the player down.
    tick: u64,
    still: u16,
    air: u16,
    seen: u16,
    look: f32,
    lane: Vec3,
    /// Takeoffs so far. The next lane starts from the end of the last.
    tries: u8,
    flew: bool,
}

fn bearing(way: Vec3) -> f32 {
    (-way.x).atan2(-way.z)
}

impl Pilot {
    /// Answers every opening, resting this many steps before a takeoff.
    pub fn new(rest: u16) -> Self {
        Self {
            rest,
            react: 10,
            ..Self::default()
        }
    }

    /// The recorded take gets each exchange wrong before it gets it right. It
    /// calls on gold and stops in the air, then flies straight, then stays on
    /// the robe's own line. A green light shines a while before it calls.
    pub fn film() -> Self {
        Self {
            react: beats(1.25),
            early: true,
            straight: true,
            stay: true,
            ..Self::new(beats(2.4))
        }
    }

    /// Yaw is where the player looks. Movement is a stick beneath that look.
    pub fn input(&mut self, r: &Rival, g: &Flight) -> Input {
        let p = g.pose;
        let flying = g.slipping();
        let steps = g.ticks.saturating_sub(self.tick).min(60) as u16;
        self.tick = g.ticks;
        let count = |on: bool, was: u16| if on { was.saturating_add(steps) } else { 0 };
        self.air = count(flying, self.air);
        self.seen = count(r.gate.is_some_and(|gate| gate.ready), self.seen);
        let resting = g.grounded() && p.home == [true; 3] && p.horizontal_speed() < 0.5;
        // Let the robe walk up first, so both are in view at the takeoff.
        let near = r.pose.feet.distance(p.feet) < 9.4;
        self.still = count(resting && near && r.act == Act::Wait, self.still);
        // It would rather have the other side after a miss.
        self.straight &= r.wish > 0.;
        let mut i = match r.act {
            Act::Wait | Act::Follow | Act::Caught | Act::Recoil if r.lights < 2 => {
                self.lane(r, g, flying)
            }
            _ => self.chase(r, g, flying),
        };
        i.yaw = self.look;
        // A real thumb answers the light a little after it changes.
        if self.seen > self.react {
            i.held = false;
        }
        i
    }

    // One run along the lane toward its far end.
    fn lane(&mut self, r: &Rival, g: &Flight, flying: bool) -> Input {
        let p = g.pose;
        if g.grounded() && p.home == [true; 3] {
            let z = LANES[usize::from(r.lights.min(1))];
            // A lane starts near one end. Run on to it from the middle, or
            // walk in from the wall and look round over the open court.
            let way = if p.feet.x.abs() < 6. {
                self.lane.x
            } else {
                p.feet.x
            };
            let start = ROOM.copysign(way);
            let into = (vec3(start, 0., z) - p.feet).with_y(0.);
            self.early &= self.tries < 2;
            // The second try stops short, so it needs no run-up.
            let short = self.early && self.tries == 1;
            if self.tries > 0 && !short && into.x.abs() > 0.6 {
                self.still = 0;
                let west = std::f32::consts::FRAC_PI_2.copysign(start);
                let left = (p.feet.x - start) * start.signum();
                self.look = if left > 0. {
                    west * (1. - 2. * ease(left / 7.))
                } else {
                    -west
                };
                let ahead = glam::Quat::from_rotation_y(self.look) * Vec3::NEG_Z;
                let way = into.normalize_or_zero();
                return Input {
                    movement: vec2(way.dot(ahead.cross(Vec3::Y)), way.dot(ahead)),
                    ..Input::default()
                };
            }
            if self.still <= 4 && !short {
                let end = vec3(END.copysign(-p.feet.x), 0., z);
                self.lane = (end - p.feet).with_y(0.).normalize_or(Vec3::X);
            }
            self.look = bearing(self.lane);
        }
        self.tries += u8::from(flying && !self.flew);
        self.flew = flying;
        let run = Input {
            movement: Vec2::Y,
            ..Input::default()
        };
        if flying {
            let mut held = r.act == Act::Follow || r.act == Act::Wait;
            let past = r.gate.and_then(|gate| gate.passed);
            if self.early && self.tries == 1 {
                held &= past.is_none_or(|t| t < 14);
            }
            if self.early && self.tries == 2 && past.is_some_and(|t| t > 20) {
                return Input {
                    held,
                    hover: true,
                    ..Input::default()
                };
            }
            if let (Some(side), Some(gate)) = (r.side(), r.gate) {
                if self.straight {
                    // The answer that won the first exchange.
                    held &= gate.passed.is_none_or(|t| t < beats(1.6));
                } else {
                    self.look = bearing(self.lane) - side * self.turn(gate);
                }
            }
            return Input {
                held,
                feint: self.air >= 17 && r.gate.is_none(),
                ..run
            };
        }
        if p.home != [true; 3] && r.act == Act::Follow {
            // Land running until the last bird is home.
            return run;
        }
        if r.act == Act::Wait && self.still > self.rest {
            return Input {
                launch: true,
                held: true,
                ..run
            };
        }
        Input::default()
    }

    /// Past the light, curve across the front of the robe and hold it.
    fn turn(&self, gate: Gate) -> f32 {
        let since = f32::from(gate.passed.unwrap_or(0).saturating_sub(10));
        ACROSS * ease(since / 40.)
    }

    // Follow the robe, step off its line when it calls, then answer.
    fn chase(&mut self, r: &Rival, g: &Flight, flying: bool) -> Input {
        let p = g.pose;
        let gap = (r.pose.feet - p.feet).with_y(0.);
        let far = gap.length();
        let way = gap.normalize_or(p.forward());
        if r.act == Act::Caught && r.lights == 2 {
            // Back into the open court before looking round for it.
            let to = (vec3(0., 0., 15.) - p.feet).with_y(0.);
            let ahead = glam::Quat::from_rotation_y(self.look) * Vec3::NEG_Z;
            let to = if to.length() > 1. && p.home == [true; 3] {
                to.normalize()
            } else {
                Vec3::ZERO
            };
            return Input {
                movement: vec2(to.dot(ahead.cross(Vec3::Y)), to.dot(ahead)),
                ..Input::default()
            };
        }
        self.look = bearing(way);
        // Walk round the terraces, not over them.
        let round = p.feet.x.abs() > 10. && p.feet.z < 18.;
        let round = round.then(|| vec3(8_f32.copysign(p.feet.x), 0., p.feet.z + 3.));
        let toward = |goal: Vec3| {
            let d = (goal - p.feet).with_y(0.);
            let side = way.cross(Vec3::Y);
            vec2(d.dot(side), d.dot(way))
        };
        let hold = Input {
            held: flying,
            hover: true,
            ..Input::default()
        };
        match r.act {
            Act::Cross => Input {
                movement: if far > 7. || round.is_some() {
                    (toward(round.unwrap_or(r.pose.feet)) * 0.3).clamp_length_max(1.)
                } else {
                    Vec2::ZERO
                },
                ..Input::default()
            },
            // Wait behind it, where the whole marked line is ahead.
            Act::Ready | Act::Steps => {
                let ahead = r.line(0.5).unwrap_or(r.pose.feet) - r.pose.feet;
                let ahead = ahead.with_y(0.).normalize_or(way);
                // Toward the open south side, clear of the terrace steps.
                let side = ahead.cross(Vec3::Y);
                let south = side * 1_f32.copysign(side.z);
                let back = r.pose.feet - ahead * 3.8 + south * 3.2;
                let d = toward(round.unwrap_or(back));
                Input {
                    movement: if d.length() > 1.5 {
                        (d * 0.4).clamp_length_max(1.)
                    } else {
                        Vec2::ZERO
                    },
                    ..Input::default()
                }
            }
            Act::Fly => {
                if !flying {
                    return Input {
                        movement: Vec2::Y,
                        launch: r.age > beats(0.5) && p.home == [true; 3],
                        held: true,
                        ..Input::default()
                    };
                }
                self.stay &= !r.struck;
                // Trail it, then swing wide once its bird is behind it, to
                // the side with more room.
                let on = r.pose.forward();
                let side = on.cross(Vec3::Y);
                let room = (vec3(0., 0., 16.) - r.pose.feet).dot(side);
                let leave = r.danger().is_some() && !self.stay && !r.struck;
                let wide: f32 = if leave { 5.5 } else { 0. };
                let trail = if self.stay { 4. } else { 6. };
                let goal = r.pose.feet + side * wide.copysign(room) - on * trail;
                let d = toward(goal);
                if d.length() < 1.2 {
                    return hold;
                }
                Input {
                    movement: d.normalize_or_zero(),
                    held: true,
                    ..Input::default()
                }
            }
            Act::Open => {
                if g.feint_group().is_some() {
                    return hold;
                }
                if !flying {
                    return Input {
                        movement: Vec2::Y,
                        launch: p.home == [true; 3] && r.since() < 2.,
                        held: true,
                        ..Input::default()
                    };
                }
                if far > REACH {
                    return Input {
                        movement: Vec2::Y,
                        held: true,
                        ..Input::default()
                    };
                }
                Input {
                    feint: !g.opening(),
                    ..hold
                }
            }
            _ => Input::default(),
        }
    }
}

//! A press sends the real third group along its usual bearing immediately.
//! Only a held press can pause at the turn. Once released, the route belongs
//! to that departure, independent of all subsequent camera and steering input.
use super::{CLEARANCE, Court, Flight, Input, MARGIN, Obstacle, SCOUT, Vec3, seconds};

const TURN: f32 = 0.45;
const ARC_TICKS: u16 = 28;

#[derive(Clone, Default, Debug)]
pub(super) struct Guide {
    enabled: bool,
    tight: bool,
    shot: Option<Shot>,
}

#[derive(Clone, Debug)]
struct Shot {
    origin: Vec3,
    aim: Vec3,
    hinge: Vec3,
    stage: Stage,
    unpin: bool,
    blocked: bool,
}

#[derive(Clone, Debug)]
enum Stage {
    Hold {
        age: u16,
        latched: f32,
        side: f32,
        tight: bool,
    },
    Arc {
        control: Vec3,
        end: Vec3,
        tick: u16,
    },
}

// Hover scales the movement vector down for fine positioning. A full
// sideways stick must still be able to choose a wing while hovering.
fn steer(input: Input) -> f32 {
    input.movement.x * if input.hover { 1. / 0.22 } else { 1. }
}

impl Guide {
    pub(super) fn start(
        &mut self,
        input: Input,
        here: Vec3,
        origin: Vec3,
        aim: Vec3,
        reach: f32,
        unpin: bool,
    ) {
        self.shot = None;
        if !self.enabled || !input.feint_held || reach < TURN {
            return;
        }
        // Meet the turn plane along the scout's own line, including an
        // outside beetle. A quick release keeps the original straight path.
        let forward = (aim - origin).with_y(0.).normalize_or_zero();
        let behind = (origin - here).dot(forward);
        // An anchored spider can already be beyond the bend after a U-turn.
        // It rejoins the new line at the turn, always from its real position.
        let hinge = if unpin {
            origin.lerp(aim, TURN)
        } else if behind < -10. * TURN {
            return;
        } else {
            here.lerp(aim, (10. * TURN + behind) / (10. + behind))
        };
        let x = steer(input);
        self.shot = Some(Shot {
            origin,
            aim,
            hinge,
            unpin,
            stage: Stage::Hold {
                age: 0,
                latched: if x.abs() > 0.18 { x.signum() } else { 0. },
                side: 0.,
                tight: self.tight,
            },
            blocked: false,
        });
    }

    pub(super) fn guide(&mut self, input: Input, target: &mut Vec3) {
        let Some(shot) = &mut self.shot else { return };
        let Stage::Hold {
            age,
            latched,
            side,
            tight,
        } = &mut shot.stage
        else {
            return;
        };
        *age = age.saturating_add(1);
        if input.feint_held {
            // A direction already held at dispatch must cross neutral
            // or change sides. Use hysteresis against analog stick noise.
            let x = steer(input);
            if x.abs() < 0.18 {
                *latched = 0.;
            } else if x.abs() >= 0.48 && x.signum() != *latched {
                *latched = x.signum();
                *side = *latched;
            }
        } else if *side == 0. {
            self.shot = None;
        } else {
            let (reach, across) = if *tight && *age >= seconds(0.4) {
                (0.66, 3.1)
            } else {
                (0.8, 2.)
            };
            let right = (shot.aim - shot.origin).cross(Vec3::Y).normalize_or_zero();
            // Shorten the pitch distance along with the horizontal
            // reach. A level send still clears the two-metre sight line.
            let line = shot.origin.with_y(shot.origin.y.max(2.));
            *target = line.lerp(shot.aim, reach) + right * *side * across;
            shot.stage = Stage::Arc {
                control: shot.origin.lerp(shot.aim, reach - 0.06),
                end: *target,
                tick: 0,
            };
        }
    }

    pub(super) fn travel(
        &mut self,
        here: Vec3,
        step: f32,
        court: &Court,
        obstacle: Option<&Obstacle>,
    ) -> Option<Vec3> {
        let shot = self.shot.as_mut()?;
        if shot.blocked {
            return Some(here);
        }
        let via = match &mut shot.stage {
            Stage::Arc { control, end, tick } if *tick != 0 || here == shot.hinge => {
                *tick = (*tick + 1).min(ARC_TICKS);
                let t = f32::from(*tick) / f32::from(ARC_TICKS);
                shot.hinge.lerp(*control, t).lerp(control.lerp(*end, t), t)
            }
            _ => shot.hinge,
        };
        // Only the leg from the anchor can detour around a post. Do not
        // bend the authored arc around an obstruction or skip a corner
        // within one tick, even when the scout is very close to that corner.
        let unpin = shot.unpin && via == shot.hinge;
        let via = if !unpin {
            via
        } else if let Some(wall) = obstacle.filter(|s| !s.clear(here, via)) {
            // Route around the float as a whole. Going over a single
            // upright would place the next leg inside its lintel.
            wall.waypoint(here, via)
        } else {
            court
                .solids
                .iter()
                .map(|s| (s, s.clearance(here, via, CLEARANCE)))
                .filter(|(_, distance)| *distance < 1.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map_or(via, |(s, _)| Obstacle::Post(*s).waypoint(here, via))
        };
        let next = if here.distance_squared(via) <= step * step {
            via
        } else {
            here + (via - here).clamp_length_max(step)
        };
        // Sweep each chord. The curve may clear a post that blocks the
        // straight extension, but it never routes itself around a new wall.
        let margin = if unpin { CLEARANCE } else { MARGIN };
        let available = court.camera_limit(here, next, margin);
        shot.blocked = available < 1.;
        Some(if shot.blocked { here } else { next })
    }

    pub(super) fn close(&mut self, recall: bool) {
        // Keep the departing route for the lesson on this recall tick only.
        if !recall {
            self.shot = None;
        }
    }
}

impl Flight {
    pub(in crate::flight) fn allow_bend(&mut self, enabled: bool, tight: bool) {
        self.routes.bend.enabled = enabled;
        self.routes.bend.tight = tight;
    }

    /// Only a released turn counts. Swept contact still uses the actual group.
    pub fn feint_bent(&self) -> bool {
        self.feint_group().is_some()
            && self
                .routes
                .bend
                .shot
                .as_ref()
                .is_some_and(|shot| !shot.blocked && matches!(shot.stage, Stage::Arc { .. }))
    }

    /// Only paint the preview wing once the pilot has chosen a side.
    pub fn feint_wing(&self) -> Option<(f32, bool)> {
        self.feint_choice().filter(|(side, _)| *side != 0.)
    }
    /// A zero side is the live interval between pressing and steering.
    pub fn feint_choice(&self) -> Option<(f32, bool)> {
        self.feint_group()?;
        let shot = self.routes.bend.shot.as_ref()?;
        if let Stage::Hold {
            age, side, tight, ..
        } = shot.stage
            && !shot.blocked
        {
            Some((side, tight && age >= seconds(0.4)))
        } else {
            None
        }
    }

    /// A long hold can show the Ox a real scout before a late turn.
    pub(in crate::flight) fn feint_visible(&self) -> bool {
        let Some(goal) = self.feint_target() else {
            return false;
        };
        let scout = self.pose.flock[SCOUT];
        if let Some(shot) = &self.routes.bend.shot {
            if shot.blocked {
                return false;
            }
            if let Stage::Hold { age, .. } = shot.stage {
                return age >= seconds(0.3) && scout == shot.hinge;
            }
        }
        scout.distance(goal) <= 2.35
    }

    /// The scout is far enough around the reed for a recall to count.
    pub fn feint_arrived(&self) -> bool {
        self.feint_group().is_some() && self.recalled_bend(self.pose).is_some()
    }

    pub(in crate::flight) fn recalled_bend(&self, before: super::Pose) -> Option<(Vec3, Vec3)> {
        let shot = self.routes.bend.shot.as_ref()?;
        let Stage::Arc { end, .. } = shot.stage else {
            return None;
        };
        let scout = before.flock[SCOUT];
        (!shot.blocked && scout.distance(end) < 0.35).then_some((shot.origin, scout))
    }
}

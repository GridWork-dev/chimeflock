//! The upper crossing uses the actual deck, overhang and tiled roofs. Only
//! the silk hanging from them is soft. Missing never closes the street below.
use super::{FERRY, Flight, Goal, Objective, OutingCue, Pose, Tick};
use crate::flight::{DT, ceremony::Shoulder, journey::QUAY_SPAN};
use glam::{Vec3, vec3};

use crate::flight::layout::{CANAL, v};
pub const CROWN: Vec3 = v(CANAL.place.crown);
pub const EDGE: Vec3 = v(CANAL.place.edge);
pub const SIGN: Vec3 = v(CANAL.place.sign);
pub const BALCONY: Vec3 = {
    let [x, y] = CANAL.place.balcony;
    vec3(x, y, CANAL.place.balcony_bay * QUAY_SPAN)
};
pub const LOWER: Vec3 = {
    let [x, y] = CANAL.place.lower;
    vec3(x, y, CANAL.place.lower_bay * QUAY_SPAN)
};

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub enum Roof {
    #[default]
    Idle,
    Edge(u16),
    Sign(u16),
    Tiles(u16),
    Missed(u16),
    Return(u16),
}

impl Roof {
    pub fn age(self) -> f32 {
        f32::from(match self {
            Self::Idle => 0,
            Self::Edge(t) | Self::Sign(t) | Self::Tiles(t) | Self::Missed(t) | Self::Return(t) => t,
        }) * DT
    }

    pub(super) fn goal(self, earned: bool) -> Goal {
        match self {
            Self::Edge(_) => (EDGE, Objective::FlyUnderEave),
            Self::Sign(_) => (SIGN, Objective::BankAtSign),
            Self::Tiles(_) => (BALCONY, Objective::LandRunning),
            Self::Return(_) => (FERRY, Objective::RideCrossing),
            Self::Missed(_) => (CROWN + Vec3::Y, Objective::RetryFromCrown),
            Self::Idle if earned => (BALCONY, Objective::TakeCrossing),
            Self::Idle => (CROWN + Vec3::Y, Objective::LandOnBridge),
        }
    }

    fn miss(&mut self, tick: &mut Tick) {
        *self = Self::Missed(0);
        tick.hint(OutingCue::Miss);
    }

    pub(super) fn step(
        &mut self,
        game: &mut Flight,
        before: Pose,
        earned: bool,
        tick: &mut Tick,
    ) -> bool {
        let p = game.pose;
        let tiles =
            |at: Vec3| at.x > 19.37 && at.y > 5. && (at.z - BALCONY.z).abs() < QUAY_SPAN * 0.5;
        if tick.flight.split {
            if !earned
                && (before.feet.y - CROWN.y).abs() < 0.005
                && before.airborne == 0.
                && before.feet.x.abs() < 7.78
                && before.feet.z.abs() < 1.8
            {
                *self = Self::Edge(0);
            } else if earned && tiles(before.feet) && before.airborne == 0. {
                *self = Self::Return(0);
            } else {
                *self = Self::Idle;
            }
        }
        let at = p.center();
        match *self {
            Self::Idle => {}
            Self::Edge(t) => {
                if before.feet.x < EDGE.x && p.feet.x >= EDGE.x {
                    let d = at - EDGE;
                    if game.slipping() && p.velocity.x > 4. && d.z.abs() < 1.86 && d.y.abs() < 1.05
                    {
                        *self = Self::Sign(0);
                    } else {
                        self.miss(tick);
                    }
                } else if !game.slipping() || t > 215 || p.feet.z.abs() > 3.4 {
                    // An ordinary launch off the bridge is not a failed run.
                    *self = Self::Idle;
                } else {
                    *self = Self::Edge(t + 1);
                }
            }
            Self::Sign(t) => {
                if before.feet.z > SIGN.z && p.feet.z <= SIGN.z {
                    let d = at - SIGN;
                    if game.slipping() && p.velocity.z < -3. && d.x.abs() < 2.6 && d.y.abs() < 1.65
                    {
                        *self = Self::Tiles(0);
                    } else {
                        self.miss(tick);
                    }
                } else if t > 204 || !game.slipping() || p.feet.x > 19.5 {
                    self.miss(tick);
                } else {
                    *self = Self::Sign(t + 1);
                }
            }
            Self::Tiles(t) => {
                if tick.flight.impact > 0. && tiles(p.feet) && p.horizontal_speed() >= 3.8 {
                    *self = Self::Idle;
                    return true;
                }
                if game.grounded() || t > 240 || p.feet.z < LOWER.z {
                    self.miss(tick);
                } else {
                    *self = Self::Tiles(t + 1);
                }
            }
            Self::Missed(t) => {
                if t >= 240 {
                    *self = Self::Idle;
                } else {
                    *self = Self::Missed(t + 1);
                }
            }
            Self::Return(t) => {
                // Only an east-to-west departure catches the high wind.
                // Keep the pilot's heading and let a recall cancel the push.
                let wind = (FERRY - BALCONY).with_y(0.).normalize_or_zero();
                if !game.slipping() || t > 120 || p.feet.y < 4. {
                    *self = Self::Idle;
                } else {
                    if p.velocity.dot(wind) > 5. && p.horizontal_speed() < 26. {
                        game.pose.velocity +=
                            p.velocity.with_y(0.).normalize_or_zero() * (72. * DT);
                    }
                    *self = Self::Return(t + 1);
                }
            }
        }
        // An overshoot can first register on the same tick as the
        // landing. Round the awning lip and carry a launch to the crown.
        if matches!(self, Self::Missed(_))
            && tick.flight.impact > 0.
            && p.feet.distance(LOWER) < 3.35
        {
            let aim = (CROWN - p.feet).with_y(0.).normalize_or_zero();
            game.shoulder = Shoulder::around(p.feet + Vec3::Y.cross(aim) * 9., 1.);
            game.pose.velocity = aim * 9.;
            *self = Self::Idle;
        }
        false
    }
}

//! Input source for offscreen recordings and tests, never called by a live
//! controller. It steers through the same world as the player. It cannot set
//! a pose, choose an outcome or advance the encounter.
use super::{Ceremony, Phase};
use crate::flight::Species;
use crate::flight::{
    Flight, Input,
    journey::{Journey, Place, Progress},
};
use glam::{Vec2, Vec3, vec3};

fn steer(toward: Vec3) -> Input {
    Input {
        movement: Vec2::new(toward.x, -toward.z).clamp_length_max(1.),
        ..Input::default()
    }
}

/// A camera-independent demonstration. Rotate the world stick by the inverse
/// camera yaw when driving a camera-relative input path.
pub fn pilot(ox: &Ceremony, game: &Flight) -> (Input, bool) {
    let p = game.pose;
    let velocity = p.velocity.with_y(0.);
    let foot = p.feet.with_y(0.);
    let bell = ox.target().with_y(0.);
    let delta = bell - foot;
    if matches!(ox.phase, Phase::Bow | Phase::Complete) {
        return (Input::default(), false);
    }
    if ox.loose > 0. {
        return (steer(delta), true);
    }
    if game.home() < 3 && !game.slipping() {
        return (steer(velocity), false);
    }
    let next = match ox.phase {
        Phase::Recover => {
            let x = if ox.lesson == super::Lesson::Charge {
                ox.lead
            } else {
                -ox.lead
            };
            vec3(3.55 * x, 0., 2.)
        }
        Phase::Pivot => ox.sweep_point(0.).with_y(0.) - Vec3::Z * 8.,
        _ if ox.answered => vec3(-2.7 * ox.lead, 0., -14.),
        _ => {
            let dir = velocity.normalize_or_zero();
            let near = delta.length() < 3.7;
            let pass = if near && velocity.length() > 5. {
                dir
            } else {
                delta.normalize_or_zero()
            };
            // A plate takes the wider line. Call it in before passing the
            // waist so the far edge can close as the mask crosses.
            let lead = if game.groups[0] == Species::Beetle {
                2.78
            } else {
                -0.03
            };
            let release = game.slipping() && near && delta.dot(dir) <= lead;
            let input = Input {
                launch: !game.slipping(),
                held: !release,
                lift: if ox.high_sweep() {
                    // Level off at the raised waist before releasing.
                    (1.5 * (ox.target().y - p.center().y) - p.velocity.y * 0.075).clamp(-1., 1.)
                } else if p.feet.y > 1. {
                    -1.
                } else {
                    0.
                },
                ..steer(pass)
            };
            return (input, false);
        }
    };
    (steer((next - foot) * 1.8), false)
}

/// Short live studies, beginning at ordinary campaign checkpoints. Recorded
/// controls may be replayed at any speed or angle without touching a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuelReel {
    Check,
    Feint,
}

impl DuelReel {
    pub fn start(self) -> (Progress, u16) {
        let (lesson, ticks) = match self {
            Self::Check => (super::Lesson::Sweep, 340),
            Self::Feint => (super::Lesson::Final, 470),
        };
        (
            Progress {
                place: Place::Square,
                fitted: true,
                through: true,
                lesson,
                ..Progress::default()
            },
            ticks,
        )
    }

    pub fn input(self, tick: u16, night: &Journey, game: &Flight) -> (Input, bool) {
        let Some(ox) = &night.ox else {
            return (Input::default(), false);
        };
        match self {
            Self::Check => {
                // Run down the near flank, wait for the middle hoof, then
                // release a neutral grip to follow the earned momentum.
                if !ox.check_age().is_finite() {
                    let to = vec3(2.55, 0., -3.05) - game.pose.feet;
                    (steer(to * 4.), ox.check_open(game))
                } else {
                    (
                        Input {
                            launch: tick == 199,
                            held: (199..235).contains(&tick),
                            ..Input::default()
                        },
                        false,
                    )
                }
            }
            Self::Feint => {
                // Slip through the float. Send the last group up the east
                // lane, then bank west while the guardian takes the bait.
                let movement = match tick {
                    0..116 => Vec2::Y,
                    160..216 => Vec2::new(-0.87, 0.74),
                    _ => Vec2::ZERO,
                };
                (
                    Input {
                        movement,
                        held: tick < 211,
                        feint: tick == 116,
                        launch: tick == 0,
                        ..Input::default()
                    },
                    false,
                )
            }
        }
    }
}

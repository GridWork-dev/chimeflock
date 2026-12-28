//! Short upper-body accents sampled from the journey's fixed-step events.
use super::smoothstep;
use cf_gameplay::flight::journey::Journey;
use glam::{Vec3, vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::flight) struct Response {
    hand: f32,
    reach: f32,
    height: f32,
    pub(super) turn: f32,
    pub(super) recoil: f32,
    // A low forehand describes the planted step. The open palm goes up
    // to a loose bell instead, even if that bell is rescued straight away.
    pub(super) check: f32,
    follow: Option<f32>,
}

impl Response {
    pub(in crate::flight) fn from_journey(night: Option<&Journey>) -> Self {
        let Some(night) = night.filter(|n| !n.broken()) else {
            return Self::default();
        };
        // The mask chip leaves 1.7 seconds of grace. Only its first quarter
        // second gets a physical response, including hits in the garden.
        let age = 1.7 - night.hurt;
        let recoil = smoothstep(0., 0.055, age) * (1. - smoothstep(0.06, 0.23, age));
        let mut response = Self {
            recoil,
            ..Self::default()
        };
        if let Some(ox) = &night.ox
            && let Some(hit) = ox.last
            && hit.group.is_none()
            && ox.ring_age() < 0.31
        {
            // Keep the same hand through a turn. The hip leads, the cuff
            // follows the recorded bell height, then the stride takes over.
            let t = ox.ring_age();
            response.hand = hit.side;
            response.height = (hit.target - hit.at).normalize_or_zero().y;
            response.turn = hit.side * smoothstep(0., 0.064, t) * (1. - smoothstep(0.087, 0.25, t));
            response.reach = smoothstep(0., 0.09, t) * (1. - smoothstep(0.115, 0.31, t));
        } else if let Some(ox) = &night.ox
            && ox.check_age() < 0.32
        {
            let t = ox.check_age();
            // The near hip catches the step before the cuff meets it.
            // Turn back out of the planted foot to lead the new arc.
            response.hand = ox.check_hand();
            let follow = smoothstep(0.048, 0.198, t);
            response.follow = Some(follow);
            response.turn = response.hand
                * (0.92 * smoothstep(0., 0.055, t) - 1.44 * follow)
                * (1. - smoothstep(0.2, 0.32, t));
            response.check = smoothstep(0., 0.056, t) * (1. - smoothstep(0.078, 0.202, t));
            response.reach = smoothstep(0., 0.076, t) * (1. - smoothstep(0.105, 0.305, t));
        }
        response
    }

    pub(super) fn cast(self, side: f32) -> f32 {
        if side == self.hand { self.reach } else { 0. }
    }

    // Aim in chest space before the normal arm solve so the sleeve stays on
    // the wrist and both bones keep their lengths throughout the gesture.
    pub(super) fn arm(self, side: f32, elbow: &mut Vec3, wrist: &mut Vec3) {
        if self.reach > 0. {
            let (bend, cuff) = if let Some(arc) = self.follow {
                // Anchor the action to the recorded inward hand even when
                // the player reverses direction or takes off mid-sweep.
                if side == self.hand {
                    (
                        vec3(side * 0.224, -0.136 + 0.11 * arc, -0.12 + 0.24 * arc),
                        vec3(
                            side * (0.419 + 0.07 * arc),
                            -0.236 + 0.35 * arc,
                            -0.29 + 0.56 * arc,
                        ),
                    )
                } else {
                    (
                        vec3(side * 0.16, -0.11, 0.20),
                        vec3(side * 0.36, 0.025, 0.14 - 0.32 * arc),
                    )
                }
            } else if side == self.hand {
                let lift = self.height;
                (
                    vec3(side * 0.27, 0.065 * lift, -0.055),
                    vec3(side * 0.51, 0.095 + 0.20 * lift, -0.205),
                )
            } else {
                // The opposite elbow drives back as the open sleeve fans out.
                (
                    vec3(side * 0.17, -0.19, 0.17),
                    vec3(side * 0.24, -0.22, -0.065),
                )
            };
            *elbow = elbow.lerp(bend, self.reach);
            *wrist = wrist.lerp(cuff, self.reach);
        }
        if self.recoil > 0. {
            *elbow = elbow.lerp(vec3(side * 0.17, -0.19, 0.04), self.recoil);
            *wrist = wrist.lerp(vec3(side * 0.295, -0.055, -0.095), self.recoil);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Mesh, Motion, Pose, Rig, Wing, build_rig, draw_cloak, tests::sample};
    use super::{Journey, Response};
    use crate::flight::camera::Camera;
    use cf_gameplay::flight::{
        Court, DT, Pose as FlightPose,
        ceremony::Contact,
        journey::{Place, Progress},
    };
    use glam::{Vec3, vec3};

    fn ring(side: f32, tick: u64, group: Option<usize>) -> Journey {
        let (mut night, _) = Journey::resume(Progress {
            fitted: true,
            through: true,
            place: Place::Square,
            ..Progress::default()
        });
        if let Some(ox) = &mut night.ox {
            ox.ticks = 120 + tick;
            ox.last = Some(Contact {
                at: Vec3::Y * 1.16,
                target: vec3(side * 1.4, 2., -1.2),
                side,
                tick: 120,
                group,
                exposed: false,
            });
        }
        night
    }

    fn rig(p: &Pose) -> Rig {
        build_rig(p, &Motion::from_pose(p))
    }

    #[test]
    fn a_flock_ring_and_a_broken_mask_leave_the_stride_alone() {
        for group in 0..3 {
            let night = ring(1., 10, Some(group));
            assert_eq!(Response::from_journey(Some(&night)), Response::default());
        }
        let mut night = ring(-1., 12, None);
        night.mask = 0;
        night.hurt = 1.64;
        assert_eq!(Response::from_journey(Some(&night)), Response::default());
        assert_eq!(Response::from_journey(None), Response::default());
    }

    #[test]
    fn the_rescuing_hand_clears_the_mantle_and_returns_to_stride() -> Result<(), &'static str> {
        let runner = FlightPose {
            velocity: Vec3::NEG_Z * 8.9,
            ..FlightPose::default()
        };
        let view = Camera::default().update(runner, &Court::default(), 16. / 9., DT, false);
        for (index, side) in [-1., 1.].into_iter().enumerate() {
            let p = Pose {
                feet: runner.feet,
                stride: index as f32 * std::f32::consts::PI,
                ..sample()
            };
            let running = rig(&p);
            let mut last = running;
            for tick in 0..=45 {
                let night = ring(side, tick, None);
                let pose = Pose {
                    response: Response::from_journey(Some(&night)),
                    ..p
                };
                let m = Motion::from_pose(&pose);
                let r = build_rig(&pose, &m);
                let arm = r.arms[index];
                let step = arm.wrist.distance(last.arms[index].wrist);
                assert!(step < 0.155, "wrist moved {step} at {tick}");
                assert!((arm.shoulder.distance(arm.elbow) - 0.29).abs() < 0.001);
                assert!((arm.elbow.distance(arm.wrist) - 0.27).abs() < 0.001);
                for (a, b) in r.legs.into_iter().zip(running.legs) {
                    assert!(a.ankle.distance(b.ankle) < 0.001);
                }
                if tick == 11 {
                    // On the rear camera, measure the outermost cloak vertex
                    // near the hand, including the streamers and folded birds.
                    let wrist = view.project(arm.wrist).ok_or("hidden hand")?;
                    let mut cloak = Mesh::default();
                    let mut fitted = m;
                    for mantle in 0..=2 {
                        for sash in 0..=2 {
                            fitted.outfit.mantle = mantle;
                            fitted.outfit.sash = sash;
                            cloak.vertices.clear();
                            draw_cloak(&mut cloak, &r, &fitted);
                            let edge = cloak
                                .vertices
                                .iter()
                                .filter_map(|v| view.project(v.position.into()))
                                .filter(|v| (v.y - wrist.y).abs() < 0.025)
                                .map(|v| v.x * side)
                                .max_by(f32::total_cmp)
                                .ok_or("missing mantle")?;
                            let clearance = wrist.x * side - edge;
                            assert!(
                                clearance > 0.01,
                                "wrist clearance {clearance} on side {side}, mantle {mantle}, sash {sash}"
                            );
                        }
                    }
                    assert!(r.pelvis.rot.angle_between(running.pelvis.rot) > 0.08);
                }
                if tick == 0 || tick == 45 {
                    assert!(arm.wrist.distance(running.arms[index].wrist) < 0.001);
                }
                last = r;
            }
        }
        Ok(())
    }

    #[test]
    fn the_wing_finishes_a_rescue_if_the_body_is_still_fully_split() {
        let tip = |response, side| {
            let pose = Pose {
                scatter: 1.,
                airborne: 1.,
                response,
                ..sample()
            };
            let mot = Motion::from_pose(&pose);
            let frame = build_rig(&pose, &mot).mantle;
            Wing {
                frame,
                mot: &mot,
                side,
            }
            .point(1., 0., 0.)
        };
        for side in [-1., 1.] {
            let night = ring(side, 11, None);
            let cast = Response::from_journey(Some(&night));
            let delta = tip(cast, side) - tip(Response::default(), side);
            assert!(
                delta.x * side > 0.12 && delta.y > 0.1,
                "wing cast {delta:?}"
            );
        }
    }

    #[test]
    fn a_nick_pulls_the_mask_back_even_during_a_full_split() {
        let (mut night, _) = Journey::resume(Progress::default());
        night.mask = 2;
        for split in [0., 0.5, 1.] {
            let p = Pose {
                scatter: split,
                airborne: split,
                ..sample()
            };
            let baseline = rig(&p);
            let mut prior = baseline.mask.origin;
            for tick in 0..=36 {
                night.hurt = 1.7 - tick as f32 * DT;
                let r = rig(&Pose {
                    response: Response::from_journey(Some(&night)),
                    ..p
                });
                let delta = r.mask.origin - baseline.mask.origin;
                assert!(r.mask.origin.distance(prior) < 0.043);
                if tick == 7 {
                    assert!(delta.z > 0.065 && delta.length() < 0.23, "recoil {delta:?}");
                }
                if tick == 0 || tick == 36 {
                    assert!(delta.length() < 0.001);
                }
                prior = r.mask.origin;
            }
        }
    }
}

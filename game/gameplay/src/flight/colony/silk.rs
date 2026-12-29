//! Pin the group itself at the turn. Its ordinary delayed recall starts
//! there with zero drift, whether or not the mask keeps turning.
use super::{Events, Flight, SCOUT, Species, Vec3, seconds};

// The bank, sustain, commit and hold values live in content/tuning/flight.toml.
// A full keyboard turn settles at 0.157 radians, a right-stick turn
// at 0.176. The sustained bank must last a tenth of a second to distinguish
// a held bank from a small course correction. A sharp flick still catches
// immediately.
#[cfg(test)]
const HOLD: f32 = crate::flight::feel::EMBEDDED.colony.silk_hold;

impl Flight {
    /// The live end of the tether during a slip, after cart displacement.
    pub fn silk_anchor(&self, group: usize) -> Option<Vec3> {
        (*self.routes.silk.get(group)? > 0 && self.groups[group] == Species::Spider)
            .then_some(self.pose.flock[group])
    }

    pub(super) fn update_silk(&mut self, e: &mut Events) {
        if e.split || !self.slipping() {
            self.routes.silk = [0; 3];
            self.routes.bank_ticks = 0;
            return;
        }
        let tune = self.feel.colony;
        let (bank_at, sustain, commit) = (tune.silk_bank, tune.silk_sustain, tune.silk_commit);
        let active = !self.opening() && !self.recall_pending && self.pose.horizontal_speed() >= 6.;
        let bank = self.pose.bank;
        let side = if bank < 0. { -1 } else { 1 };
        let ticks = &mut self.routes.bank_ticks;
        if bank.abs() < 0.085 || ticks.signum() != side {
            *ticks = 0;
        }
        let corner = if ticks.abs() == commit {
            // A turn can last longer than the pin. Require the wings to
            // level or reverse before this same turn can lay more silk.
            false
        } else if active && bank.abs() >= sustain {
            *ticks += side;
            if bank.abs() >= bank_at && self.previous.bank.abs() < bank_at {
                *ticks = commit * side;
            }
            ticks.abs() == commit
        } else {
            *ticks = 0;
            false
        };
        for (i, ticks) in self.routes.silk.iter_mut().enumerate() {
            if self.groups[i] != Species::Spider || (i == SCOUT && self.routes.feint.is_some()) {
                *ticks = 0;
            } else if *ticks == 0 && corner {
                *ticks = seconds(tune.silk_hold);
                e.anchored = true;
            } else {
                *ticks = ticks.saturating_sub(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Court, DT, Form, Input, Kind, Pose, RETURN_DELAYS, Solid};
    use glam::{Vec2, vec3};

    fn launch() -> Flight {
        let mut g = Flight::at(vec3(0., 0., 10.), 0., Court { solids: vec![] });
        g.groups = [Species::Starling, Species::Beetle, Species::Spider];
        for t in 0..40 {
            g.step(Input {
                movement: Vec2::Y,
                launch: t == 0,
                held: true,
                ..Input::default()
            });
            assert_eq!(g.silk_anchor(SCOUT), None);
        }
        g
    }

    fn bank(side: f32) -> Input {
        Input {
            movement: Vec2::X * side,
            held: true,
            ..Input::default()
        }
    }

    #[test]
    fn either_bank_pins_the_real_group_then_releases_it_at_flight_speed() {
        for side in [-1., 1.] {
            let mut g = launch();
            let mut old = g.clone();
            old.groups[SCOUT] = Species::Starling;
            let mut held = 0;
            let mut anchor = None;
            for _ in 0..100 {
                let before = g.pose.flock[SCOUT];
                let cue = g.step(bank(side)).anchored;
                assert!(!old.step(bank(side)).anchored);
                assert_eq!(cue, anchor.is_none() && g.silk_anchor(SCOUT).is_some());
                assert_eq!(g.pose.feet, old.pose.feet);
                assert_eq!(g.pose.flock[..SCOUT], old.pose.flock[..SCOUT]);
                assert_eq!(g.silk_anchor(0), None);
                assert_eq!(g.silk_anchor(1), None);
                assert_eq!(g.silk_anchor(3), None);
                assert!(!g.homing(SCOUT));
                let here = g.pose.flock[SCOUT];
                assert!(here.distance(before) <= 29. * DT + 0.0001);
                if let Some(pin) = g.silk_anchor(SCOUT) {
                    assert_eq!(pin, before);
                    assert_eq!(here, *anchor.get_or_insert(pin));
                    held += 1;
                } else if anchor.is_some() {
                    assert_ne!(here, before);
                }
            }
            assert_eq!(held, seconds(HOLD));
            assert!(anchor.is_some_and(|pin| pin.distance(g.pose.flock[SCOUT]) > 5.));
        }
    }

    #[test]
    fn one_call_reels_from_the_corner_only_after_the_group_hears_it() {
        let mut g = launch();
        let mut old = g.clone();
        old.groups[SCOUT] = Species::Starling;
        for _ in 0..28 {
            g.step(bank(1.));
            old.step(bank(1.));
        }
        let pin = g.pose.flock[SCOUT];
        assert_eq!(g.silk_anchor(SCOUT), Some(pin));
        let mut arrivals = 0;
        for age in 0..150 {
            let before = g.pose;
            let e = g.step(Input::default());
            old.step(Input::default());
            assert_eq!(g.pose.feet, old.pose.feet);
            assert_eq!(g.pose.velocity, old.pose.velocity);
            assert_eq!(e.recall, age == 0);
            assert_eq!(g.silk_anchor(SCOUT), None);
            arrivals += e.wings;
            if age < RETURN_DELAYS[SCOUT] {
                assert!(!g.homing(SCOUT));
                assert_eq!(g.pose.flock[SCOUT], pin);
            } else if !before.home[SCOUT] {
                assert!(g.homing(SCOUT));
                let from = before.flock[SCOUT];
                let delta = g.pose.flock[SCOUT] - from;
                // The collar blends after the groups move.
                let aim = Pose {
                    scatter: before.scatter,
                    ..g.pose
                }
                .center();
                assert!(
                    delta
                        .normalize_or_zero()
                        .dot((aim - from).normalize_or_zero())
                        > 0.999
                );
                assert!(delta.length() <= DT * (23. + g.pose.velocity.length() * 0.6) + 0.0001);
            }
        }
        assert_eq!((arrivals, g.home()), (3, 3));
    }

    #[test]
    fn a_late_spider_still_has_to_travel_and_a_stationary_arrival_cannot_score() {
        for distance in [0., 8.] {
            let mut g = Flight::default();
            g.groups[SCOUT] = Species::Spider;
            g.form = Form::Returning(101);
            g.pose.home[SCOUT] = false;
            let from = g.pose.center() + Vec3::X * distance;
            g.pose.flock[SCOUT] = from;
            g.step(Input::default());
            assert_eq!(g.homing(SCOUT), distance > 0.);
            assert_eq!(g.pose.home[SCOUT], distance == 0.);
            assert!(from.distance(g.pose.flock[SCOUT]) <= 23. * DT + 0.0001);
        }
    }

    #[test]
    fn a_scout_can_leave_a_pin_on_the_far_side_of_a_post_or_a_u_turn() {
        use crate::flight::journey::Place;
        for pin in [vec3(-0.6, 2., 2.), vec3(1., 2., -7.)] {
            let mut g = Flight::at(vec3(1., 0.98, -1.), 0., Place::Aviary.court());
            let post = g.routes.post;
            g.groups[SCOUT] = Species::Spider;
            g.form = Form::Slip(80);
            g.pose.scatter = 1.;
            g.pose.home = [false; 3];
            g.pose.flock[SCOUT] = pin;
            g.routes.silk[SCOUT] = 15;
            g.allow_bend(true, false);
            for t in 0..126 {
                let before = g.pose.flock[SCOUT];
                let e = g.step(Input {
                    held: true,
                    hover: true,
                    feint: t == 0,
                    feint_held: t < 36,
                    movement: if t == 8 { Vec2::X * 0.22 } else { Vec2::ZERO },
                    ..Input::default()
                });
                assert_eq!(e.feint, t == 0);
                let to = g.pose.flock[SCOUT];
                assert!(post.is_some_and(|s| s.clearance(before, to, 0.1) == 1.));
                assert!(to.distance(before) <= 29. * DT + 0.0001);
                assert_eq!(g.silk_anchor(SCOUT), None);
                if t < 36 {
                    assert!(
                        g.feint_choice().is_some(),
                        "Unresponsive at {t} from {pin:?}"
                    );
                }
            }
            assert!(g.feint_arrived(), "No bend from {pin:?}");
            assert!(g.pose.flock[SCOUT].distance(vec3(3., 2., -9.)) < 0.1);
            for _ in 0..140 {
                g.step(Input::default());
            }
            assert_eq!(g.home(), 3);
        }
    }

    #[test]
    fn a_pinned_scout_clears_the_whole_float_before_bending() {
        // At the height of the lintel a short hop over one pier would
        // put the spider inside the deck. Test both sides of the opening.
        for side in [-1., 1.] {
            for (offset, height, anchor, depth) in [
                (1.65, 2.4, 3.73, 2.27),
                (3., 3.5, 3.5, 1.65),
                (2.3, 3.6, 3.9, 2.4),
            ] {
                let x = side * offset;
                let mut g = Flight::at(vec3(x, height - 1.02, -1.95), 0., Court { solids: vec![] });
                g.set_float(Some(Vec3::ZERO));
                g.groups[SCOUT] = Species::Spider;
                g.form = Form::Slip(80);
                g.pose.scatter = 1.;
                g.pose.home = [false; 3];
                g.pose.flock[SCOUT] = vec3(x, anchor, depth);
                g.routes.silk[SCOUT] = 15;
                g.allow_bend(true, false);
                for t in 0..126 {
                    let before = g.pose.flock[SCOUT];
                    g.step(Input {
                        held: true,
                        hover: true,
                        feint: t == 0,
                        feint_held: t < 36,
                        movement: if t == 8 {
                            Vec2::X * -side * 0.22
                        } else {
                            Vec2::ZERO
                        },
                        ..Input::default()
                    });
                    let next = g.pose.flock[SCOUT];
                    assert!(
                        g.court
                            .solids
                            .iter()
                            .all(|s| s.clearance(before, next, 0.1) == 1.)
                    );
                    assert!(next.distance(before) <= 29. * DT + 0.0001);
                    if t < 36 {
                        assert!(
                            g.feint_choice().is_some(),
                            "Blocked at tick {t} by the float at {before:?}"
                        );
                    }
                }
                assert!(g.feint_bent() && g.feint_arrived());
                for _ in 0..140 {
                    g.step(Input::default());
                }
                assert_eq!(g.home(), 3);
            }
        }
    }

    #[test]
    fn a_bent_feint_takes_the_scout_off_its_line_and_a_new_split_starts_clean() {
        let mut g = launch();
        g.allow_bend(true, false);
        g.groups = [Species::Spider; 3];
        for _ in 0..20 {
            g.step(bank(1.));
        }
        assert!(g.silk_anchor(SCOUT).is_some());
        for t in 0..90 {
            let e = g.step(Input {
                held: true,
                feint: t == 0,
                feint_held: t < 12,
                movement: if t == 5 { Vec2::X } else { Vec2::ZERO },
                ..Input::default()
            });
            assert_eq!(e.feint, t == 0);
            assert_eq!(g.silk_anchor(SCOUT), None);
            assert!(!g.homing(SCOUT));
            if t == 0 {
                assert!(g.silk_anchor(0).is_some() && g.silk_anchor(1).is_some());
            }
        }
        assert!(g.feint_bent() && g.feint_arrived());
        for _ in 0..11 {
            g.step(Input::default());
        }
        assert!(
            g.step(Input {
                launch: true,
                ..bank(1.)
            })
            .split
        );
        assert_eq!(g.feint_group(), None);
        assert!((0..3).all(|i| g.silk_anchor(i).is_none() && !g.homing(i)));
    }

    #[test]
    fn the_cart_can_displace_a_pin_and_both_obstacles_screen_the_return() {
        let post = Solid {
            kind: Kind::Pier,
            min: vec3(-0.6, 0., -0.6),
            max: vec3(0.6, 5., 0.6),
        };
        for cart in [false, true] {
            let x = if cart { 3. } else { 0. };
            let solids = if cart { vec![] } else { vec![post] };
            let mut g = Flight::at(vec3(x, 0., -4.), 0., Court { solids });
            g.groups[SCOUT] = Species::Spider;
            g.form = Form::Slip(60);
            g.pose.home = [false; 3];
            g.pose.bank = 0.5;
            g.pose.velocity.x = 10.;
            g.pose.flock[SCOUT] = if cart {
                vec3(1.46, 2., 0.7)
            } else {
                vec3(0., 2., 4.)
            };
            g.flock(&mut Events::default());
            g.pose.velocity = Vec3::ZERO;
            if cart {
                for t in 0..13 {
                    g.set_float(Some(Vec3::NEG_X * (t as f32 * 0.04)));
                    g.step(Input {
                        held: true,
                        ..Input::default()
                    });
                    let pin = g.pose.flock[SCOUT];
                    assert_eq!(g.silk_anchor(SCOUT), Some(pin));
                    assert!(
                        g.court
                            .solids
                            .iter()
                            .all(|s| s.clearance(pin, pin, 0.) == 1.)
                    );
                    assert!(!g.homing(SCOUT));
                }
                assert!(g.pose.flock[SCOUT].x < 1.1);
            }
            let pin = g.pose.flock[SCOUT];
            assert_eq!(g.silk_anchor(SCOUT), Some(pin));
            assert!(
                g.court
                    .solids
                    .iter()
                    .any(|s| s.clearance(pin, g.pose.center(), 0.) < 1.)
            );
            for _ in 0..150 {
                let from = g.pose.flock[SCOUT];
                g.step(Input::default());
                let to = g.pose.flock[SCOUT];
                assert!(
                    g.court
                        .solids
                        .iter()
                        .all(|s| s.clearance(from, to, 0.) == 1.)
                );
            }
            assert_eq!(g.home(), 3);
        }
    }

    #[test]
    fn reversing_a_bank_resets_the_commit_counter_for_the_other_side() {
        let mut g = launch();
        let bank = g.feel.colony.silk_bank.max(g.feel.colony.silk_sustain) + 0.1;
        g.pose.velocity = Vec3::NEG_Z * 10.;
        g.previous.bank = 0.;
        g.pose.bank = bank;
        let mut first = Events::default();
        g.flock(&mut first);
        assert!(first.anchored && g.silk_anchor(SCOUT).is_some());
        // Hold the same bank until the first pin expires.
        g.previous.bank = bank;
        let mut expired = false;
        for _ in 0..1200 {
            g.flock(&mut Events::default());
            if g.silk_anchor(SCOUT).is_none() {
                expired = true;
                break;
            }
        }
        assert!(expired);
        // Flip the bank sign directly; a hard bank on the other side must pin again.
        g.pose.bank = -bank;
        let mut reanchored = false;
        for _ in 0..240 {
            let mut e = Events::default();
            g.flock(&mut e);
            if e.anchored && g.silk_anchor(SCOUT).is_some() {
                reanchored = true;
                break;
            }
        }
        assert!(reanchored);
    }
}

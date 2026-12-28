//! A rehearsal cast lives only on a flight. Species, the colony stored in
//! Progress, has no fourth value. A fresh flight has no rehearsal cast.
use super::{Court, Flight, Form, Vec3, seconds};

impl Flight {
    pub fn rehearse_bats(&mut self, slots: [bool; 3]) {
        for (i, bat) in slots.into_iter().enumerate() {
            if bat {
                self.groups[i] = super::Species::Starling;
            }
        }
        self.routes.bats = slots;
    }

    pub fn bats(&self) -> [bool; 3] {
        self.routes.bats
    }

    pub(in crate::flight) fn bat_delay(&self, i: usize) -> u16 {
        if self.routes.bats[i] {
            seconds(self.feel.colony.bat_wait)
        } else {
            0
        }
    }

    pub fn just_arrived(&self, i: usize) -> bool {
        self.pose.home.get(i) == Some(&true) && !self.previous.home[i]
    }

    pub fn just_folded(&self, i: usize) -> bool {
        self.hanging(i)
            && matches!(self.form, Form::Returning(age) if age == self.feel.motion.return_delays[i]+1)
    }

    pub fn hanging(&self, i: usize) -> bool {
        let Form::Returning(age) = self.form else {
            return false;
        };
        self.routes.bats.get(i) == Some(&true)
            && !self.pose.home[i]
            && age > self.feel.motion.return_delays[i]
            && !self.homing(i)
    }
}

// Slab boundaries are closed. Reserve a millimetre so a group
// skimming a clearance face can still move away or along it.
pub(super) fn clear(court: &Court, a: Vec3, b: Vec3) -> bool {
    court.camera_limit(a, b, super::CLEARANCE - 0.001) >= 1.
        && court.camera_limit(b, b, super::CLEARANCE) >= 1.
}

// Spend at most one straight segment per tick. A bend within a tick would
// cut through the corner in both the contact test and the Printed frame.
pub(super) fn travel(court: &Court, from: Vec3, to: Vec3, step: f32) -> Vec3 {
    let advance = |end: Vec3| {
        if from.distance(end) <= step {
            end
        } else {
            from + (end - from).normalize_or_zero() * step
        }
    };
    if clear(court, from, to) {
        return advance(to);
    }

    // The deck touches its piers and the steps touch the terrace. Choosing
    // a bend around just the first solid can strand a group under the span.
    // Search visible corners only on a blocked dive, keeping the first leg
    // of the shortest path. The corners stay fixed as the group advances.
    struct Corner {
        at: Vec3,
        first: Vec3,
        cost: f32,
        left: f32,
    }
    let mut open = Vec::new();
    let mut corner = |at: Vec3| {
        if at == from {
            return;
        }
        open.push(Corner {
            at,
            first: at,
            cost: f32::INFINITY,
            left: at.distance(to),
        });
    };
    for wall in &court.solids {
        let lo = wall.min - Vec3::splat(super::MARGIN);
        let hi = wall.max + Vec3::splat(super::MARGIN);
        let z = to.z.clamp(lo.z, hi.z);
        for x in [lo.x, hi.x] {
            corner(Vec3::new(x, hi.y, z));
            if lo.y >= 0.18 {
                corner(Vec3::new(x, lo.y, z));
            }
        }
        for z in [lo.z, hi.z] {
            for x in [lo.x, hi.x] {
                corner(Vec3::new(x, to.y.min(hi.y), z));
                corner(Vec3::new(x, hi.y, z));
            }
            let x = to.x.clamp(lo.x, hi.x);
            corner(Vec3::new(x, hi.y, z));
            if lo.y >= 0.18 {
                corner(Vec3::new(x, lo.y, z));
            }
        }
    }
    let mut at = from;
    let mut cost = 0.;
    let mut first = None;
    loop {
        for c in &mut open {
            let next = cost + at.distance(c.at);
            if next < c.cost && clear(court, at, c.at) {
                c.cost = next;
                c.first = first.unwrap_or(c.at);
            }
        }
        let Some((i, _)) = open
            .iter()
            .enumerate()
            .filter(|(_, c)| c.cost.is_finite())
            .min_by(|(_, a), (_, b)| (a.cost + a.left).total_cmp(&(b.cost + b.left)))
        else {
            return from;
        };
        let c = open.swap_remove(i);
        if clear(court, c.at, to) {
            return advance(c.first);
        }
        at = c.at;
        cost = c.cost;
        first = Some(c.first);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{DT, Events, Input, Kind, Solid, Species};
    use glam::{Vec2, vec3};

    fn returning(from: Vec3) -> Flight {
        let mut game = Flight::at(Vec3::ZERO, 0., Court { solids: vec![] });
        game.form = Form::Returning(0);
        game.pose.home = [false, true, true];
        game.pose.flock[0] = from;
        game.rehearse_bats([true, false, false]);
        game
    }

    #[test]
    fn bats_wait_at_the_real_position_then_take_the_fastest_straight_line() {
        let start = vec3(6., 1.16, 8.);
        let mut times = Vec::new();
        for species in Species::ALL.into_iter().map(Some).chain([None]) {
            let mut g = returning(start);
            if let Some(s) = species {
                g.rehearse_bats([false; 3]);
                g.groups[0] = s;
            }
            let mut moving = 0;
            for age in 0..120 {
                let before = g.pose.flock[0];
                g.flock(&mut Events::default());
                let after = g.pose.flock[0];
                if species.is_none() {
                    assert_eq!(g.hanging(0), age < 32);
                    if age < 32 {
                        assert_eq!(after, start);
                        assert!(!g.homing(0));
                    } else {
                        assert!(g.homing(0) && after.is_finite());
                        let delta = g.pose.center() - before;
                        assert!((after - before).cross(delta).length() < 0.0001);
                        assert!(
                            ((after - before).length() - (48. * DT).min(delta.length())).abs()
                                < 0.00001
                        );
                    }
                }
                moving += u16::from(before != after);
                if g.pose.home[0] {
                    eprintln!(
                        "{species:?}: 10 m, {moving} moving, {} total ticks",
                        age + 1
                    );
                    times.push(moving);
                    break;
                }
            }
        }
        assert_eq!(times.len(), 4);
        assert!(times[..3].iter().all(|&ticks| ticks > times[3]));
    }

    #[test]
    fn bats_hear_one_recall_in_slot_order_and_leave_their_neighbours_alone() {
        for slot in 0..3 {
            let mut g = Flight::at(Vec3::ZERO, 0., Court { solids: vec![] });
            g.groups = Species::ALL;
            let mut original = g.clone();
            g.rehearse_bats(std::array::from_fn(|i| i == slot));
            let mut calls = 0;
            let mut hold = 0;
            let mut first = None;
            let delay = [0, 10, 22][slot];
            for t in 0..180 {
                let input = Input {
                    movement: Vec2::Y,
                    launch: t == 0,
                    held: t < 60,
                    ..Default::default()
                };
                let before = g.pose.flock[slot];
                // Keep the target identical. A later arrival otherwise
                // raises the mask by a few mm as the cloak reforms.
                original.pose.scatter = g.pose.scatter;
                original.step(input);
                calls += usize::from(g.step(input).recall);
                for i in 0..3 {
                    if i != slot {
                        assert_eq!(g.pose.flock[i], original.pose.flock[i]);
                        assert_eq!(g.homing(i), original.homing(i));
                    }
                }
                if g.hanging(slot) {
                    assert_eq!(before, g.pose.flock[slot]);
                    assert_eq!(t, 60 + delay + hold);
                    hold += 1;
                }
                if g.homing(slot) {
                    first.get_or_insert(t);
                }
            }
            assert_eq!(
                (calls, hold, first, g.home()),
                (1, 32, Some(60 + delay + 32), 3)
            );
        }
    }

    #[test]
    fn bats_slide_along_the_ox_and_rejoin_after_the_flank() -> Result<(), &'static str> {
        let mut g = crate::flight::drill::practice_flight();
        g.rehearse_bats([true; 3]);
        let ox = g
            .court
            .solids
            .iter()
            .copied()
            .find(|w| w.kind == Kind::Ox)
            .ok_or("missing Ox")?;
        let mut alongside = 0;
        for t in 0..165 {
            let a = g.pose.flock[2];
            g.step(Input {
                launch: t == 0,
                held: true,
                movement: Vec2::Y,
                ..Input::default()
            });
            let b = g.pose.flock[2];
            assert!(ox.clearance(a, b, 0.) >= 1.);
            if (ox.min.z..ox.max.z).contains(&b.z) && b.x < ox.max.x + 0.16 {
                alongside += 1;
            }
        }
        assert!(alongside > 5, "{alongside}");
        assert!(g.pose.flock[2].z < ox.min.z - 1., "{:?}", g.pose.flock);
        Ok(())
    }

    fn on_flank(feet: Vec3, tick: u16) -> Flight {
        let mut g = Flight::at(feet, 0., Court::default());
        g.rehearse_bats([true; 3]);
        for t in 0..=tick {
            g.step(Input {
                launch: t == 0,
                held: true,
                movement: Vec2::Y,
                ..Input::default()
            });
        }
        let at = g.pose.flock[2];
        assert_eq!(g.court.camera_limit(at, at, super::super::MARGIN), 0.);
        assert!(g.flock_drift[2].length() > 0.01);
        g
    }

    const FLANKS: [(Vec3, u16); 2] = [(vec3(14.8, 0., -1.8), 88), (vec3(8.5, 0., 5.), 61)];

    #[test]
    fn bats_coast_along_the_flank_until_they_fold() {
        for (feet, tick) in FLANKS {
            let mut g = on_flank(feet, tick);
            let start = g.pose.flock[2];
            for _ in 0..22 {
                let a = g.pose.flock[2];
                g.step(Input::default());
                assert!(g.court.camera_limit(a, g.pose.flock[2], 0.) >= 1.);
            }
            let stop = g.pose.flock[2];
            assert!(start.distance(stop) > 1., "{feet}: {start} -> {stop}");
            g.step(Input::default());
            assert!(g.hanging(2));
            assert_eq!(stop, g.pose.flock[2]);
        }
    }

    #[test]
    fn bats_can_feint_away_from_the_flank() {
        for (feet, tick) in FLANKS {
            let mut g = on_flank(feet, tick);
            let start = g.pose.flock[2];
            for t in 0..12 {
                let a = g.pose.flock[2];
                let e = g.step(Input {
                    held: true,
                    feint: t == 0,
                    yaw: -std::f32::consts::FRAC_PI_2,
                    ..Input::default()
                });
                assert_eq!(e.feint, t == 0);
                assert!(g.court.camera_limit(a, g.pose.flock[2], 0.) >= 1.);
            }
            let stop = g.pose.flock[2];
            assert!(stop.x - start.x > 1., "{feet}: {start} -> {stop}");
        }
    }

    #[test]
    fn bats_grazing_the_clearance_box_resume_the_dive() {
        let mut g = returning(vec3(0., 1.16, 4. + super::super::CLEARANCE));
        let wall = Solid {
            kind: Kind::Tower,
            min: vec3(-1., 0., 2.),
            max: vec3(1., 8., 4.),
        };
        g.court.solids.push(wall);
        for age in 0..96 {
            let a = g.pose.flock[0];
            g.flock(&mut Events::default());
            let b = g.pose.flock[0];
            assert!(b.is_finite() && wall.clearance(a, b, 0.) >= 1.);
            if age >= 32 {
                assert!(a != b && !g.hanging(0), "{age} {a}");
            }
            if g.pose.home[0] {
                break;
            }
        }
        assert!(g.pose.home[0]);
    }

    #[test]
    fn bats_over_the_steps_keep_their_line_across_the_terrace() {
        let court = Court::default();
        let mut a = vec3(13.1, 0.22, 12.);
        let target = vec3(19., 2.84, 12.);
        for _ in 0..22 {
            let b = travel(&court, a, target, 0.4);
            assert!(court.camera_limit(a, b, 0.) >= 1.);
            assert!((b.z - target.z).abs() < 0.001, "{b}");
            a = b;
            if a == target {
                break;
            }
        }
        assert_eq!(a, target);
    }

    #[test]
    fn bats_wait_survives_landing_and_only_a_new_split_can_restart_it() {
        for relaunch in [false, true] {
            let mut g = Flight::at(Vec3::ZERO, 0., Court { solids: vec![] });
            g.rehearse_bats([true; 3]);
            let mut calls = vec![];
            let mut sends = vec![];
            let mut split = vec![];
            let mut landed = false;
            let mut arrivals = 0;
            for t in 0..300 {
                let e = g.step(Input {
                    movement: Vec2::Y,
                    launch: t == 0 || relaunch && t == 65,
                    held: t < 52 || relaunch && (65..114).contains(&t),
                    land: !relaunch && t == 54,
                    feint: matches!(t, 26 | 60 | 86),
                    ..Default::default()
                });
                if e.recall {
                    calls.push(t);
                }
                if e.feint {
                    sends.push(t);
                }
                if e.split {
                    split.push(t);
                }
                arrivals += e.wings;
                landed |= g.grounded() && g.hanging(2);
                if (52..65).contains(&t) {
                    assert!(g.hanging(0) && g.feint_target().is_none());
                }
                if relaunch && (65..114).contains(&t) {
                    assert!((0..3).all(|i| !g.hanging(i) && !g.homing(i)));
                }
                if relaunch && (114..146).contains(&t) {
                    assert!(g.hanging(0));
                }
            }
            assert_eq!((arrivals, g.home()), (3, 3));
            if relaunch {
                assert_eq!(
                    (calls, sends, split),
                    (vec![52, 114], vec![26, 86], vec![0, 65])
                );
            } else {
                assert_eq!((calls, sends, split), (vec![52], vec![26], vec![0]));
                assert!(landed);
            }
        }
    }

    #[test]
    fn bats_clear_the_pier_deck_and_steps_of_the_practice_square() {
        let court = Court::default();
        for (start, end) in [
            (vec3(7.1, 1.2, 1.), vec3(7.1, 1.2, -5.)),
            (vec3(7.1, 1.2, 1.), vec3(7.1, 6.1, -2.)),
            (vec3(6., 1.2, -2.), vec3(7.1, 6.1, -2.)),
            (vec3(12., 0.4, 12.), vec3(18., 2.84, 12.)),
        ] {
            for (mut a, target) in [(start, end), (end, start)] {
                for _ in 0..120 {
                    let b = travel(&court, a, target, 0.4);
                    assert!(
                        b.is_finite() && b != a && a.distance(b) < 0.401,
                        "{a} to {target}"
                    );
                    assert!(court.camera_limit(a, b, 0.) >= 1.);
                    a = b;
                    if a == target {
                        break;
                    }
                }
                assert_eq!(a, target);
            }
        }
    }

    #[test]
    fn bats_clear_every_segment_round_a_wall_and_make_progress() {
        let wall = Solid {
            kind: Kind::Tower,
            min: vec3(-1., 0., 2.),
            max: vec3(1., 8., 4.),
        };
        for start in [vec3(0., 1.16, 8.), vec3(-0.9, 2., 4.14), vec3(0., 9., 5.)] {
            let mut g = returning(start);
            g.court.solids.push(wall);
            for age in 0..120 {
                let a = g.pose.flock[0];
                g.flock(&mut Events::default());
                let b = g.pose.flock[0];
                assert!(b.is_finite() && wall.clearance(a, b, 0.) >= 1.);
                if age >= 32 {
                    assert!(a != b && a.distance(b) < 0.401);
                }
                if g.pose.home[0] {
                    break;
                }
            }
            assert!(g.pose.home[0]);
        }
    }
}

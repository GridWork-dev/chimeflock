use super::*;
use crate::flight::Species;
use crate::flight::{Court, FLOAT_DEPTH, FLOAT_WIDTH, Input, Kind};
use glam::Vec2;

mod crossing;
mod tactics;
mod timing;

#[test]
fn double_turn_routes() {
    for species in [Species::Starling, Species::Beetle, Species::Spider] {
        for side in [-1., 1.] {
            for low in [false, true] {
                let mut a = Attempt::new(Lesson::Charge, side);
                a.ox = Ceremony::double_turn(side);
                let lane = if low {
                    2.7
                } else if species == Species::Beetle {
                    3.5
                } else {
                    3.4
                };
                a.game = Flight::at(
                    vec3(lane * side, 0., if low { -9.15 } else { 2. }),
                    0.,
                    crate::flight::journey::Place::Square.court(),
                );
                a.game.groups = [species; 3];
                let launch = if low { 264 } else { 224 };
                let mut stops = 0;
                for t in 0..900 {
                    let mut i = if t < launch || t > 340 {
                        Input::default()
                    } else {
                        slip(t - launch, 72)
                    };
                    if !low
                        && (224..if species == Species::Beetle { 251 } else { 240 }).contains(&t)
                    {
                        i.lift = 1.;
                    }
                    let b = a.step(i, low && t == 258);
                    if b.interrupt {
                        stops += 1;
                        assert_eq!(a.ox.low_stop, low);
                        assert_eq!(a.ox.phase, Phase::Bow);
                        assert_eq!(a.ox.last.and_then(|c| c.group).is_none(), low);
                    }
                    if b.complete {
                        break;
                    }
                }
                assert_eq!(stops, 1, "{species:?} {side} low {low}");
                assert_eq!(a.ox.phase, Phase::Complete);
            }
        }
    }
}
#[test]
fn double_turn_miss_finishes_charge_and_recovers() -> Result<(), &'static str> {
    let mut a = Attempt::new(Lesson::Charge, 1.);
    a.ox = Ceremony::double_turn(1.);
    let mut missed = false;
    for _ in 0..900 {
        let b = a.step(Input::default(), false);
        if b.missed {
            assert_eq!(a.ox.phase, Phase::Recover);
            missed = true;
        }
        if missed && b.ready {
            assert_eq!(a.ox.lead, -1.);
            return Ok(());
        }
    }
    Err("No second pass")
}

#[derive(Clone)]
struct Attempt {
    game: Flight,
    ox: Ceremony,
}
impl Attempt {
    fn new(lesson: Lesson, lead: f32) -> Self {
        let mut court = Court::default();
        court
            .solids
            .retain(|s| matches!(s.kind, Kind::Step | Kind::Terrace | Kind::Tower));
        Self {
            game: Flight::at(vec3(3.8 * lead, 0., 22.), 0., court),
            ox: Ceremony::new(lesson, lead),
        }
    }

    fn step(&mut self, input: Input, strike: bool) -> Feedback {
        self.ox.prepare(&mut self.game);
        self.fly(input, strike)
    }
    fn fly(&mut self, input: Input, strike: bool) -> Feedback {
        let before = self.game.pose;
        let events = self.game.step(input);
        self.ox.step(&mut self.game, before, events, strike)
    }
    fn play(&mut self) -> Feedback {
        let (i, s) = rehearsal::pilot(&self.ox, &self.game);
        self.step(i, s)
    }
}

fn slip(t: usize, end: usize) -> Input {
    Input {
        movement: Vec2::Y,
        launch: t == 0,
        held: t < end,
        ..Input::default()
    }
}

#[test]
fn a_rush_draws_two_steps_then_stops_a_moving_charge_on_either_shoulder() {
    for lead in [1., -1.] {
        let mut trial = Attempt::new(Lesson::Charge, lead);
        let (mut steps, mut prompts, mut rings) = (0, 0, 0);
        let mut launched = false;
        for t in 0..270 {
            let e = trial.step(slip(t, 209), false);
            steps += u32::from(e.step);
            launched |= e.charge;
            prompts += u32::from(trial.ox.release_now());
            if e.ring {
                rings += 1;
                assert!(launched && steps == 2);
                assert!(trial.ox.can_interrupt());
            }
            if e.interrupt {
                break;
            }
        }
        assert_eq!(rings, 1);
        assert!(prompts >= 24);
        assert!(trial.ox.interrupted);
        assert!(
            trial
                .ox
                .last
                .is_some_and(|c| c.side == lead && c.exposed && c.group.is_some())
        );
        assert_eq!(trial.ox.lesson, Lesson::Sweep);
        assert_eq!(trial.ox.side(), -lead);
        assert!(matches!(trial.ox.departed(),Some((Phase::Charge,_,speed,_)) if speed>1.));
    }
}

#[test]
fn an_early_interrupt_carries_the_raised_hoof_into_the_turn() {
    for lesson in [Lesson::Charge, Lesson::Final] {
        for lead in [-1., 1.] {
            let mut rush = Attempt::new(lesson, lead);
            rush.game = Flight::at(vec3(3.5 * lead, 0., -9.), 0., rush.game.court);
            let mut unbroken = rush.clone();
            for _ in 0..108 {
                unbroken.step(Input::default(), false);
                if rush.play().interrupt {
                    break;
                }
            }
            assert_eq!(rush.ox.phase, Phase::Pivot);
            assert_eq!(unbroken.ox.phase, Phase::Tell);
            let lift = unbroken.ox.step_lift(lead);
            assert!(lift > 0.99);
            assert!((rush.ox.departed_lift(lead) - lift).abs() < 1e-5);
            assert!(rush.ox.departed_lift(-lead) < 1e-5);
            assert!(
                rush.ox
                    .departed()
                    .is_some_and(|(phase, u, ..)| phase == Phase::Tell
                        && (u - unbroken.ox.progress()).abs() < 1e-5)
            );
        }
    }
}

#[test]
fn the_same_passing_float_allows_a_late_ring_and_a_banked_interrupt() {
    // docs/bell-ox.md describes the two lines.
    let mut straight = Attempt::new(Lesson::Charge, 1.);
    for _ in 0..657 {
        straight.step(Input::default(), false);
    }
    let mut bank = straight.clone();
    let mut clear = straight.clone();
    for t in 0..243 {
        let input = slip(t, 109);
        let a = straight.step(input, false);
        let x = match t {
            0..=27 => 1.,
            44..=71 => -1.,
            _ => 0.,
        };
        let b = bank.step(
            Input {
                movement: Vec2::new(x, 1.).clamp_length_max(1.),
                ..slip(t, 132)
            },
            false,
        );
        assert_eq!(straight.ox.float(), bank.ox.float());
        assert!(!a.hit && !b.hit && !a.interrupt);
        assert_eq!(straight.game.grounded(), t >= 157);
        assert_eq!(bank.game.grounded(), t >= 180);
        assert_eq!(a.pivot, t == 242);
        assert_eq!(b.interrupt, t == 176);
        assert_eq!(b.pivot, t == 176);
        if t == 40 {
            assert!(bank.game.pose.feet.x > 7.);
        }
        // Shift only the float in the control run. Its first two arrivals
        // and every step of the mask must match the straight approach.
        clear.game.set_float(Some(vec3(-8., 0., 6.8)));
        let control = clear.fly(input, false);
        assert_eq!(control.graze, t == 153);
        assert_eq!(straight.game.pose.feet, clear.game.pose.feet);
    }
    assert_eq!(clear.ox.arrivals, [Some(779), Some(794), Some(811)]);
    assert_eq!(straight.ox.arrivals, [Some(779), Some(794), Some(825)]);
    assert_eq!(bank.ox.arrivals, [Some(803), Some(815), Some(834)]);
    assert_eq!(clear.ox.last, None);
    for (a, tick, exposed) in [(&straight, 820, false), (&bank, 826, true)] {
        assert!(a.ox.last.is_some_and(|c| c.group == Some(2)
            && c.side == 1.
            && c.tick == tick
            && c.exposed == exposed));
        assert_eq!(a.ox.interrupted, exposed);
        assert_eq!(a.ox.lesson, Lesson::Sweep);
    }
}

#[test]
fn an_early_foot_or_a_single_rescue_still_leaves_a_full_rush() {
    for lead in [1., -1.] {
        for end in [155, 170, 182] {
            let mut a = Attempt::new(Lesson::Charge, lead);
            let (mut grazes, mut rings, mut rescues) = (0, 0, 0);
            for t in 0..510 {
                let i = Input {
                    land: t == end,
                    ..slip(t, end)
                };
                // Give the player time to hear the clack. One press rescues
                // a brush, but repeated attempts cannot turn a miss into one.
                let e = a.step(i, t == 240 || (end == 155 && t > 213 && t % 2 == 0));
                if end == 170 {
                    assert_eq!(e.graze, t == 213);
                    assert_eq!(e.rescue, t == 240);
                }
                grazes += u32::from(e.graze);
                rings += u32::from(e.ring);
                rescues += u32::from(e.rescue);
                assert!(!e.interrupt);
            }
            let rescued = u32::from(end == 170);
            assert_eq!(
                (grazes, rings, rescues),
                (rescued, u32::from(end != 155), rescued)
            );
            assert_eq!(a.ox.lesson == Lesson::Sweep, end != 155);
            if let Some(last) = a.ox.last {
                assert!(!last.exposed && last.side == lead);
                assert_eq!(last.group.is_none(), rescued == 1);
            }
        }
    }
}

#[test]
fn parked_and_high_masks_cannot_finish_and_the_low_lane_bites_once_per_rush() {
    for airborne in [false, true] {
        let mut a = Attempt::new(Lesson::Final, 1.);
        a.game = Flight::at(Vec3::ZERO, 0., a.game.court);
        let mut hits = 0;
        for t in 0..900 {
            let i = Input {
                launch: t == 0 && airborne,
                held: airborne,
                lift: f32::from(airborne),
                ..Input::default()
            };
            let e = a.step(i, true);
            hits += u32::from(e.hit);
            assert!(!e.ring && !e.learned && !e.complete);
        }
        assert_eq!(hits, u32::from(!airborne));
        assert_eq!(a.ox.misses, 1);
        assert_eq!(a.ox.lesson, Lesson::Final);
    }
}

#[test]
fn a_clean_moving_return_clears_the_sweep_but_parking_short_still_hurts() {
    // Follow the marked line up to the cue, then allow human reaction
    // time before release. The bell can ring before the mask reaches it.
    for lesson in [Lesson::Charge, Lesson::Sweep, Lesson::Final] {
        for lead in [1., -1.] {
            let mut line = Attempt::new(lesson, lead);
            for _ in 0..960 {
                if line.ox.phase == Phase::Sweep && line.ox.release_now() {
                    break;
                }
                line.play();
            }
            assert!(line.ox.phase == Phase::Sweep && line.ox.release_now());
            let v = line.game.pose.velocity;
            let forward = Vec2::new(v.x, -v.z).normalize_or_zero();
            // At +14, releasing movement as well as slip leaves the
            // mask short of the plane even though the birds ring it.
            for (delay, park) in [(12, false), (18, false), (14, true)] {
                let mut a = line.clone();
                let (mut hit, mut rang, mut crossed, mut passed) = (false, false, false, false);
                for t in 0..120 {
                    let held = t < delay;
                    let i = Input {
                        movement: if park && !held { Vec2::ZERO } else { forward },
                        held,
                        ..Input::default()
                    };
                    let e = a.step(i, false);
                    rang |= e.ring;
                    hit |= e.hit;
                    crossed |= e.crossed;
                    passed |= e.learned || e.bow;
                    if passed {
                        break;
                    }
                }
                assert!(rang, "{lesson:?}, lead {lead}, delay {delay}, park {park}");
                assert_eq!(
                    (hit, crossed, passed),
                    (park, !park, !park),
                    "{lesson:?}, lead {lead}, delay {delay}, park {park}"
                );
            }
        }
    }
}

#[test]
fn the_sweep_requires_both_a_crossing_and_a_far_bell() {
    // Approach the sweep from the north. At 59 ticks the mask turns back
    // short of bronze, at 62 a dive carries it through the waist. Holding
    // the slip all the way crosses without recalling any birds.
    for lead in [1., -1.] {
        for release in [Some(59), Some(62), None] {
            let mut a = Attempt::new(Lesson::Sweep, lead);
            a.game = Flight::at(vec3(-lead * 2.6, 0., -16.), 0., a.game.court);
            for _ in 0..216 {
                a.step(Input::default(), false);
            }
            assert_eq!(a.ox.phase, Phase::Sweep);
            let (mut rang, mut crossed, mut learned, mut hit) = (false, false, false, false);
            for t in 0..540 {
                let held = release.is_none_or(|end| t < end);
                let i = Input {
                    launch: t == 0,
                    held,
                    land: release == Some(t),
                    movement: if held { -Vec2::Y } else { Vec2::Y },
                    ..Input::default()
                };
                let e = a.step(i, false);
                rang |= e.ring;
                crossed |= e.crossed;
                learned |= e.learned;
                hit |= e.hit;
                assert!(!e.bow);
            }
            assert_eq!(rang, release.is_some());
            assert_eq!(
                crossed,
                release != Some(59),
                "lead {lead}, release {release:?}"
            );
            assert_eq!(learned, rang && crossed);
            assert_eq!(hit, !crossed);
            assert_eq!(a.ox.misses, u16::from(!learned));
        }
    }
}

#[test]
fn crest_the_paper_and_dive_to_an_interrupt_on_either_side() {
    for lead in [1., -1.] {
        let mut a = Attempt::new(Lesson::Charge, lead);
        let mut release = usize::MAX;
        for t in 0..300 {
            let lift = match t {
                0..=59 => 1.,
                115..=163 => -1.,
                _ => 0.,
            };
            let e = a.step(
                Input {
                    lift,
                    ..slip(t, release)
                },
                false,
            );
            if t == 94 {
                assert!(a.game.pose.feet.y > 6.);
                assert!((a.game.pose.feet.z - a.ox.float().z).abs() < 1.);
            }
            if a.ox.release_now() && release == usize::MAX {
                release = t + 20;
            }
            assert!(!e.hit);
        }
        assert!(a.ox.interrupted);
    }
}

#[test]
fn a_vertical_slip_can_answer_the_raised_bell_from_below() {
    for side in [-1., 1.] {
        let mut a = Attempt::new(Lesson::Sweep, side);
        a.ox.rematch = true;
        let mark = a.ox.sweep_point(0.08).with_y(0.);
        a.game = Flight::at(mark, 0., a.game.court);
        for _ in 0..crate::flight::seconds(a.ox.duration()) {
            a.step(Input::default(), false);
        }
        assert_eq!(a.ox.phase, Phase::Sweep);
        for t in 0..80 {
            let e = a.step(
                Input {
                    launch: t == 0,
                    held: t < 35,
                    lift: 1.,
                    ..Input::default()
                },
                false,
            );
            assert!(!e.short_call && !e.hit);
            if e.learned {
                break;
            }
        }
        assert_eq!(a.ox.lesson, Lesson::Final);
        assert!(
            a.ox.crossed
                && a.ox
                    .last
                    .is_some_and(|c| c.group.is_some() && c.target.y > 3.9)
        );
    }
}

#[test]
fn a_late_ring_or_graze_rescue_can_still_finish_the_final_pass() {
    for lead in [1., -1.] {
        for end in [170, 182] {
            let mut a = Attempt::new(Lesson::Final, lead);
            let mut rescued = false;
            for t in 0..3000 {
                let e = if t <= 230 {
                    a.step(
                        Input {
                            land: t == end,
                            ..slip(t, end)
                        },
                        t == 214,
                    )
                } else {
                    a.play()
                };
                rescued |= e.rescue;
                assert!(!e.missed && !e.interrupt && !e.hit);
                if e.complete {
                    break;
                }
            }
            assert_eq!(rescued, end == 170);
            assert_eq!(a.ox.phase, Phase::Complete);
        }
    }
}

#[test]
fn the_opposite_lead_can_be_answered_from_the_same_mark_with_keys_alone() {
    let mut a = Attempt::new(Lesson::Final, -1.);
    a.game = Flight::at(vec3(3.8, 0., 22.), 0., a.game.court);
    let mut contacts = vec![];
    for t in 0..907 {
        let movement = match t {
            0..60 => Vec2::new(-1., 1.).normalize(),
            60..264 => Vec2::Y,
            264..348 => Vec2::X,
            480..516 => -Vec2::Y,
            _ => Vec2::ZERO,
        };
        let e = a.step(
            Input {
                movement,
                launch: t == 0 || t == 480,
                held: t < 216 || (480..516).contains(&t),
                ..Input::default()
            },
            false,
        );
        assert!(!e.hit && !e.missed && !e.learned);
        if e.ring
            && let Some(c) = a.ox.last
        {
            contacts.push((c.tick, c.side, c.exposed));
        }
        assert_eq!(e.interrupt, t == 260);
        // The running turn at 264 sheds 8 cm of forward travel. The
        // mask crosses one tick sooner, with both contacts unchanged.
        assert_eq!(e.crossed, t == 512);
        assert_eq!(e.bow, t == 516);
        assert_eq!(e.meet, t == 648);
    }
    assert_eq!(contacts, [(222, -1., true), (517, 1., true)]);
    assert_eq!(a.ox.phase, Phase::Complete);
}

#[test]
fn misread_the_final_sweep_then_earn_the_other_lead_and_one_bow() {
    for lead in [-1., 1.] {
        let mut a = Attempt::new(Lesson::Charge, lead);
        let (mut learned, mut met, mut bowed, mut complete) = (0, 0, 0, 0);
        let mut failed_lead = None;
        let mut retry = false;
        for _ in 0..7200 {
            let decline = a.ox.lesson == Lesson::Final && a.ox.linked && failed_lead.is_none();
            let e = if decline {
                a.step(Input::default(), false)
            } else {
                a.play()
            };
            learned += u32::from(e.learned);
            if e.missed {
                assert_eq!(a.ox.lesson, Lesson::Final);
                assert_eq!(learned, 2);
                assert!(!a.ox.linked);
                failed_lead = Some(a.ox.lead);
            }
            if let Some(failed) = failed_lead {
                assert_eq!(a.ox.lesson, Lesson::Final);
                if e.ready {
                    assert_eq!(a.ox.lead, -failed);
                    retry = true;
                }
            }
            if e.bow {
                assert!(a.ox.linked && a.ox.crossed && a.ox.answered);
                bowed += 1;
            }
            if e.meet {
                assert!(a.ox.bell(-1.).distance(a.ox.bell(1.)) < 1.15);
                assert!(a.ox.bow() > 0.);
                met += 1;
            }
            if e.complete {
                complete += 1;
                break;
            }
        }
        assert!(retry);
        assert_eq!((learned, bowed, met, complete), (2, 1, 1, 1));
        assert_eq!(a.ox.phase, Phase::Complete);
        assert_eq!(a.play(), Feedback::default());
    }
}

#[test]
fn the_turn_after_a_stop_draws_instead_of_throwing_the_far_bell_out() {
    for lead in [-1., 1.] {
        for rematch in [false, true] {
            let mut outside = Ceremony::new(Lesson::Sweep, lead);
            outside.rematch = rematch;
            let mut inside = outside.clone();
            inside.interrupted = true;
            let arc = |c: &Ceremony| [0., 0.5, 1.].map(|t| c.sweep_point(t));
            let [a, b, c] = arc(&outside);
            let [d, e, f] = arc(&inside);
            assert!(b.z - a.z > 3. && c.z - b.z > 2., "outside {a} {b} {c}");
            assert!(e.z - d.z < -0.9 && f.z - d.z < -1.2, "inside {d} {e} {f}");
            assert!(a.distance(d) > 0.65, "both turns opened at {a} and {d}");
            assert!(c.distance(f) > 6.);
            outside.phase = Phase::Sweep;
            inside.phase = Phase::Sweep;
            assert_eq!(inside.duration() - outside.duration(), 1.);
        }
    }
}

#[test]
fn a_line_through_the_inside_waist_will_miss_the_outside_sweep_and_vice_versa() {
    for lead in [-1., 1.] {
        for stop in [false, true] {
            let crossing = |inside| {
                let mut trial = Attempt::new(Lesson::Sweep, lead);
                trial.ox.interrupted = inside;
                trial
            };
            let mut read = crossing(stop);
            let mut misread = crossing(!stop);
            // Pick the crossing from the projected curve, then approach
            // across the square. Repeat the identical stick and recall
            // against the other turn at the same fraction of its sweep.
            let mark = read.ox.sweep_point(0.65);
            for pass in [&mut read, &mut misread] {
                let start = mark.with_y(0.) - Vec3::X * (lead * 8.);
                pass.game = Flight::at(start, 0., pass.game.court.clone());
                for _ in 0..630 {
                    if pass.ox.phase == Phase::Sweep && pass.ox.progress() >= 0.55 {
                        break;
                    }
                    pass.step(Input::default(), false);
                }
                assert_eq!(pass.ox.phase, Phase::Sweep);
                assert!((0.55..0.56).contains(&pass.ox.progress()));
                assert!(pass.game.pose.feet.distance(start) < 0.01);
            }
            let mut learned = false;
            for t in 0..120 {
                let i = Input {
                    movement: Vec2::X * lead,
                    ..slip(t, 54)
                };
                let e = read.step(i, false);
                let miss = misread.step(i, false);
                assert!(!miss.crossed && !miss.ring && !miss.learned);
                assert!(!e.hit && !e.graze);
                if e.learned {
                    learned = true;
                    break;
                }
            }
            assert!(
                learned && read.ox.crossed && read.ox.answered,
                "lead {lead}, stop {stop}"
            );
            // Let every late group finish. On the wrong line the Ox must
            // play out the turn and keep the sweep lesson for the retry.
            for _ in 0..320 {
                let e = misread.step(Input::default(), false);
                assert!(!e.crossed && !e.ring && !e.learned && !e.graze);
                if e.missed {
                    break;
                }
            }
            assert_eq!(misread.game.home(), 3);
            assert_eq!(misread.ox.misses, 1);
            assert_eq!(misread.ox.lesson, Lesson::Sweep);
        }
    }
}

#[test]
fn the_preview_and_the_actual_turn_share_one_arc_without_snapping() {
    let mut a = Attempt::new(Lesson::Sweep, 1.);
    let halfway = a.ox.sweep_point(0.5);
    let mut checked = false;
    for _ in 0..1296 {
        let before = [a.ox.bell(-1.), a.ox.bell(1.)];
        a.step(Input::default(), false);
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            assert!(
                before[i].distance(a.ox.bell(side)) < 0.15,
                "snap at {:?}",
                a.ox.phase
            );
        }
        if a.ox.phase == Phase::Sweep && (a.ox.progress() - 0.5).abs() < 1e-5 {
            assert!(halfway.distance(a.ox.target()) < 1e-4);
            checked = true;
        }
    }
    assert!(checked);
}

#[test]
fn paper_stays_off_the_steps_and_there_is_a_clear_high_crossing() {
    let mut a = Attempt::new(Lesson::Charge, 1.);
    for t in 0..1680 {
        let i = Input {
            launch: t == 0,
            held: true,
            lift: f32::from(t < 68),
            movement: Vec2::Y,
            ..Input::default()
        };
        let e = a.step(i, false);
        assert!(!e.hit && !e.ring);
        let center = a.ox.float();
        for s in &a.game.court.solids {
            if matches!(s.kind, Kind::Step | Kind::Terrace) {
                assert!(
                    (center.x - s.center().x).abs() > (FLOAT_WIDTH + s.size().x) / 2.
                        || (center.z - s.center().z).abs() > (FLOAT_DEPTH + s.size().z) / 2.
                );
            }
        }
        if t == 144 {
            assert!(a.game.pose.feet.z < 0. && a.game.pose.feet.y > 4.5);
        }
    }
}

#[test]
fn rehearsal_can_rejoin_with_either_lead_and_every_colony() {
    for lead in [1., -1.] {
        for groups in 0..27 {
            let mut a = Attempt::new(Lesson::Charge, lead);
            a.game = Flight::at(vec3(4., 0., 11.), 0., a.game.court);
            a.game.groups =
                std::array::from_fn(|i| Species::ALL[groups / 3_usize.pow(i as u32) % 3]);
            a.game.pose.velocity = Vec3::NEG_Z * 10.;
            let mut hits = 0;
            for _ in 0..7200 {
                let e = a.play();
                hits += u32::from(e.hit);
                if e.complete {
                    break;
                }
            }
            assert_eq!(a.ox.phase, Phase::Complete, "lead {lead}, mix {groups}");
            assert!(hits < 3);
        }
    }
}

/// One double-turn attempt on the low or high route. Returns the phase the
/// Ox was in on the tick that stopped the charge, or None for a miss.
fn double_turn_stop(
    species: Species,
    side: f32,
    low: bool,
    lane: f32,
    launch: usize,
    lift_until: usize,
) -> Option<Phase> {
    let feel = crate::flight::Feel::default();
    double_turn_stop_with(feel, species, side, low, lane, launch, lift_until)
}

fn double_turn_stop_with(
    feel: crate::flight::Feel,
    species: Species,
    side: f32,
    low: bool,
    lane: f32,
    launch: usize,
    lift_until: usize,
) -> Option<Phase> {
    let mut a = Attempt::new(Lesson::Charge, side);
    a.ox = Ceremony::double_turn(side);
    a.game = Flight::at(
        vec3(lane * side, 0., if low { -9.15 } else { 2. }),
        0.,
        crate::flight::journey::Place::Square.court(),
    );
    a.game.groups = [species; 3];
    a.game.feel = feel;
    for t in 0..900 {
        let mut i = if t < launch || t > launch + 116 {
            Input::default()
        } else {
            slip(t - launch, 72)
        };
        if !low && (launch..lift_until).contains(&t) {
            i.lift = 1.;
        }
        let phase = a.ox.phase;
        let b = a.step(i, low && t == 258);
        if b.interrupt {
            return Some(phase);
        }
        if b.missed || b.complete {
            break;
        }
    }
    None
}

#[test]
fn each_colony_brings_its_own_edge_to_the_double_turn() {
    use Species::{Beetle, Spider, Starling};
    for side in [-1., 1.] {
        // Half a second after the hoof is too late to launch, except for
        // silk spiders holding the corner.
        let late = |s| double_turn_stop(s, side, true, 2.7, 258 + 60, 0);
        assert_eq!(late(Spider), Some(Phase::Tell), "{side}");
        assert_eq!((late(Starling), late(Beetle)), (None, None), "{side}");
        // Only beetles reach the hoof from the wider lane.
        let wide = |s| double_turn_stop(s, side, true, 3.4, 264, 0);
        assert_eq!(wide(Beetle), Some(Phase::Tell), "{side}");
        assert_eq!((wide(Starling), wide(Spider)), (None, None), "{side}");
        // Starlings still ring the raised bell from a late climb, after
        // the Ox has committed to the second line.
        let high = |s| double_turn_stop(s, side, false, 3.4, 420, 436);
        assert_eq!(high(Starling), Some(Phase::Charge), "{side}");
        assert_eq!(high(Beetle), None, "{side}");
    }
}

#[test]
fn the_double_turn_follows_the_flight_file() {
    use Species::{Beetle, Spider, Starling};
    let base = crate::flight::Feel::default();
    let tuned = |edit: fn(&mut crate::flight::Feel)| {
        let mut feel = base;
        edit(&mut feel);
        feel
    };
    let late = |f, s| double_turn_stop_with(f, s, 1., true, 2.7, 258 + 60, 0);
    let silk = tuned(|f| f.ox.hoof_launch_silk = 0.43);
    assert_eq!(late(silk, Spider), None);
    let patient = tuned(|f| f.ox.hoof_launch = 0.62);
    assert_eq!(late(patient, Starling), Some(Phase::Tell));
    let spent = tuned(|f| f.ox.hoof_carry = 0.05);
    assert_eq!(
        double_turn_stop_with(spent, Beetle, 1., true, 3.4, 264, 0),
        None
    );
    let short = tuned(|f| f.ox.beetle_reach = 0.);
    assert_eq!(
        double_turn_stop_with(short, Beetle, 1., true, 3.4, 264, 0),
        None
    );
    let plain = tuned(|f| f.ox.starling_room = 0.);
    assert_eq!(
        double_turn_stop_with(plain, Starling, 1., false, 3.4, 420, 436),
        None
    );

    // The plant, the rush and the recovery move with their numbers.
    let mut a = Attempt::new(Lesson::Charge, 1.);
    a.ox = Ceremony::double_turn(1.);
    a.game.feel = tuned(|f| {
        f.ox.double_plant = 2.;
        f.ox.double_tell = 4.;
        f.ox.double_recover = 2.;
    });
    let (mut planted, mut charged, mut recovery) = (None, None, None);
    for t in 1..900 {
        let b = a.step(Input::default(), false);
        if b.step {
            planted.get_or_insert(t);
        }
        if b.charge {
            charged.get_or_insert(t);
        }
        if b.missed {
            recovery = Some(a.ox.duration());
            break;
        }
    }
    assert_eq!(
        (planted, charged, recovery),
        (Some(240), Some(480), Some(2.))
    );
}

#[test]
fn a_missed_double_turn_marks_the_shoulder_that_leads_next() -> Result<(), &'static str> {
    let mut a = Attempt::new(Lesson::Charge, 1.);
    a.ox = Ceremony::double_turn(1.);
    for _ in 0..900 {
        if a.step(Input::default(), false).missed {
            let lead = a.ox.lead;
            let mut pose = a.game.pose;
            pose.feet = vec3(0., 0., START + 0.3);
            let mark = a.ox.run_up(pose).ok_or("No run-up mark")?;
            assert_eq!(mark.x.signum(), -lead);
            return Ok(());
        }
    }
    Err("No miss")
}

#[test]
fn a_planted_hoof_never_sends_a_close_saint_back_out() {
    for lead in [-1., 1.] {
        let mut a = Attempt::new(Lesson::Charge, lead);
        a.ox = Ceremony::double_turn(lead);
        let mut pose = a.game.pose;
        pose.feet = vec3(2.6 * lead, 0., -7.8);
        a.ox.time = 1.;
        assert!(!a.ox.planted() && a.ox.run_up(pose).is_some());
        a.ox.time = 2.;
        assert!(a.ox.planted() && a.ox.run_up(pose).is_none());
    }
}

#[test]
fn only_the_first_rematch_mends_the_mask() {
    assert!(Ceremony::encore(1.).mends());
    assert!(!Ceremony::double_turn(1.).mends());
    assert!(!Ceremony::new(Lesson::Charge, 1.).mends());
}

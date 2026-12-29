//! Enter every district through its gates. Only a previously earned
//! checkpoint may start another run. No simulation state is written here.
use cf_gameplay::flight::{
    Flight, Input,
    ceremony::{Lesson, Phase},
    journey::{GATE, Journey, Moment, Place, Progress, REPLAY, SIDE_GATE, Tick, rehearsal::Tour},
};
use glam::{Vec3, vec2, vec3};

struct Night {
    world: Journey,
    saint: Flight,
    tour: Tour,
}

impl Night {
    fn resume(progress: Progress) -> Self {
        assert!(progress.valid());
        let (world, saint) = Journey::resume(progress);
        assert_eq!(world.progress, progress);
        assert_eq!(saint.groups, progress.groups);
        assert_eq!(world.mask, 3);
        Self {
            world,
            saint,
            tour: Tour::default(),
        }
    }

    fn step(&mut self, input: Input, strike: bool) -> Tick {
        let t = self.world.step(&mut self.saint, input, strike);
        assert!(self.world.progress.valid(), "{:?}", self.world.progress);
        assert_eq!(self.saint.groups, self.world.progress.groups);
        t
    }

    fn follow(&mut self) -> Tick {
        let (input, strike) = self.tour.input(&self.world, &self.saint);
        let t = self.step(input, strike);
        assert!(!self.world.broken(), "{:?}", self.world.progress);
        t
    }

    fn until(&mut self, done: impl Fn(&Journey, &Tick) -> bool) {
        let reached = (0..120 * 135).any(|_| {
            let tick = self.follow();
            done(&self.world, &tick)
        });
        assert!(
            reached,
            "stalled at {:?}, feet {:?}",
            self.world.progress, self.saint.pose.feet
        );
    }

    fn toward(&self, target: Vec3) -> Input {
        let d = target - self.saint.pose.feet;
        Input {
            movement: vec2(d.x, -d.z).clamp_length_max(1.),
            ..Input::default()
        }
    }

    fn walk(&mut self, target: Vec3) {
        let reached = (0..120 * 10).any(|_| {
            let d = (self.saint.pose.feet - target).with_y(0.);
            d.length() < 0.08 || self.step(self.toward(target), false).entered
        });
        assert!(
            reached,
            "could not reach {target} from {:?}",
            self.saint.pose.feet
        );
    }
}

#[test]
fn the_first_answer_survives_three_failed_sweeps_and_a_restart() {
    let mut night = Night::resume(Progress::default());
    night.until(|_, t| t.bell.learned);
    let first = night.world.progress;
    assert_eq!(
        (first.place, first.lesson, first.wins),
        (Place::Square, Lesson::Sweep, 0)
    );

    // Deliberately stand in the arc, including after the Ox has backed up.
    let mut hits = vec![];
    for _ in 0..120 * 45 {
        let Some(ox) = night.world.ox.as_ref() else {
            break;
        };
        let input = match ox.phase {
            Phase::Pivot | Phase::Sweep => night.toward(ox.sweep_point(0.5)),
            _ => Input::default(),
        };
        let t = night.step(input, false);
        if t.bell.hit {
            hits.push(t.moment);
        }
        assert_eq!(night.world.progress, first);
        if night.world.broken() {
            break;
        }
    }
    assert_eq!(
        hits,
        [Some(Moment::Nick), Some(Moment::Nick), Some(Moment::Break)]
    );
    assert!(night.world.broken());
    let mut retry = Night::resume(night.world.progress);
    assert!(
        retry
            .world
            .ox
            .as_ref()
            .is_some_and(|ox| ox.lesson == Lesson::Sweep && ox.phase == Phase::Pivot && !ox.linked)
    );
    retry.until(|_, t| t.bell.complete);
    assert_eq!(retry.world.progress.wins, 1);
}

#[test]
fn three_pier_impacts_after_trust_keep_the_beetle_and_the_nearby_checkpoint() {
    let mut night = Night::resume(Progress::default());
    night.until(|_, t| t.moment == Some(Moment::Trust));
    night.until(|w, _| w.progress.place == Place::Canal);
    let saved = night.world.progress;
    assert!(saved.trusted && !saved.finished && !saved.upstream);
    assert_eq!(saved.groups, [cf_gameplay::flight::Species::Starling; 3]);

    // Keep the same pier in the line of travel, changing only height or
    // approach speed. Walking should stop short and a high slip should pass.
    for climbing in [false, true] {
        let mut control = Night::resume(saved);
        control.walk(vec3(6., 0., 19.));
        for t in 0..120 * 3 {
            let input = Input {
                launch: climbing && t == 0,
                held: climbing,
                lift: f32::from(climbing && t < 62),
                ..control.toward(vec3(6., 0., -4.))
            };
            let tick = control.step(input, false);
            assert_eq!(control.world.mask, 3);
            if tick.moment == Some(Moment::Bridge) {
                assert!(control.saint.pose.feet.y > 4.1);
                break;
            }
        }
        assert_eq!(control.world.river_echo, climbing);
        assert!(control.saint.pose.feet.z.abs() < 2.2);
    }

    for (left, event) in [(2, Moment::Nick), (1, Moment::Nick), (0, Moment::Break)] {
        night.walk(vec3(6., 0., 19.));
        assert_eq!(night.world.hurt, 0.);
        let mut impact = None;
        for _ in 0..120 * 2 {
            let input = Input {
                launch: !night.saint.slipping(),
                held: true,
                ..night.toward(vec3(6., 0., -4.))
            };
            let t = night.step(input, false);
            if t.moment.is_some() {
                impact = t.moment;
                break;
            }
        }
        assert_eq!(impact, Some(event), "at {:?}", night.saint.pose.feet);
        if left == 2 {
            // One long contact must not become three hits when the brief
            // protection after the initial impact expires.
            for _ in 0..120 * 2 {
                night.step(
                    Input {
                        held: true,
                        ..night.toward(vec3(6., 0., -4.))
                    },
                    false,
                );
            }
        }
        assert_eq!(night.world.mask, left);
        assert_eq!(night.world.progress, saved);
    }
    assert!(night.world.broken());
    let mut retry = Night::resume(night.world.progress);
    assert_eq!(retry.world.progress.place, Place::Canal);
    retry.until(|_, t| t.moment == Some(Moment::NewBody));
    assert!(retry.world.progress.finished && retry.world.progress.mixed());
}

#[test]
fn high_route_passes_under_the_arch_and_over_the_bridge_in_both_directions() {
    let mut route = Night::resume(Progress::default());
    route.until(|_, t| t.moment == Some(Moment::Trust));
    let garden = route.world.progress;
    route.until(|w, _| w.progress.place == Place::Canal);
    let canal = route.world.progress;
    route.until(|w, _| w.progress.place == Place::Aviary);
    route.walk(SIDE_GATE - Vec3::Z * 2.);
    let upstream = route.world.progress;
    assert!(upstream.upstream);

    for (saved, destination) in [
        (garden, Place::Canal),
        (canal, Place::Aviary),
        (upstream, Place::Garden),
    ] {
        let mut night = Night::resume(saved);
        let yaw = night.saint.pose.yaw;
        let mut over_bridge = false;
        let mut high_exit = false;
        let exit = if saved.upstream { 25. } else { GATE.z };
        for frame in 0..120 * 4 {
            let input = Input {
                yaw,
                movement: vec2(0., 1.),
                launch: frame == 0,
                held: true,
                lift: f32::from(frame < 39),
                ..Input::default()
            };
            let tick = night.step(input, false);
            let feet = night.saint.pose.feet;
            if tick.moment == Some(Moment::Bridge) {
                assert!(feet.y > 4.1);
                over_bridge = true;
            }
            high_exit |= (feet.z - exit).abs() < 0.5 && feet.y > 4.1;
            if tick.entered {
                break;
            }
        }
        assert!(high_exit, "missed the high exit from {saved:?}");
        assert_eq!(over_bridge, saved.place == Place::Canal);
        assert_eq!(night.world.mask, 3);
        assert_eq!(night.world.progress.place, destination, "from {saved:?}");
    }
}

#[test]
fn releasing_slip_recovers_a_too_high_approach_to_the_east_arch() {
    let mut route = Night::resume(Progress::default());
    route.until(|w, _| w.progress.place == Place::Canal);
    route.until(|w, _| w.progress.place == Place::Aviary);
    let home = route.world.progress;
    let toward_canal = SIDE_GATE - Vec3::Z * 2.;
    // The smaller arch catches a 3.2 m approach. Clearing its roof
    // entirely must not count as passing underneath it either.
    for rise in [31, 96] {
        let mut night = Night::resume(home);
        let mut hit = false;
        for frame in 0..120 * 4 {
            let input = Input {
                launch: frame == 0,
                held: true,
                lift: f32::from(frame < rise),
                ..night.toward(toward_canal)
            };
            let tick = night.step(input, false);
            assert!(!tick.entered);
            hit |= tick.flight.wall.is_some();
        }
        assert_eq!(hit, rise == 31);
        assert!(night.saint.pose.feet.z < SIDE_GATE.z + 1.);
        let entered = (0..120 * 2).any(|_| night.step(night.toward(toward_canal), false).entered);
        assert!(entered);
        assert_eq!(night.world.progress.place, Place::Canal);
        assert!(night.world.progress.upstream);
    }
}

#[test]
fn the_canal_runs_both_ways_even_if_the_saint_leaves_the_garden_early() {
    let mut night = Night::resume(Progress::default());
    night.until(|w, _| w.progress.place == Place::Garden);
    night.walk(GATE - Vec3::Z * 2.);
    assert_eq!(night.world.progress.place, Place::Canal);
    assert!(!night.world.progress.trusted && !night.world.progress.upstream);
    night.until(|_, t| t.moment == Some(Moment::Bridge));
    night.until(|w, _| w.progress.place == Place::Aviary);
    assert!(!night.world.progress.trusted && !night.world.progress.finished);
    night.walk(SIDE_GATE - Vec3::Z * 2.);
    assert_eq!(night.world.progress.place, Place::Canal);
    assert!(night.world.progress.upstream);
    assert!(!night.world.progress.trusted);
    night.until(|_, t| t.moment == Some(Moment::Bridge));
    night.until(|w, _| w.progress.place == Place::Garden);
    assert!(!night.world.progress.trusted && !night.world.progress.upstream);
    night.until(|_, t| t.moment == Some(Moment::Trust));
    assert!(night.world.progress.trusted);
    assert_eq!(night.world.progress.wins, 1);
}

#[test]
fn the_changed_procession_waits_for_an_invitation_then_accepts_a_mixed_rematch() {
    let mut night = Night::resume(Progress::default());
    night.until(|_, t| t.moment == Some(Moment::NewBody));
    night.until(|w, _| w.progress.place == Place::Square);
    let first = night.world.progress;
    assert!(first.finished && first.mixed());
    assert_eq!(first.wins, 1);
    night.walk(REPLAY);
    for _ in 0..60 {
        night.step(Input::default(), false);
        assert!(night.world.ox.is_none());
    }
    assert!(night.world.invitation(night.saint.pose));
    assert_eq!(
        night.step(Input::default(), true).moment,
        Some(Moment::Rematch)
    );
    assert!(
        night
            .world
            .ox
            .as_ref()
            .is_some_and(|ox| ox.lead < 0. && ox.lesson == Lesson::Charge)
    );
    // Quitting an optional rematch still leaves the route open.
    let reload = Night::resume(night.world.progress);
    assert!(reload.world.ox.is_none());
    assert_eq!(reload.world.progress, first);

    let (mut answers, mut shells, mut meetings) = (0, 0, 0);
    for _ in 0..120 * 90 {
        let t = night.follow();
        answers += u32::from(t.bell.learned);
        shells += u32::from(t.shells);
        meetings += u32::from(t.bell.meet);
        if t.bell.complete {
            assert_eq!(t.moment, Some(Moment::JoinParade));
            break;
        }
        assert_eq!(night.world.progress, first);
    }
    assert_eq!((answers, meetings), (2, 1));
    assert!(shells > 0);
    assert_eq!(night.world.progress, Progress { wins: 2, ..first });
    assert!(night.world.ox.is_none());
}

#[test]
fn a_regrip_in_the_last_ticks_of_an_arch_uses_the_first_open_step() -> Result<(), &'static str> {
    let mut route = Night::resume(Progress::default());
    route.until(|_, t| t.moment == Some(Moment::Gap));
    let start = route.world.progress;
    let mut straight = Night::resume(start);
    let fly = Input {
        movement: vec2(0., 1.),
        held: true,
        ..Input::default()
    };
    let press = Input {
        launch: true,
        ..fly
    };
    let crossing = (0..600)
        .find(|&t| {
            straight
                .step(if t == 0 { press } else { fly }, false)
                .entered
        })
        .ok_or("did not reach the arch")?;
    // A release or an early landing on the first controllable tick
    // must not play a split that is no longer being held.
    for stop in [Input::default(), Input { land: true, ..fly }] {
        let mut world = straight.world.clone();
        let mut saint = straight.saint.clone();
        assert!(!world.step(&mut saint, stop, false).flight.split);
        assert!(!saint.slipping());
    }
    // A second press usually waits behind the first ten ticks of recall.
    // A gate can finish before that wait is over.
    let regrip = |gap: usize, land: bool| {
        let mut night = Night::resume(start);
        let press_again = crossing - gap;
        for t in 0..=crossing {
            let input = if t == 0 || t == press_again {
                press
            } else if t + 1 == press_again {
                Input::default()
            } else {
                Input {
                    land: land && t + 1 == crossing,
                    ..fly
                }
            };
            assert_eq!(night.step(input, false).entered, t == crossing);
        }
        assert_eq!(night.world.progress.place, Place::Square);
        let split = night.step(fly, false).flight.split;
        assert_eq!(split, night.saint.slipping());
        split
    };
    for gap in 0..=10 {
        assert!(regrip(gap, false), "pressed {gap} ticks before arrival");
    }
    assert!(!regrip(5, true), "landing should cancel a queued launch");
    Ok(())
}

#[test]
fn a_held_slip_can_leave_the_bow_but_a_release_or_landing_cancels_it() {
    let mut route = Night::resume(Progress::default());
    route.until(|_, t| t.bell.bow);
    let held = Input {
        held: true,
        ..Input::default()
    };
    let land = Input { land: true, ..held };
    for (during, after, resume) in [
        (held, held, true),
        (held, Input::default(), false),
        (held, land, false),
        (land, held, false),
    ] {
        let mut world = route.world.clone();
        let mut saint = route.saint.clone();
        for t in 0..480 {
            let input = match t {
                0 => Input {
                    launch: true,
                    ..held
                },
                72 => during,
                _ => held,
            };
            let tick = world.step(&mut saint, input, false);
            assert!(!tick.flight.split && !tick.flight.recall);
            if tick.bell.complete {
                break;
            }
        }
        assert!(world.progress.opened());
        assert_eq!(world.step(&mut saint, after, false).flight.split, resume);
        assert_eq!(saint.slipping(), resume);
    }
}

#[test]
fn returning_to_the_aviary_restores_a_chipped_mask_while_other_arches_keep_it() {
    let canal = Progress {
        place: Place::Canal,
        fitted: true,
        through: true,
        wins: 1,
        lesson: Lesson::Final,
        trusted: true,
        ..Progress::default()
    };
    for (dest, goal, expected_mask) in [
        (Place::Garden, vec3(0., 0., 27.), 2),
        (Place::Aviary, GATE - Vec3::Z * 2., 3),
    ] {
        let mut night = Night::resume(canal);
        night.walk(vec3(6., 0., 19.));
        // Take one nick on the stone pier.
        let mut nicked = false;
        for _ in 0..120 * 2 {
            let input = Input {
                launch: !night.saint.slipping(),
                held: true,
                ..night.toward(vec3(6., 0., -4.))
            };
            if night.step(input, false).moment == Some(Moment::Nick) {
                nicked = true;
                break;
            }
        }
        assert!(nicked && night.world.mask == 2);
        // Move clear of the pier, then exit through the chosen arch.
        night.walk(vec3(0., 0., 10.));
        night.walk(goal);
        assert_eq!(night.world.progress.place, dest);
        assert_eq!(night.world.mask, expected_mask);
    }
}

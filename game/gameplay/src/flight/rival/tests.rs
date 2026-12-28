use super::{rehearsal::Pilot, *};
use crate::flight::{CEILING, HALF_DEPTH, HALF_WIDTH, Input};
use glam::{Vec2, vec3};

mod hand;

const MIXED: [Species; 3] = [Species::Beetle, Species::Spider, Species::Starling];

/// East along the south of the court, clear of the bridge and the terraces.
const EAST: f32 = -std::f32::consts::FRAC_PI_2;

#[derive(Clone)]
struct Bout {
    game: Flight,
    rival: Rival,
    hits: usize,
    catches: usize,
}

impl Bout {
    fn new(groups: [Species; 3], lights: u8) -> Self {
        Self::from(vec3(-21., 0., 25.), EAST, groups, lights)
    }

    fn from(feet: Vec3, yaw: f32, groups: [Species; 3], lights: u8) -> Self {
        let mut game = Flight::at(feet, yaw, Court::default());
        game.groups = groups;
        let mut rival = Rival::new(&game);
        rival.lights = lights;
        if lights == 2 {
            rival.cross();
        }
        Self {
            game,
            rival,
            hits: 0,
            catches: 0,
        }
    }

    /// The light costs far more than the rules. Leave it out of a search.
    fn blind(mut self) -> Self {
        self.rival.blind = true;
        self
    }

    /// Which side it would rather have. It still avoids a wall.
    fn keeping(mut self, side: f32) -> Self {
        self.rival.wish = side;
        self
    }

    fn step(&mut self, input: Input) -> Feedback {
        let events = self.game.step(input);
        self.rival.feel(Release {
            movement: input.movement,
            yaw: input.yaw,
            turn: 0.,
            coast: input.coast,
        });
        let out = self.rival.step(&self.game, events);
        out.apply_hit(&mut self.game);
        self.hits += usize::from(out.hit);
        self.catches += usize::from(out.caught);
        out
    }

    fn green(&self) -> bool {
        self.rival.gate.is_some_and(|g| g.ready)
    }

    /// Call on the next step and keep the stick where it is.
    fn call(&self, input: Input) -> bool {
        let mut bout = self.clone().blind();
        let before = bout.catches;
        for _ in 0..240 {
            bout.step(Input {
                held: false,
                launch: false,
                feint: false,
                ..input
            });
        }
        bout.catches > before
    }
}

fn fly(tick: u16, call: u16) -> Input {
    Input {
        yaw: EAST,
        movement: Vec2::Y,
        launch: tick == 0,
        held: tick < call,
        ..Input::default()
    }
}

/// Send at `20`, fly past the light and curve by `turn` radians.
fn curve(tick: u16, call: u16, turn: f32) -> Input {
    Input {
        yaw: EAST + turn * ease((f32::from(tick) - 85.) / 40.),
        feint: tick == 20,
        ..fly(tick, call)
    }
}

fn flocks() -> [[Species; 3]; 4] {
    let [a, b, c] = Species::ALL.map(|s| [s; 3]);
    [a, b, c, MIXED]
}

#[test]
fn every_flock_wins_each_exchange_with_ordinary_controls() {
    for groups in flocks() {
        let mut bout = Bout::new(groups, 0);
        let mut pilot = Pilot::new(60);
        let mut lit = Vec::new();
        for _ in 0..6000 {
            let input = pilot.input(&bout.rival, &bout.game);
            let out = bout.step(input);
            if out.caught {
                lit.push(bout.rival.lights);
            }
            if out.done {
                break;
            }
        }
        assert_eq!(lit, [1, 2, 3], "{groups:?}");
        assert_eq!((bout.rival.act, bout.hits), (Act::Done, 0), "{groups:?}");
        assert!(bout.game.grounded() && bout.game.home() == 3);
    }
}

/// Steps on which the light was green, and the first of them.
fn shine(bout: &Bout, input: impl Fn(u16) -> Input) -> (Vec<u16>, Vec<Bout>) {
    let mut bout = bout.clone();
    let (mut steps, mut states) = (Vec::new(), Vec::new());
    for t in 0..420 {
        bout.step(input(t));
        if bout.green() {
            steps.push(t);
            states.push(bout.clone());
        }
    }
    (steps, states)
}

#[test]
fn the_light_leaves_time_to_see_it_and_call() {
    // Straight on, then every sensible turn from 46 to 74 degrees.
    for (lights, turn, least) in [
        (0, 0., 0.8),
        (1, 0.8, 0.6),
        (1, 0.95, 0.6),
        (1, 1.15, 0.6),
        (1, 1.3, 0.6),
    ] {
        for species in Species::ALL {
            let start = Bout::new([species; 3], lights).keeping(-1.);
            let input = |t| curve(t, u16::MAX, turn);
            let (steps, states) = shine(&start, input);
            // Only the first shine counts, from the change until it goes out.
            let first = steps[0];
            let run = (0..steps.len())
                .take_while(|&i| usize::from(steps[i] - first) == i)
                .count();
            let span = run as f32 * DT;
            assert!(
                span >= least,
                "{species:?} has {span} s in exchange {lights}, turned {turn}"
            );
            // The first and the last step of green both catch.
            for i in (0..run).step_by(9).chain([run - 1]) {
                assert!(states[i].call(input(steps[i] + 1)), "{species:?} at {i}");
            }
            let early = (0..first - 24).step_by(8).all(|call| {
                let mut bout = start.clone().blind();
                (0..420).for_each(|t| {
                    bout.step(curve(t, call, turn));
                });
                bout.catches == 0
            });
            assert!(early, "{species:?} catches long before the light");
        }
    }
}

#[test]
fn green_always_means_a_call_now_will_catch() {
    let mut seen = [0; 3];
    for groups in flocks() {
        for rest in [5, 23] {
            let mut bout = Bout::new(groups, 0);
            let mut pilot = Pilot::new(rest);
            pilot.react = beats(1.1);
            for _ in 0..6000 {
                let input = pilot.input(&bout.rival, &bout.game);
                if bout.green() {
                    let exchange = usize::from(bout.rival.lights);
                    seen[exchange] += 1;
                    let still = Input {
                        yaw: input.yaw,
                        ..Input::default()
                    };
                    for stick in [input, still] {
                        assert!(bout.call(stick), "{groups:?} in exchange {exchange}");
                    }
                }
                if bout.step(input).done {
                    break;
                }
            }
            assert_eq!(bout.catches, 3, "{groups:?}");
        }
    }
    assert!(seen.iter().all(|&n| n > 200), "{seen:?}");
}

// Every lane an open court allows, with the robe on either side.
fn lanes() -> impl Iterator<Item = (Vec3, f32, f32)> {
    [
        (vec3(-21., 0., 25.), EAST),
        (vec3(21., 0., 22.), -EAST),
        (vec3(0., 0., 28.), 0.),
        (vec3(-19., 0., 28.), EAST * 0.6),
    ]
    .into_iter()
    .flat_map(|(at, yaw)| [-1., 1.].map(|side| (at, yaw, side)))
}

#[test]
fn a_straight_line_never_wins_the_second_exchange() {
    for (at, yaw, side) in lanes() {
        for species in Species::ALL {
            let start = Bout::from(at, yaw, [species; 3], 1).keeping(side);
            let mut lit = start.clone();
            // Up to the end of the lane. A line that meets a wall bends.
            let mut end = 0;
            for t in 0..300 {
                lit.step(Input {
                    yaw,
                    feint: t == 20,
                    ..fly(t, u16::MAX)
                });
                assert!(!lit.green(), "{species:?} from {at}, side {side}, at {t}");
                if t < 40 || lit.game.pose.horizontal_speed() > 19. && end + 1 == t {
                    end = t;
                }
            }
            assert!(end > 200, "{at} is no lane, {end}");
            for call in (28..end).step_by(4) {
                let mut bout = start.clone().blind();
                for t in 0..480 {
                    bout.step(Input {
                        yaw,
                        feint: t == 20,
                        ..fly(t, call)
                    });
                    // Sliding along the far wall is a turn.
                    if t > 40 && wrap(bout.game.pose.yaw - yaw).abs() > 0.05 {
                        break;
                    }
                }
                assert_eq!(bout.catches, 0, "{species:?} from {at}, called {call}");
            }
        }
    }
}

#[test]
fn a_turn_away_from_the_robe_never_wins_the_second_exchange() {
    for (at, yaw, side) in lanes() {
        for species in Species::ALL {
            for turn in [0.5, 0.8, 1.15, 1.6, 2.2] {
                for call in (60..360).step_by(12) {
                    let mut bout = Bout::from(at, yaw, [species; 3], 1).keeping(side).blind();
                    bout.step(Input {
                        yaw,
                        ..Input::default()
                    });
                    // It may have taken the open side instead.
                    let side = bout.rival.side;
                    for t in 0..480 {
                        bout.step(Input {
                            yaw: yaw - EAST + curve(t, call, turn * side).yaw,
                            ..curve(t, call, 0.)
                        });
                    }
                    assert_eq!(
                        bout.catches, 0,
                        "{species:?} from {at}, side {side}, turned {turn}, called {call}"
                    );
                }
            }
        }
    }
}

#[test]
fn it_waits_at_the_shoulder_it_will_fly_beside_and_changes_after_a_miss() {
    // North up the middle, with open court on both sides.
    let middle = || Flight::at(vec3(0., 0., 28.), 0., Court::default());
    let mut bout = Bout::from(vec3(0., 0., 28.), 0., [Species::Starling; 3], 1);
    let beside = |bout: &Bout| {
        let p = bout.game.pose;
        (bout.rival.pose.feet - p.feet).dot(p.forward().cross(Vec3::Y))
    };
    for expected in [1., -1.] {
        for _ in 0..240 {
            bout.step(Input::default());
        }
        assert_eq!(bout.rival.side(), Some(expected));
        assert!(beside(&bout) * expected > 2.2, "{}", beside(&bout));
        for t in 0..500 {
            let out = bout.step(Input {
                yaw: 0.,
                feint: t == 20,
                ..fly(t, 150)
            });
            // It is already there when the scout leaves.
            if (20..150).contains(&t) {
                let at = beside(&bout) * expected;
                assert!((2.2..4.2).contains(&at), "{at} m aside at {t}");
            }
            assert!(!out.caught);
        }
        // Back for the next pass.
        bout.game = middle();
        bout.rival.trail = Trail::new(bout.game.pose);
        bout.rival.pose.feet = bout.game.pose.feet + vec3(3., 0., 0.);
    }
}

#[test]
fn it_never_takes_the_side_by_a_wall() {
    for (at, yaw, open) in [
        (vec3(-19., 0., 27.), EAST, -1.),
        (vec3(19., 0., 27.), -EAST, 1.),
        (vec3(-19., 0., -27.), EAST, 1.),
        (vec3(-20., 0., 4.), 0., 1.),
    ] {
        for wish in [-1., 1.] {
            let mut bout = Bout::from(at, yaw, [Species::Starling; 3], 1).keeping(wish);
            for t in 0..60 {
                bout.step(Input {
                    yaw,
                    ..fly(t, u16::MAX)
                });
                assert_eq!(bout.rival.side(), Some(open), "at {at}");
            }
        }
    }
}

// Every scout and call the pattern allows, so a lucky one cannot hide.
fn never_wins(name: &str, lights: u8, pattern: impl Fn(u16, Input) -> Input) {
    for species in [Species::Starling, Species::Beetle, Species::Spider] {
        for send in [16, 34] {
            for call in (send + 8..300).step_by(6) {
                let mut bout = Bout::new([species; 3], lights).blind();
                for t in 0..320 {
                    let input = Input {
                        feint: t == send,
                        ..fly(t, call)
                    };
                    bout.step(pattern(t, input));
                }
                assert_eq!(
                    bout.catches, 0,
                    "{name} with {species:?}, exchange {lights}, sent {send}, called {call}"
                );
            }
        }
        let mut bout = Bout::new([species; 3], lights);
        for t in 0..320 {
            bout.step(pattern(t, fly(t, u16::MAX)));
        }
        assert!(
            bout.hits > 0,
            "{name} is safe in exchange {lights}, {species:?}"
        );
    }
}

#[test]
fn stopping_in_the_air_costs_a_crack_and_never_wins() {
    for lights in [0, 1] {
        // Before the light, on it and just past it.
        for stop in [0, 40, 70, 90, 110, 140] {
            never_wins("hover", lights, |t, i| Input {
                movement: if t < stop { i.movement } else { Vec2::ZERO },
                hover: t >= stop,
                lift: if stop == 0 && t < 30 { 0.6 } else { 0. },
                ..i
            });
        }
    }
}

#[test]
fn a_slow_drift_is_as_dangerous_as_a_stop() {
    for lights in [0, 1] {
        never_wins("drift", lights, |t, i| Input {
            movement: i.movement * if t < 30 { 1. } else { 0.2 },
            hover: t >= 30,
            ..i
        });
    }
}

#[test]
fn a_tight_circle_costs_a_crack_and_never_wins() {
    for lights in [0, 1] {
        for period in [0.35, 0.5, 0.65] {
            for side in [-1., 1.] {
                never_wins("circle", lights, |t, i| Input {
                    yaw: EAST
                        + side * f32::from(t.saturating_sub(24)) * DT / period
                            * std::f32::consts::TAU,
                    ..i
                });
            }
        }
    }
}

#[test]
fn doubling_back_meets_the_robe_and_never_wins() {
    for lights in [0, 1] {
        // Turn before the robe has reached the scout.
        for turn in [30, 44] {
            never_wins("double back", lights, |t, i| Input {
                yaw: if t < turn { EAST } else { -EAST },
                ..i
            });
        }
    }
}

#[test]
fn standing_still_is_safe_and_wins_nothing() {
    for lights in [0, 1, 2] {
        let mut bout = Bout::new([Species::Starling; 3], lights);
        // Walk right up to it first. It steps back from the Saint.
        for t in 0..2400 {
            let way = bout.rival.pose.feet - bout.game.pose.feet;
            bout.step(Input {
                yaw: (-way.x).atan2(-way.z),
                movement: Vec2::Y * f32::from(u8::from(t < 240)),
                ..Input::default()
            });
        }
        assert_eq!((bout.hits, bout.catches), (0, 0));
        let gap = bout.rival.pose.feet.distance(bout.game.pose.feet);
        assert!(lights == 2 || gap > 2.4, "it stands {gap} m away");
        assert_eq!(bout.rival.cracks, CRACKS);
    }
}

/// Play the third exchange up to the moment the robe rests, open.
fn rested(groups: [Species; 3]) -> Bout {
    let mut bout = Bout::new(groups, 2);
    let mut pilot = Pilot::new(10);
    for _ in 0..3600 {
        if bout.rival.act != Act::Open {
            let input = pilot.input(&bout.rival, &bout.game);
            bout.step(input);
        }
    }
    assert_eq!((bout.rival.act, bout.hits), (Act::Open, 0), "{groups:?}");
    bout
}

fn toward(bout: &Bout, at: Vec3) -> f32 {
    let way = at - bout.game.pose.feet;
    (-way.x).atan2(-way.z)
}

#[test]
fn hovering_through_the_third_exchange_never_wins() {
    let (mut left, mut catches) = (0, 0);
    for call in (30..420).step_by(39) {
        let mut bout = Bout::new([Species::Starling; 3], 2);
        let mut pilot = Pilot::new(10);
        for _ in 0..4800 {
            // Walk up to it like anyone, then only hang in the air.
            let walk = pilot.input(&bout.rival, &bout.game);
            let age = bout.rival.age;
            let input = match bout.rival.act {
                Act::Fly | Act::Open => Input {
                    yaw: toward(&bout, bout.rival.pose.feet),
                    movement: Vec2::ZERO,
                    hover: true,
                    lift: if age < 20 { 0.5 } else { 0. },
                    feint: age % 120 == 60,
                    ..fly(age, call)
                },
                _ => walk,
            };
            let out = bout.step(input);
            left += usize::from(out.left);
            assert_ne!(bout.rival.act, Act::Open, "it rested for a bystander");
        }
        catches += bout.catches;
    }
    assert!(left > 20, "it only landed {left} times");
    assert_eq!(catches, 0);
}

/// Run ahead to where it will land, go up on the spot beside it and send a
/// bird off by `turn`. Says whether it rested and whether it was caught.
fn wait_at_the_landing(leg: usize, turn: f32, earned: bool) -> [bool; 2] {
    let mut bout = Bout::new([Species::Starling; 3], 2).blind();
    bout.rival.leg = leg;
    let mark = MARKS[(leg + 1) % MARKS.len()];
    let on = (mark - lead::path(leg, 0.95)).with_y(0.).normalize();
    // Near enough for any bird coming home to brush past the robe, and just
    // out of reach of its own body and bird.
    let spot = mark + on.cross(Vec3::Y) * 1.5;
    let mut pilot = Pilot::new(10);
    let (mut air, mut rested, mut caught) = (0_u16, false, false);
    for _ in 0..3000 {
        let r = &bout.rival;
        let beat = r.since() + if r.act == Act::Open { 4. } else { 0. };
        let gap = (spot - bout.game.pose.feet).with_y(0.).length();
        let input = match r.act {
            Act::Steps | Act::Fly | Act::Open => {
                let up = r.act != Act::Steps && beat > 3.8;
                Input {
                    yaw: if air > 0 {
                        toward(&bout, r.pose.feet) + turn
                    } else {
                        toward(&bout, spot)
                    },
                    movement: Vec2::Y * f32::from(u8::from(!up)) * (gap * 2.).min(1.),
                    hover: up,
                    launch: up && air == 0 && !rested,
                    held: up && air < 80,
                    // After it has landed, so the robe stands where it aims.
                    feint: r.act != Act::Fly && air > 0,
                    ..Input::default()
                }
            }
            _ if caught || rested => break,
            _ => pilot.input(&bout.rival, &bout.game),
        };
        if bout.rival.act == Act::Fly && beat > 3.8 {
            assert!(gap < 0.6, "still {gap} m from its landing on line {leg}");
        }
        let out = bout.step(input);
        if earned && bout.rival.act == Act::Fly {
            bout.rival.chased = beats(3.);
        }
        assert!(!out.hit, "hit beside its landing on line {leg}");
        air = if bout.game.slipping() { air + 1 } else { 0 };
        caught |= out.caught;
        rested |= bout.rival.act == Act::Open;
        if out.left {
            break;
        }
    }
    [rested, caught]
}

#[test]
fn waiting_at_its_next_landing_never_wins() {
    let mut across = 0;
    for leg in 0..MARKS.len() {
        for turn in 0_u8..8 {
            let aim = f32::from(turn) * std::f32::consts::FRAC_PI_4;
            // Nobody flew after it, so it goes straight on.
            assert_eq!(
                wait_at_the_landing(leg, aim, false),
                [false; 2],
                "{leg} {turn}"
            );
            // Even if it were earned, a bird sent aside or away wins nothing.
            let [rested, caught] = wait_at_the_landing(leg, aim, true);
            assert!(rested, "it never rested on line {leg}");
            across += usize::from(caught && turn == 0);
            assert!(
                !caught || !(2..7).contains(&turn),
                "caught from {leg}, aimed {turn}"
            );
        }
    }
    assert!(across > 2, "sent straight over it {across} times");
}

#[test]
fn a_bird_has_to_come_home_through_the_resting_robe() {
    let start = rested([Species::Starling; 3]);
    let mut wins = [0; 8];
    for (turn, won) in wins.iter_mut().enumerate() {
        for wait in [2, 12, 40, 80] {
            let mut bout = start.clone().blind();
            let (mut air, mut sent) = (0_u16, 0_u16);
            for _ in 0..beats(5.8) {
                // Walk right up to it, where any bird coming home brushes
                // past, and go up on the spot so that the aim stays true.
                let robe = bout.rival.pose.feet;
                let gap = (bout.game.pose.feet - robe).with_y(0.).length();
                let foot = bout.game.grounded() && bout.game.pose.home == [true; 3];
                let there = air > 0 || foot && gap < 1.6;
                let up = there && foot && bout.game.pose.horizontal_speed() < 0.5;
                let aim = if air > 0 { turn as f32 } else { 0. };
                let go = air > 20 && sent == 0;
                sent += u16::from(go || sent > 0);
                let out = bout.step(Input {
                    yaw: toward(&bout, robe) + aim * std::f32::consts::FRAC_PI_4,
                    movement: if there { Vec2::ZERO } else { Vec2::Y },
                    hover: air > 0,
                    feint: go,
                    launch: up,
                    held: (up || air > 0) && sent < wait,
                    ..Input::default()
                });
                if go {
                    let gap = (bout.game.pose.feet - robe).with_y(0.).length();
                    assert!(gap < CATCH, "sent from {gap} m away");
                }
                air = if (up || air > 0) && bout.game.slipping() {
                    air + 1
                } else {
                    0
                };
                *won += usize::from(out.caught);
            }
            assert!(sent > 0, "never sent one, aiming {turn}");
        }
    }
    // Only one sent across it, and never one sent aside or away.
    assert!(wins[0] >= 2, "{wins:?}");
    assert_eq!(wins[2..7], [0; 5], "{wins:?}");
}

#[test]
fn a_saint_hit_on_the_line_earns_no_opening() {
    let mut bout = Bout::new([Species::Starling; 3], 2);
    let mut pilot = Pilot::film();
    let mut rested = Vec::new();
    for _ in 0..4800 {
        let input = pilot.input(&bout.rival, &bout.game);
        let out = bout.step(input);
        if out.landed {
            rested.push(bout.rival.act == Act::Open);
        }
        if out.done {
            break;
        }
    }
    assert_eq!((bout.hits, bout.catches), (1, 1));
    assert_eq!(rested, [false, true]);
}

#[test]
fn groups_that_only_trail_the_cloak_cannot_catch_it() {
    for lights in [0, 1] {
        for groups in flocks() {
            for call in (30..260).step_by(3) {
                let mut bout = Bout::new(groups, lights);
                for t in 0..400 {
                    bout.step(fly(t, call));
                }
                assert_eq!(bout.catches, 0, "{groups:?} called at {call}");
            }
        }
    }
    // Fly over the resting robe, so that both of them come home through it.
    for groups in flocks() {
        let start = rested(groups);
        let mut through = 0;
        for call in (20..200).step_by(6) {
            let mut bout = start.clone().blind();
            let (mut air, mut yaw) = (0_u16, 0.);
            for _ in 0..beats(5.8) {
                let robe = bout.rival.pose.center();
                if bout.game.pose.feet.distance(bout.rival.pose.feet) > 2. && air < 40 {
                    yaw = toward(&bout, robe);
                }
                bout.step(Input {
                    yaw,
                    movement: Vec2::Y,
                    launch: air == 0 && bout.game.pose.home == [true; 3],
                    held: air < call,
                    ..Input::default()
                });
                air = if bout.game.slipping() { air + 1 } else { 0 };
                through += (0..3)
                    .filter(|&i| {
                        let (a, b) = (bout.game.previous.flock[i], bout.game.pose.flock[i]);
                        bout.game.homing(i) && sweep(a - robe, b - robe, CATCH)
                    })
                    .count();
            }
            assert_eq!(bout.catches, 0, "{groups:?} called at {call}");
        }
        assert!(through > 0, "no group came near the resting robe");
    }
}

#[test]
fn the_robe_is_the_saint_a_beat_and_a_quarter_ago_and_then_one_beat_and_beside() {
    for (lights, share, aside) in [(0, 1.25, 0.), (1, 1., WING)] {
        let mut bout = Bout::new([Species::Starling; 3], lights).blind();
        let mut path = Vec::new();
        for t in 0..135 {
            bout.step(Input {
                yaw: EAST
                    + if lights == 0 {
                        0.4 * (f32::from(t) * 0.05).sin()
                    } else {
                        0.
                    },
                ..fly(t, u16::MAX)
            });
            path.push(bout.game.pose.feet);
            let ago = share * BEAT * HZ;
            if f32::from(t) > ago * 1.2 + 30. {
                let (whole, part) = (ago as usize, ago.fract());
                let last = usize::from(t) - whole;
                let expected = path[last].lerp(path[last - 1], part);
                let gap = bout.rival.pose.feet.distance(expected);
                assert!((gap - aside).abs() < 0.05, "{gap} m at tick {t}");
            }
        }
    }
}

#[test]
fn a_lost_exchange_restarts_with_its_lights() {
    for lights in [0, 1, 2] {
        let mut bout = Bout::new([Species::Starling; 3], lights);
        let mut pilot = Pilot::new(30);
        let mut broken = 0;
        for t in 0..9000_u16 {
            let gap = bout.rival.pose.feet - bout.game.pose.feet;
            let input = if lights < 2 {
                Input {
                    movement: Vec2::ZERO,
                    hover: true,
                    ..fly(t % 200, 180)
                }
            } else if bout.rival.act == Act::Fly {
                // Straight at the robe, all the way down its line.
                Input {
                    yaw: (-gap.x).atan2(-gap.z),
                    ..fly(bout.rival.age.saturating_sub(40), u16::MAX)
                }
            } else {
                let walk = pilot.input(&bout.rival, &bout.game);
                Input {
                    held: false,
                    launch: false,
                    ..walk
                }
            };
            let out = bout.step(input);
            if out.broken {
                broken += 1;
                assert_eq!(bout.hits, 3 * broken);
                assert_eq!((bout.rival.lights, bout.rival.cracks), (lights, CRACKS));
            }
        }
        assert!(broken > 0, "exchange {lights} never broke the mask");
        assert_eq!(bout.catches, 0);
    }
}

#[test]
fn nothing_hurts_in_the_pause_after_a_catch() {
    let mut bout = Bout::new([Species::Starling; 3], 0);
    let mut pilot = Pilot::new(10);
    for _ in 0..1200 {
        if bout.catches == 0 {
            let input = pilot.input(&bout.rival, &bout.game);
            bout.step(input);
        }
    }
    assert_eq!(bout.rival.act, Act::Caught);
    for t in 0..beats(3.) - 1 {
        // Launch straight back through the robe.
        let way = bout.rival.pose.feet - bout.game.pose.feet;
        bout.step(Input {
            yaw: (-way.x).atan2(-way.z),
            ..fly(t % 90, 60)
        });
        assert_eq!((bout.hits, bout.rival.act), (0, Act::Caught));
    }
}

/// Stand on the marked line, follow it or step off it when the bird is called.
fn lead_out(aside: f32, open: bool) -> Bout {
    let mut bout = Bout::new([Species::Starling; 3], 2);
    let mut pilot = Pilot::new(30);
    for _ in 0..2400 {
        if bout.rival.act != Act::Fly {
            let input = pilot.input(&bout.rival, &bout.game);
            bout.step(input);
        }
    }
    for t in 0..beats(4.6) {
        let r = &bout.rival;
        let way = r.pose.forward();
        let side = way.cross(Vec3::Y);
        let called = r.danger().is_some();
        let goal = r.pose.feet - way * 3.4 + side * if called { aside } else { 0. };
        let gap = goal - bout.game.pose.feet;
        bout.step(Input {
            yaw: (-gap.x).atan2(-gap.z),
            movement: if gap.with_y(0.).length() > 0.6 {
                Vec2::Y
            } else {
                Vec2::ZERO
            },
            launch: open && t == 60,
            held: open,
            hover: true,
            ..Input::default()
        });
    }
    bout
}

#[test]
fn the_robes_own_bird_hurts_an_open_mask_left_on_the_line() {
    assert_eq!(lead_out(0., true).hits, 1);
    assert_eq!(lead_out(6., true).hits, 0, "off the line is safe");
    assert_eq!(lead_out(0., false).hits, 0, "a closed cloak is safe");
}

#[test]
fn a_closed_cloak_standing_on_the_line_is_safe() {
    let mut bout = Bout::new([Species::Starling; 3], 2);
    bout.rival.leg = 0;
    bout.rival.pose.feet = MARKS[0];
    bout.rival.enter(Act::Steps);
    // The robe and then its bird both pass straight through this spot.
    bout.game = Flight::at(lead::path(0, 0.7).with_y(0.), 0., Court::default());
    let mut nearest = [f32::MAX; 2];
    for _ in 0..beats(7.) {
        bout.step(Input::default());
        let mask = bout.game.pose.center();
        let bird = bout
            .rival
            .bird
            .filter(|b| b.homing)
            .map_or(MARKS[0], |b| b.at);
        for (least, at) in nearest.iter_mut().zip([bout.rival.pose.center(), bird]) {
            *least = least.min(at.distance(mask));
        }
    }
    assert!(nearest.iter().all(|&d| d < TOUCH), "passed at {nearest:?}");
    assert_eq!(bout.hits, 0);
}

#[test]
fn bats_do_not_teach_the_robes_own_bird_to_wait() {
    let turns = |bats| {
        let mut bout = Bout::new([Species::Starling; 3], 2);
        bout.game.rehearse_bats([false, false, bats]);
        bout.rival.leg = 0;
        bout.rival.pose.feet = MARKS[0];
        bout.rival.enter(Act::Steps);
        // The step its bird turns for home, and the step it is back.
        let mut seen = [None; 2];
        for t in 0..beats(8.) {
            bout.step(Input::default());
            let homing = bout.rival.bird.is_some_and(|b| b.homing);
            if homing {
                seen[0].get_or_insert(t);
            } else if seen[0].is_some() {
                seen[1].get_or_insert(t);
            }
        }
        assert!(seen.iter().all(Option::is_some), "{seen:?}");
        seen
    };
    assert_eq!(turns(true), turns(false));
}

#[test]
fn an_answer_that_wins_one_line_misses_the_others() {
    let mark = |leg: usize| {
        let mut bout = Bout::new([Species::Starling; 3], 2);
        bout.rival.leg = leg;
        bout.rival.enter(Act::Ready);
        bout.rival.pose.feet = MARKS[leg];
        let way = (lead::path(leg, 0.1) - MARKS[leg]).with_y(0.).normalize();
        let yaw = (-way.x).atan2(-way.z);
        // The same steps behind the robe, facing the same way along it.
        bout.game = Flight::at(MARKS[leg] - way * 6., yaw, Court::default());
        bout.rival.trail = Trail::new(bout.game.pose);
        (bout, yaw)
    };
    for winner in 0..MARKS.len() {
        let (mut bout, yaw) = mark(winner);
        let mut pilot = Pilot::new(0);
        let mut tape = Vec::new();
        for _ in 0..beats(12.) {
            let mut input = pilot.input(&bout.rival, &bout.game);
            bout.step(input);
            input.yaw -= yaw;
            tape.push(input);
        }
        assert_eq!(bout.catches, 1, "line {winner}");
        for other in 0..MARKS.len() {
            let (mut bout, yaw) = mark(other);
            for &input in &tape {
                bout.step(Input {
                    yaw: input.yaw + yaw,
                    ..input
                });
            }
            let expected = usize::from(other == winner);
            assert_eq!(bout.catches, expected, "line {winner} replayed on {other}");
        }
    }
}

// A fixed, busy player: every control, in a pattern with no clock.
fn restless(seed: u32, t: u32) -> Input {
    let roll = |salt: u32, every: u32| {
        let mut x = (seed ^ salt).wrapping_mul(0x9e37_79b9) ^ (t / every).wrapping_mul(0x85eb_ca6b);
        x ^= x >> 15;
        x = x.wrapping_mul(0x2c1b_3c6d);
        x ^ (x >> 13)
    };
    let part = |salt, every| f32::from(roll(salt, every) as u16) / 65535. * 2. - 1.;
    Input {
        movement: Vec2::new(part(1, 40), part(2, 55) + 0.6).clamp_length_max(1.),
        yaw: part(3, 70) * 3.1,
        lift: part(4, 35),
        launch: roll(5, 1).is_multiple_of(60),
        held: !roll(6, 45).is_multiple_of(4),
        feint: roll(7, 1).is_multiple_of(50),
        jump: roll(8, 1).is_multiple_of(90),
        land: roll(9, 1).is_multiple_of(240),
        hover: roll(10, 80).is_multiple_of(3),
        ..Input::default()
    }
}

#[test]
fn the_robe_repeats_exactly_and_never_jumps_or_leaves_the_court() {
    let finite = |p: Pose| {
        p.feet.is_finite()
            && p.velocity.is_finite()
            && [p.yaw, p.pitch, p.bank, p.stride, p.scatter, p.airborne]
                .iter()
                .all(|v| v.is_finite())
    };
    let mut acts = Vec::new();
    for seed in 0..12 {
        for lights in [0, 1, 2] {
            let play = |acts: &mut Vec<Act>| {
                let mut bout = Bout::new(flocks()[seed as usize % 4], lights);
                let mut pilot = Pilot::new(8);
                let mut path = Vec::new();
                let mut turns = Vec::new();
                for t in 0..3000_u32 {
                    // Alternate a chase with noise so every act is reached.
                    let input = if (t / 500 + seed).is_multiple_of(3) {
                        restless(seed, t)
                    } else {
                        pilot.input(&bout.rival, &bout.game)
                    };
                    let was = bout.rival.pose;
                    let own = bout.game.pose.yaw;
                    bout.step(input);
                    turns.push(wrap(bout.game.pose.yaw - own).abs());
                    let p = bout.rival.pose;
                    let step = p.feet.distance(was.feet);
                    assert!(finite(p), "seed {seed} tick {t}");
                    assert!(
                        step < STRIDE + 0.01,
                        "{step} m at {t}, seed {seed}, {:?}",
                        bout.rival.act
                    );
                    // It repeats the Saint's own turns, at most twice as fast.
                    let turn = wrap(p.yaw - was.yaw).abs();
                    let own = turns.iter().rev().take(70).fold(0_f32, |a, &b| a.max(b));
                    assert!(turn < 0.38 + 2. * own, "{turn} at {t}, seed {seed}");
                    assert!(
                        (p.scatter - was.scatter).abs() < 0.4,
                        "cloak {} to {} at {t}, seed {seed}, {:?} age {}",
                        was.scatter,
                        p.scatter,
                        bout.rival.act,
                        bout.rival.age
                    );
                    assert!(
                        p.feet.x.abs() <= HALF_WIDTH
                            && p.feet.z.abs() <= HALF_DEPTH
                            && (0. ..=CEILING).contains(&p.feet.y)
                    );
                    if let Some(bird) = bout.rival.bird {
                        assert!(bird.at.is_finite() && bird.at.distance(bird.previous) < 0.5);
                    }
                    if !acts.contains(&bout.rival.act) {
                        acts.push(bout.rival.act);
                    }
                    path.push((p, bout.rival.lights, bout.rival.cracks));
                }
                path
            };
            assert_eq!(play(&mut acts), play(&mut Vec::new()));
        }
    }
    assert_eq!(acts.len(), 12, "reached {acts:?}");
}

#[test]
fn the_exercise_only_reads_the_flight() {
    let mut bout = Bout::new(MIXED, 0);
    let mut alone = bout.game.clone();
    for t in 0..300 {
        let input = Input {
            feint: t == 20,
            ..fly(t, 140)
        };
        alone.step(input);
        let out = bout.step(input);
        assert!(!out.hit);
        assert_eq!(bout.game.pose, alone.pose);
    }
}

#[test]
fn bats_green_and_actual_catches_on_the_same_line() {
    let mut opens = [0; 2];
    for bats in [false, true] {
        let mut bout = Bout::new([Species::Starling; 3], 0);
        bout.game.rehearse_bats([false, false, bats]);
        let mut green = Vec::new();
        let mut hits = Vec::new();
        for t in 0..360 {
            let input = curve(t, 400, 0.);
            bout.step(input);
            if bout.rival.gate.is_some_and(|g| g.passed()) {
                if bout.call(input) {
                    hits.push(t + 1);
                }
                if bout.green() {
                    green.push(t + 1);
                }
            }
        }
        for window in [&hits, &green] {
            assert!(window.windows(2).all(|w| w[1] == w[0] + 1), "{window:?}");
        }
        assert_eq!(hits.contains(&152), bats);
        assert_eq!(green.contains(&152), bats);
        assert_eq!(green.first(), hits.first());
        assert!(green.iter().all(|t| hits.contains(t)));
        opens[usize::from(bats)] = hits[0];
    }
    // The robe flies on while the scout hangs, so the wait buys an earlier
    // call and not only a later catch.
    assert!(opens[1] + seconds(0.2) <= opens[0], "{opens:?}");
}

#[test]
fn bats_scout_catches_on_green_in_all_three_exchanges() {
    let mut bout = Bout::new([Species::Starling; 3], 0);
    bout.game.rehearse_bats([false, false, true]);
    let mut pilot = Pilot::new(60);
    let mut seen = [false; 3];
    for _ in 0..6000 {
        let input = pilot.input(&bout.rival, &bout.game);
        if bout.green() {
            let exchange = usize::from(bout.rival.lights);
            if !seen[exchange] || !input.held {
                assert!(bout.call(input), "exchange {exchange}");
                seen[exchange] = true;
            }
        }
        if bout.step(input).done {
            break;
        }
    }
    assert_eq!(seen, [true; 3]);
    assert_eq!((bout.rival.act, bout.catches, bout.hits), (Act::Done, 3, 0));
}

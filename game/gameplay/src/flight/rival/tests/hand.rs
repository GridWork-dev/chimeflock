//! A person at the controls, not the rehearsal. They take off the moment the
//! game says so, stop where they should not and turn past the furniture.
use super::*;
use crate::flight::{BODY, Kind, RADIUS};

/// Fly along `yaw` with a scout ahead and call on `call`, then wait on foot
/// until every bird is home. That is when the game says launch again.
fn invited(mut bout: Bout, yaw: f32, call: u16) -> Option<Bout> {
    for t in 0..600 {
        bout.step(Input {
            yaw,
            feint: t == 20,
            // Stop a step short of the wall, as the wall does.
            movement: Vec2::Y,
            ..fly(t, call)
        });
        if t > call && bout.game.home() == 3 && !bout.game.slipping() {
            return Some(bout);
        }
    }
    None
}

#[test]
fn a_launch_the_moment_it_is_offered_is_never_met_head_on() {
    let mut worst = Vec::new();
    for groups in flocks() {
        for lights in [0, 1] {
            for (x, yaw) in [(-21., EAST), (21., -EAST)] {
                for call in (60..230).step_by(10) {
                    let start = Bout::from(vec3(x, 0., 25.), yaw, groups, lights).blind();
                    let Some(ready) = invited(start, yaw, call) else {
                        continue;
                    };
                    for back in [yaw + std::f32::consts::PI, yaw, yaw + 1.4, yaw - 1.4] {
                        let mut bout = ready.clone();
                        for t in 0..60 {
                            let out = bout.step(Input {
                                yaw: back,
                                ..fly(t, 400)
                            });
                            if out.hit {
                                worst.push((lights, call, back, t));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        worst.is_empty(),
        "{} hits, {:?}",
        worst.len(),
        &worst[..worst.len().min(6)]
    );
}

#[test]
fn a_late_bite_from_its_bird_takes_the_opening_away() {
    let mut late = 0;
    for (leg, groups) in (0..4).flat_map(|leg| flocks().map(|g| (leg, g))) {
        for back in (60_u8..80).map(|n| f32::from(n) * 0.05) {
            for behind in [0., 0.6, 1.2] {
                let mut bout = Bout::new(groups, 2).blind();
                bout.rival.leg = leg;
                let mut pilot = Pilot::new(10);
                let mut bitten = false;
                for _ in 0..1600 {
                    let r = &bout.rival;
                    let after = matches!(r.act, Act::Fly | Act::Open) && bout.game.slipping();
                    let input = if after && !bitten {
                        // Fly after it, step off the line and cut in where it
                        // lands, a moment before its bird is home.
                        let beat = r.since() + if r.act == Act::Open { 4. } else { 0. };
                        let mark = MARKS[(leg + 1) % MARKS.len()];
                        let on = (mark - lead::path(leg, 0.95)).with_y(0.).normalize();
                        let goal = if beat < 2.2 {
                            r.pose.feet - r.pose.forward() * 3.
                        } else if beat < back {
                            mark + on.cross(Vec3::Y) * 4.
                        } else {
                            mark - on * behind
                        };
                        let d = (goal - bout.game.pose.feet).with_y(0.).length();
                        Input {
                            yaw: toward(&bout, goal),
                            movement: Vec2::Y * (d * 1.5).min(1.),
                            held: true,
                            ..Input::default()
                        }
                    } else {
                        pilot.input(&bout.rival, &bout.game)
                    };
                    let was = bout.rival.act;
                    let out = bout.step(input);
                    if out.hit && (was == Act::Open || out.landed) {
                        late += 1;
                        assert_ne!(bout.rival.act, Act::Open, "line {leg}, back at {back}");
                    }
                    bitten |= out.hit;
                }
            }
        }
    }
    assert!(late > 0, "nothing was ever bitten that late");
}

#[test]
#[ignore = "prints the cost of a step in release"]
fn cost() {
    // The least of a few runs is the work itself, without the machine's noise.
    fn took(bout: &Bout, events: Events) -> f64 {
        (0..9)
            .map(|_| {
                let mut rival = bout.rival.clone();
                let from = std::time::Instant::now();
                std::hint::black_box(rival.step(&bout.game, events));
                from.elapsed().as_secs_f64() * 1e6
            })
            .fold(f64::MAX, f64::min)
    }
    for groups in flocks() {
        let mut worst = [0_f64; 3];
        let mut all = Vec::new();
        for (lights, far) in [(0, 0.), (0, 0.5), (1, 0.8), (1, 1.3), (1, 1.7), (1, 2.2)] {
            for (stick, over, shake) in [
                (Vec2::Y, 40., 0.),
                (Vec2::Y, 25., 0.012),
                (Vec2::new(0.7, 0.7), 40., 0.),
                (Vec2::new(0.7, 0.7), 25., 0.012),
            ] {
                let mouse = Mouse {
                    stick,
                    turn: [85., far, over],
                    shake,
                };
                let mut bout = Bout::new(groups, lights).keeping(-1.);
                for t in 0..330 {
                    let (input, hand) = mouse.hands(t, false);
                    let events = bout.game.step(input);
                    bout.rival.feel(hand);
                    let took = took(&bout, events);
                    let out = bout.rival.step(&bout.game, events);
                    out.apply_hit(&mut bout.game);
                    let most = &mut worst[usize::from(lights)];
                    *most = most.max(took);
                    all.push(took);
                }
            }
        }
        // Over the resting robe with a bird out and the aim never still.
        let mut bout = rested(groups);
        let mut air = 0_u16;
        for t in 0..beats(5.8) {
            let gap = bout.game.pose.feet.distance(bout.rival.pose.feet);
            let hand = Release {
                movement: Vec2::new(0.7, 0.7),
                yaw: toward(&bout, bout.rival.pose.feet) + 0.012 * f32::from(t % 2),
                turn: 0.,
                coast: true,
            };
            air = if bout.game.slipping() { air + 1 } else { 0 };
            let events = bout.game.step(Input {
                yaw: hand.yaw,
                movement: if gap > 7. { Vec2::Y } else { Vec2::ZERO },
                hover: gap <= 7.,
                launch: air == 0 && bout.game.home() == 3,
                held: true,
                feint: gap <= 7. && air > 10,
                ..Input::default()
            });
            bout.rival.feel(hand);
            worst[2] = worst[2].max(took(&bout, events));
            bout.rival.step(&bout.game, events);
        }
        all.sort_by(f64::total_cmp);
        println!(
            "COST {:?}: worst by exchange {worst:.0?} us, median {:.1} us, 99th {:.0} us",
            groups[0],
            all[all.len() / 2],
            all[all.len() * 99 / 100]
        );
    }
}

#[test]
fn stopping_in_the_air_stays_dangerous_after_a_call() {
    // Three eighths of a second, and two thirds beside the line.
    for (lights, held) in [(0, 45), (0, 60), (1, 80), (1, 100)] {
        for groups in flocks() {
            for stop in [60, 80, 100, 120] {
                let call = stop + held;
                let mut bout = Bout::new(groups, lights).blind();
                for t in 0..600 {
                    bout.step(Input {
                        feint: t == 20,
                        hover: t >= stop,
                        movement: if t < stop { Vec2::Y } else { Vec2::ZERO },
                        ..fly(t, call)
                    });
                    if bout.hits > 0 || t > call && bout.game.home() == 3 {
                        break;
                    }
                }
                let what = format!("{groups:?} in {lights} from {stop} to {call}");
                assert_eq!((bout.hits, bout.catches), (1, 0), "{what}");
            }
        }
    }
}

/// How deep the robe's own body stands in anything solid.
fn buried(bout: &Bout) -> Option<(Kind, f32)> {
    let p = bout.rival.pose.feet;
    let solids = bout.game.court.solids.iter();
    solids
        .filter(|s| s.blocks(p, BODY))
        .map(|s| {
            let out = |i: usize| (p[i] - s.min[i] + RADIUS).min(s.max[i] + RADIUS - p[i]);
            let up = (s.max.y - p.y).min(p.y + BODY - s.min.y);
            (s.kind, out(0).min(out(2)).min(up))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, deep)| *deep > 0.02)
}

#[test]
fn the_robe_never_flies_through_anything_solid() {
    let court = Court::default();
    let mut found = std::collections::BTreeMap::new();
    let mut beside = 0;
    for solid in &court.solids {
        for (axis, way) in [(0, 1.), (0, -1.), (2, 1.), (2, -1.)] {
            for (wall, gap) in [-1., 1.]
                .into_iter()
                .flat_map(|w| [0.4, 1.2, 2.2, 3.1].map(|g| (w, g)))
            {
                // Pass one face at this distance, starting well before it.
                let across = 2 - axis;
                let mut feet = solid.center().with_y(0.);
                let face = if wall < 0. { solid.min } else { solid.max };
                feet[across] = face[across] + wall * (gap + RADIUS);
                feet[axis] -= way * (solid.size()[axis] * 0.5 + 12.);
                let feet = body::inside(feet);
                let feet = feet.with_y(court.floor(feet, RADIUS, 2.));
                let clear = |p| !court.solids.iter().any(|s| s.blocks(p, BODY));
                if !clear(feet) || feet[across].abs() > [23.6, 0., 30.6][across] {
                    continue;
                }
                let mut line = Vec3::ZERO;
                line[axis] = way;
                let yaw = (-line.x).atan2(-line.z);
                for (lights, wish, turn) in [
                    (0, 1., 0.),
                    (1, 1., 0.),
                    (1, -1., 0.),
                    (1, 1., 0.9),
                    (1, -1., -0.9),
                ] {
                    let mut bout = Bout::from(feet, yaw, [Species::Starling; 3], lights)
                        .keeping(wish)
                        .blind();
                    beside += 1;
                    for t in 0..260 {
                        let bend = turn * ease((f32::from(t) - 50.) / 40.);
                        bout.step(Input {
                            yaw: yaw + bend,
                            ..fly(t, 210)
                        });
                        if let Some((kind, deep)) = buried(&bout) {
                            let worst: &mut (f32, usize) =
                                found.entry(format!("{lights} {kind:?}")).or_default();
                            *worst = (worst.0.max(deep), worst.1 + 1);
                        }
                    }
                }
            }
        }
    }
    assert!(beside > 500, "{beside} passes");
    assert!(found.is_empty(), "deepest and steps inside: {found:?}");
}

/// Steps `reach` takes from one place to another. It must arrive, never stand
/// still on the way and never be in anything solid.
fn arrives(from: Vec3, goal: Vec3, court: &Court) -> Result<usize, String> {
    let mut at = from;
    for step in 0..400 {
        if at == goal {
            return Ok(step);
        }
        let next = body::reach(at, goal, STRIDE, court);
        let moved = next.distance(at);
        if court.solids.iter().any(|s| s.blocks(next, BODY)) {
            return Err(format!("in a solid at {next:.2}"));
        }
        if moved > STRIDE + 0.001 || moved < 0.1 && next != goal {
            return Err(format!("moved {moved} m at {next:.2} on step {step}"));
        }
        at = next;
    }
    Err(format!("still at {at:.2}"))
}

#[test]
fn nothing_about_the_bridge_holds_it_up() {
    let court = Court::default();
    let mut stuck = Vec::new();
    for (from, goal) in [
        // Under the deck with the Saint on top, and the other way about.
        (vec3(0., 2.45, -2.49), vec3(0., 5.63, -2.49)),
        (vec3(0., 4.96, -2.), vec3(0., 0.68, -2.)),
        // Against a pier, with the deck overhead and nothing to one side.
        (vec3(7.1, 2.3, -3.55), vec3(7.1, 2.3, 1.)),
        (vec3(-7.1, 2.3, 0.), vec3(-7.1, 0.7, -5.)),
        // Into the seam where a pier meets the deck, as a Saint who presses
        // up into it does, and where stairs meet a terrace.
        (vec3(5.952, 4.95, -2.), vec3(5.952, 2.46, -2.)),
        (vec3(7.1, 0., -5.), vec3(-5.952, 2.46, -2.)),
        (vec3(12., 0., 12.), vec3(16.675, 0.3, 17.325)),
    ] {
        if let Err(why) = arrives(from, goal, &court) {
            stuck.push(format!("{from:.2} to {goal:.2}: {why}"));
        }
    }
    assert!(stuck.is_empty(), "{stuck:#?}");
}

#[test]
fn it_gets_from_anywhere_to_anywhere_without_a_pause() {
    let court = Court::default();
    let mut places = Vec::new();
    for (x, z) in (-4_i8..=4).flat_map(|x| (-5_i8..=5).map(move |z| (x, z))) {
        for y in [0., 1.2, 2.4, 5.1, 8.] {
            places.push(vec3(f32::from(x) * 5.6, y, f32::from(z) * 6.));
        }
    }
    // Close by every side of everything, below it, half way up and on top.
    for s in &court.solids {
        let (c, half) = (s.center(), s.size() * 0.5);
        for (x, z) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (1., 1.), (0., 0.)] {
            let out = vec3(x * (half.x + RADIUS), 0., z * (half.z + RADIUS)) * 1.001;
            for y in [0., s.min.y - BODY, c.y, s.max.y] {
                places.push((c + out).with_y(y));
            }
        }
    }
    // In every seam between two of them, closer to both than it would fly.
    let near = RADIUS + 0.005;
    let mut seams = Vec::new();
    for s in &court.solids {
        for t in &court.solids {
            let (x, z) = (s.max.x + near, t.max.z + near);
            let (west, north) = (s.min.x - near, t.min.z - near);
            let under = t.min.y - BODY - 0.005;
            seams.extend([x, west].map(|x| vec3(x, under, s.center().z)));
            for z in [z, north] {
                seams.push(vec3(s.center().x, under, z));
                seams.extend([x, west].map(|x| vec3(x, s.min.y.max(t.min.y), z)));
            }
        }
    }
    seams.retain(|&p| {
        let close = court.solids.iter().filter(|s| {
            s.over(p, RADIUS + 0.01) && p.y < s.max.y + 0.01 && p.y + BODY > s.min.y - 0.01
        });
        close.count() > 1
    });
    places.extend(seams);
    places.retain(|&p| {
        let clear = !court.solids.iter().any(|s| s.blocks(p, BODY));
        clear && p.y >= 0. && body::inside(p) == p
    });
    let count = places.len();
    assert!(count > 500, "{count} places");
    let mut wrong = Vec::new();
    for (i, &from) in places.iter().enumerate() {
        // Two goals each from all over the list, there and back.
        for k in 0..2 {
            let goal = places[(i * 37 + k * 211 + 13) % count];
            for (a, b) in [(from, goal), (goal, from)] {
                if let Err(why) = arrives(a, b, &court) {
                    wrong.push(format!("{a:.2} to {b:.2}: {why}"));
                }
            }
        }
    }
    let some = &wrong[..wrong.len().min(6)];
    assert!(
        wrong.is_empty(),
        "{} of {}: {some:#?}",
        wrong.len(),
        count * 4
    );
}

#[test]
fn the_deck_is_no_safe_place_to_hover() {
    for groups in flocks() {
        for lights in [0, 1] {
            // Stand on the bridge until the robe has settled below it.
            let top = vec3(0., crate::flight::DECK_TOP, -2.);
            let mut bout = Bout::from(top, 0., groups, lights).blind();
            bout.rival.pose.feet = vec3(1., 0., -2.);
            bout.rival.previous = bout.rival.pose;
            for _ in 0..240 {
                bout.step(Input::default());
            }
            let below = bout.rival.pose.feet;
            assert!(below.y < 1. && bout.rival.act == Act::Wait, "{below}");
            for t in 0..600 {
                let up = Input {
                    lift: if t < 20 { 1. } else { 0. },
                    movement: Vec2::ZERO,
                    hover: true,
                    ..fly(t, 600)
                };
                if bout.step(up).hit {
                    break;
                }
            }
            let robe = bout.rival.pose.feet;
            assert_eq!(
                bout.hits, 1,
                "{groups:?} in {lights}, the robe is at {robe}"
            );
        }
    }
}

#[test]
fn it_walks_and_hops_round_whatever_stands_between() {
    let court = Court::default();
    let mut found = std::collections::BTreeMap::new();
    let clear = |p: Vec3| !court.solids.iter().any(|s| s.blocks(p, BODY));
    let spots = || {
        (-5_i8..=5).flat_map(|x| {
            (-7_i8..=7).map(move |z| vec3(f32::from(x) * 4.6, 0., f32::from(z) * 4.2))
        })
    };
    let mut late = Vec::new();
    // From anywhere to its first mark, then from anywhere to a Saint who
    // takes off somewhere else.
    for spot in spots().filter(|&p| clear(p)) {
        let mut bout = Bout::new([Species::Starling; 3], 2);
        bout.rival.pose.feet = spot;
        bout.rival.previous = bout.rival.pose;
        bout.rival.cross();
        let mut steps = 0;
        while bout.rival.act == Act::Cross && steps < 900 {
            steps += 1;
            bout.step(Input::default());
            if let Some((kind, deep)) = buried(&bout) {
                let worst: &mut (f32, usize) = found.entry(format!("cross {kind:?}")).or_default();
                *worst = (worst.0.max(deep), worst.1 + 1);
            }
        }
        if steps >= 900 {
            late.push(("cross", spot, Vec3::ZERO));
        }
        for (from, yaw) in [
            (vec3(-21., 0., 25.), EAST),
            (vec3(21., 0., -26.), -EAST),
            (vec3(0., 0., -12.), 0.),
            (vec3(-12., 0., 2.), EAST),
        ] {
            let mut bout = Bout::from(from, yaw, [Species::Starling; 3], 0).blind();
            bout.rival.pose.feet = spot;
            bout.rival.previous = bout.rival.pose;
            let mut near = f32::MAX;
            for t in 0..900 {
                if bout.step(fly(t, 900)).hit {
                    near = 0.;
                    break;
                }
                if let Some((kind, deep)) = buried(&bout) {
                    let worst: &mut (f32, usize) =
                        found.entry(format!("join {kind:?}")).or_default();
                    *worst = (worst.0.max(deep), worst.1 + 1);
                }
                if bout.rival.joined() {
                    let line = bout.rival.trail.sample(bout.rival.lag).0.feet;
                    near = near.min(line.distance(bout.rival.pose.feet));
                }
            }
            if near > 0.6 {
                late.push(("join", spot, from));
            }
        }
    }
    assert!(found.is_empty(), "deepest and steps inside: {found:?}");
    assert!(
        late.is_empty(),
        "never arrived {}: {:?}",
        late.len(),
        &late[..late.len().min(5)]
    );
}

/// Someone with a mouse. The aim leads the turn, the hands fly forward by
/// themselves in the air, and a call lets go of the stick and coasts.
#[derive(Clone, Copy, Debug)]
struct Mouse {
    /// The stick under the aim, which only counts after a call.
    stick: Vec2,
    /// When the aim starts to turn, how far and over how many steps.
    turn: [f32; 3],
    /// A hand is never quite still.
    shake: f32,
}

impl Mouse {
    fn yaw(self, t: u16) -> f32 {
        let [at, far, over] = self.turn;
        let t = f32::from(t);
        let shake = self.shake * ((t * 1.7).sin() + (t * 0.61).cos());
        EAST + far * ((t - at) / over).clamp(0., 1.) + shake
    }

    /// What the flight is given, and what a call would come home under.
    fn hands(self, t: u16, called: bool) -> (Input, Release) {
        let hand = Release {
            movement: self.stick,
            yaw: self.yaw(t),
            turn: 0.,
            coast: true,
        };
        let input = Input {
            movement: if called { self.stick } else { Vec2::Y },
            yaw: hand.yaw,
            coast: true,
            held: !called,
            launch: t == 0,
            feint: t == 20,
            ..Input::default()
        };
        (input, hand)
    }

    fn step(self, bout: &mut Bout, t: u16, called: bool) -> Feedback {
        let (input, hand) = self.hands(t, called);
        let events = bout.game.step(input);
        bout.rival.feel(hand);
        let out = bout.rival.step(&bout.game, events);
        out.apply_hit(&mut bout.game);
        bout.catches += usize::from(out.caught);
        out
    }
}

#[test]
fn green_is_a_promise_to_a_hand_on_a_mouse() {
    let mut wrong = Vec::new();
    let mut lit = [0; 2];
    let sticks = [Vec2::ZERO, Vec2::Y, Vec2::new(0.7, 0.7)];
    let mut n = 0;
    for species in Species::ALL {
        for (lights, far) in [(0, 0.), (0, 0.5), (0, -0.7), (1, 0.8), (1, 1.15), (1, 1.5)] {
            for (at, over) in [(85., 6.), (85., 25.), (100., 60.), (120., 12.)] {
                // Every pair of these comes up with every flock.
                n += 1;
                let mut mouse = Mouse {
                    stick: sticks[n % 3],
                    turn: [at, far, over],
                    shake: [0., 0.012][n / 3 % 2],
                };
                if far == 0. {
                    // The hardest to keep: a straight line with the stick
                    // held aside and an aim that swings back on the call.
                    (mouse.stick, mouse.shake) = (sticks[2], 0.012);
                }
                let mut bout = Bout::new([species; 3], lights).keeping(-1.);
                let mut last = None;
                let check = |t: u16, bout: &Bout| {
                    let mut call = bout.clone().blind();
                    for later in 1..200 {
                        mouse.step(&mut call, t + later, true);
                    }
                    call.catches > bout.catches
                };
                for t in 0..330 {
                    mouse.step(&mut bout, t, false);
                    if bout.green() {
                        lit[usize::from(lights)] += 1;
                        if t % 4 == 0 && !check(t, &bout) {
                            wrong.push((species, lights, mouse, t));
                        }
                        last = Some((t, bout.clone()));
                    } else if let Some((t, bout)) = last.take()
                        && !check(t, &bout)
                    {
                        // The last step of green is the hardest to keep.
                        wrong.push((species, lights, mouse, t));
                    }
                }
            }
        }
    }
    assert!(lit.iter().all(|&n| n > 500), "{lit:?}");
    let some = &wrong[..wrong.len().min(6)];
    assert!(wrong.is_empty(), "{} of {lit:?}: {some:?}", wrong.len());
}

#[test]
fn a_crack_puts_the_light_out_on_the_same_step() {
    let mut bout = Bout::new([Species::Starling; 3], 0);
    let mut out = Feedback {
        ready: true,
        ..Feedback::default()
    };
    bout.rival.crack(&mut out);
    assert!(out.hit && !out.ready && !bout.green());
}

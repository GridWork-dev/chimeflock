//! The trial through the live session. The rules have their own tests.
mod hand;
mod lens;

use super::{
    super::{
        camera::View,
        capture::rival::opening,
        court,
        guidance::{Level, Waymark},
        hud::FlightKeys,
        mesh::Mesh,
        panel::{Choice, Panel},
        session::Session,
        sound::Cue,
    },
    Act,
    hud::{Step, near, step},
    pilot::{ASPECT, TICKS, Take},
    scene,
};
use cf_gameplay::flight::{Court, HZ, Species, journey::Progress, rival::rehearsal::Pilot};
use glam::Vec3;
use winit::keyboard::KeyCode as Key;

type Outcome<T = ()> = Result<T, &'static str>;

fn act(s: &Session) -> Outcome<(Act, u8)> {
    let r = &s.rival.as_ref().ok_or("Lost the trial")?.rival;
    Ok((r.act, r.lights))
}

/// A player with a story in progress and a mixed colony.
fn traveller() -> Session {
    let mut s = Session::default();
    s.checkpoint = Some(Progress {
        groups: [Species::Beetle, Species::Spider, Species::Starling],
        ..Progress::default()
    });
    s.records.toy = true;
    s
}

#[test]
fn the_recorded_take_loses_and_wins_every_exchange_and_ends_on_the_bow() -> Outcome {
    let mut s = opening();
    let mut take = Take::default();
    let mut cues = Vec::new();
    let mut done = None;
    let mut arm = None;
    for tick in 0..TICKS {
        let (p, v) = take.step(&mut s, |cue, weight, pan| {
            assert!(weight.is_finite() && pan.is_finite());
            cues.push(cue);
        });
        // The lens never jams against the Saint, and its arm never cuts. It
        // may swing round as fast as the player turns, but not in a jump.
        let next = v.eye.distance(p.center());
        assert!(next > 3.4, "{next} m at {tick}");
        let [last, speed] = arm.unwrap_or([next, 0.]);
        let now = next - last;
        let jump = (now - speed).abs();
        assert!(jump < 0.3, "the lens cuts {jump} m at {tick}");
        assert!(now.abs() < 0.65, "the arm moves {now} m at {tick}");
        arm = Some([next, now]);
        if act(&s)?.0 == Act::Done {
            done.get_or_insert(tick);
        }
    }
    let count = |cue| cues.iter().filter(|&&c| c == cue).count();
    assert_eq!(count(Cue::Mend), 3, "one catch in each exchange");
    assert_eq!(count(Cue::Stumble), 2, "one stop, and once on its line");
    assert_eq!((count(Cue::Crack), count(Cue::DanceBow)), (0, 1));
    assert!(count(Cue::DanceFirst) > 30, "the beat is audible");
    assert_eq!(act(&s)?, (Act::Done, 3));
    // Whole seconds, with the end held long enough to read.
    let hz = HZ as u16;
    assert!(TICKS.is_multiple_of(hz) && (40..=60).contains(&(TICKS / hz)));
    let rest = TICKS - done.ok_or("The bow never ended")?;
    assert!((hz..2 * hz).contains(&rest), "{rest} steps after the bow");
    Ok(())
}

#[test]
fn nothing_in_the_story_or_the_records_changes() -> Outcome {
    let mut s = traveller();
    let kept = |s: &Session| (s.profile(), s.records, s.checkpoint, s.saved);
    let before = kept(&s);
    s.face_rival();
    assert_eq!(
        s.game.groups[1],
        Species::Spider,
        "it uses the saved colony"
    );
    s.want_mouse = true;
    let mut take = Take::default();
    for _ in 0..TICKS {
        take.step(&mut s, |_, _, _| {});
        assert!(kept(&s) == before);
    }
    assert_eq!(act(&s)?, (Act::Done, 3));
    s.key(Key::KeyR, true);
    assert_eq!(act(&s)?, (Act::Wait, 0));
    assert!(kept(&s) == before);
    // Another exercise and the story both leave it behind.
    s.key(Key::Digit1, true);
    assert!(s.rival.is_none() && s.night.is_none());
    s.face_rival();
    s.key(Key::Digit3, true);
    assert!(s.rival.is_none() && s.night.is_some());
    assert!(s.checkpoint == before.2);
    Ok(())
}

#[test]
fn every_frame_rate_finishes_the_trial() -> Outcome {
    for rate in [30, 60, 144, 240] {
        let mut s = opening();
        let mut take = Take(Pilot::new(20));
        for _ in 0..rate * 50 {
            // The scripted hand turns its lens a little on each call.
            for _ in 0..(120 / rate).max(1) {
                take.press(&mut s);
            }
            s.advance(1. / f64::from(rate), ASPECT, |_, _, _| {});
            if act(&s)?.0 == Act::Done {
                break;
            }
        }
        assert_eq!(act(&s)?, (Act::Done, 3), "at {rate} frames a second");
    }
    Ok(())
}

#[test]
fn the_key_beside_the_mask_names_the_input_that_works() -> Outcome {
    let mut s = opening();
    let mut take = Take::default();
    let mut seen = Vec::new();
    for tick in 0..TICKS {
        take.step(&mut s, |_, _, _| {});
        let bout = s.rival.as_ref().ok_or("Lost the trial")?;
        let r = &bout.rival;
        let now = step(&s, bout);
        let keys = FlightKeys::new(&s);
        let word = near(now, false, &keys).map(|(key, word, _)| (key.to_owned(), word));
        // Recall is named exactly while the light is on and a call wins.
        let open = r.gate.is_some_and(|g| g.ready && !g.called) && s.game.slipping();
        assert_eq!(now == Step::Call, open, "at {tick}, {:?}", r.act);
        // The coral word appears exactly while the robe's bird is behind it.
        let bird = matches!(r.act, Act::Fly | Act::Open) && r.danger().is_some();
        assert_eq!(now == Step::Leave, bird, "at {tick}");
        if seen.last().is_none_or(|last| last != &(now, word.clone())) {
            seen.push((now, word));
        }
    }
    let k = FlightKeys::new(&s);
    for (key, word) in [
        (k.grip, "Launch"),
        (k.group, "Send ahead"),
        (k.call.as_str(), "Call now"),
        (k.steer.as_str(), "Keep running"),
        (k.steer.as_str(), "Turn left"),
        (k.steer.as_str(), "Turn right"),
        (k.steer.as_str(), "Leave the line"),
    ] {
        let named =
            |w: &Option<(String, &str)>| w.as_ref().is_some_and(|w| *w == (key.to_owned(), word));
        assert!(seen.iter().any(|(_, w)| named(w)), "{key} {word}");
    }
    assert!(seen.iter().any(|(now, _)| *now == Step::Done));
    Ok(())
}

#[test]
fn the_robe_and_the_light_are_in_the_frame_when_it_changes() -> Outcome {
    for species in Species::ALL {
        let mut s = opening();
        s.game.groups = [species; 3];
        let mut take = Take::default();
        let mut lit = [0; 3];
        for _ in 0..TICKS {
            let was = s.rival.as_ref().and_then(|b| b.rival.gate);
            let (p, v) = take.step(&mut s, |_, _, _| {});
            let r = &s.rival.as_ref().ok_or("Lost the trial")?.rival;
            let Some(gate) = r.gate.filter(|g| g.ready) else {
                continue;
            };
            if was.is_some_and(|g| g.ready) {
                continue;
            }
            lit[usize::from(r.lights)] += 1;
            // Turned across the robe, the Saint has left the light behind.
            let light = r.side().is_none().then_some(("light", gate.at));
            let bodies = [("robe", r.pose.center()), ("Saint", p.center())];
            for (name, at) in bodies.into_iter().chain(light) {
                let at = v.project(at).ok_or("Behind the lens")?;
                assert!(
                    at.min_element() > 0.04 && at.max_element() < 0.96,
                    "{name} at {at} in exchange {} with {species:?}",
                    r.lights + 1
                );
            }
        }
        assert!(lit.iter().all(|&n| n > 0), "{species:?} {lit:?}");
    }
    Ok(())
}

#[test]
fn the_robe_stays_in_the_frame_from_takeoff_until_its_light_is_lit() -> Outcome {
    for species in Species::ALL {
        let mut s = opening();
        s.game.groups = [species; 3];
        let mut take = Take::default();
        let mut watched = [0; 3];
        let (mut was, mut missed) = (Act::Wait, false);
        for tick in 0..TICKS {
            let (_, v) = take.step(&mut s, |_, _, _| {});
            let r = &s.rival.as_ref().ok_or("Lost the trial")?.rival;
            let robe = r.pose.center();
            // A player turning round on foot may lose it for a moment, but
            // it never stands in the lens.
            let far = v.eye.distance(robe);
            assert!(far > 3., "{far} m from the lens at {tick}");
            // The light takes a second to settle. After a miss the robe walks
            // up while the next launch is already on offer.
            let lit = r.act == Act::Caught && r.age < HZ as u16;
            missed = r.act == Act::Wait && (missed || was == Act::Follow);
            was = r.act;
            let walks = missed && r.age < HZ as u16 / 2;
            if r.act != Act::Follow && !lit && !walks {
                continue;
            }
            watched[usize::from(r.lights.min(2))] += 1;
            let at = v.project(robe).ok_or("Behind the lens")?;
            assert!(
                at.min_element() > 0.02 && at.max_element() < 0.98,
                "{at} with {species:?} at {tick}, {:?} {}",
                r.act,
                r.lights
            );
        }
        assert!(watched.iter().all(|&n| n > 100), "{watched:?}");
    }
    Ok(())
}

#[test]
fn practice_lists_the_robe_in_this_build() {
    assert!(Panel::Practice.rows().contains(&Choice::Rival));
    let mut s = Session::default();
    s.open(Panel::Practice);
    let row = Panel::Practice
        .rows()
        .iter()
        .position(|c| *c == Choice::Rival);
    s.menu = row;
    s.choose(0, true);
    assert!(s.rival.is_some() && s.menu.is_none());
}

/// Everything drawn on and around the court that could hide the action. The
/// lanterns on the rails are not solids, and one of them can fill the lens.
struct Scenery(Vec<[Vec3; 3]>);

impl Scenery {
    fn new(court: &Court) -> Self {
        let mut m = court::build();
        court::props(&mut m, court);
        let near = |p: Vec3| p.x.abs() < 27. && p.z.abs() < 34. && p.y < 14.;
        let faces = m.vertices.chunks_exact(3).filter_map(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i].position));
            let paving = a.y.max(b.y).max(c.y) < 0.2;
            ([a, b, c].into_iter().any(near) && !paving).then_some([a, b, c])
        });
        Self(faces.collect())
    }

    /// Whether anything stands between two points.
    fn hides(faces: &[&[Vec3; 3]], from: Vec3, to: Vec3) -> bool {
        let way = to - from;
        faces.iter().any(|[a, b, c]| {
            let (e, f) = (*b - *a, *c - *a);
            let h = way.cross(f);
            let det = e.dot(h);
            if det.abs() < 1e-7 {
                return false;
            }
            let s = from - *a;
            let u = s.dot(h) / det;
            let q = s.cross(e);
            let v = way.dot(q) / det;
            u >= 0. && v >= 0. && u + v <= 1. && (0. ..=1.).contains(&(f.dot(q) / det))
        })
    }

    /// Shares of the whole picture and of its middle with something closer
    /// than `reach`.
    fn crowds(&self, v: View, reach: f32) -> [f32; 2] {
        let close: Vec<_> = self
            .0
            .iter()
            .filter(|t| {
                let middle = (t[0] + t[1] + t[2]) / 3.;
                let size = t.iter().fold(0_f32, |m, p| m.max(p.distance(middle)));
                middle.distance(v.eye) < reach + size
            })
            .collect();
        let on = (v.aim - v.eye).normalize();
        let right = on.cross(Vec3::Y).normalize();
        let up = right.cross(on);
        let [mut whole, mut middle] = [[0_f32; 2]; 2];
        for i in -8_i8..=8 {
            for j in -4_i8..=4 {
                let tall = (v.fov * 0.5).tan() * f32::from(j) / 4.5;
                let wide = (v.fov * 0.5).tan() * ASPECT * f32::from(i) / 8.5;
                let ray = (on + right * wide + up * tall).normalize();
                let hit = Self::hides(&close, v.eye, v.eye + ray * reach);
                let central = i.abs() <= 4 && j.abs() <= 2;
                for (count, counts) in [(&mut whole, true), (&mut middle, central)] {
                    count[0] += f32::from(u8::from(hit && counts));
                    count[1] += f32::from(u8::from(counts));
                }
            }
        }
        [whole[0] / whole[1], middle[0] / middle[1]]
    }

    fn blocks(&self, v: View, mask: Vec3) -> bool {
        let gap = mask - v.eye;
        let faces: Vec<_> = self.0.iter().collect();
        Self::hides(&faces, v.eye, v.eye + gap * (1. - 0.5 / gap.length()))
    }
}

#[test]
fn nothing_crowds_the_lens_or_hides_the_saint_on_the_recorded_route() -> Outcome {
    let mut s = opening();
    let scenery = Scenery::new(&s.game.court);
    assert!(scenery.0.len() > 5000, "{} faces", scenery.0.len());
    let mut take = Take::default();
    let mut worst = [(0., 0); 2];
    for tick in 0..TICKS {
        let (p, v) = take.step(&mut s, |_, _, _| {});
        // Every other frame of the film, through every swing.
        if tick % 4 == 3 {
            for (most, share) in worst.iter_mut().zip(scenery.crowds(v, 4.)) {
                if share > most.0 {
                    *most = (share, tick);
                }
            }
            assert!(
                !scenery.blocks(v, p.center()),
                "the Saint is hidden at {tick}"
            );
        }
    }
    // Steps may pass under the lower edge. The middle stays clear.
    let [whole, middle] = worst;
    assert!(
        whole.0 < 0.2 && middle.0 == 0.,
        "crowded {whole:?}, middle {middle:?}"
    );
    Ok(())
}

/// Whether the trial's signs show this colour, and every corner they draw.
fn signs(s: &Session, v: View, ink: u32) -> (bool, Vec<[f32; 3]>) {
    let mut m = Mesh::default();
    scene::signs(&mut m, s.world(), s.game.pose, v);
    let [_, r, g, b] = ink.to_be_bytes();
    let near = |c: [u8; 4]| (0..3).all(|i| c[i].abs_diff([r, g, b][i]) < 12);
    (
        m.vertices.iter().any(|v| near(v.color)),
        m.vertices.iter().map(|v| v.position).collect(),
    )
}

#[test]
fn nothing_is_green_unless_a_call_would_catch() -> Outcome {
    let mut s = opening();
    let mut take = Take::default();
    let (mut lit, mut dark, mut turned) = (0, 0, 0);
    let mut was = false;
    for tick in 0..TICKS {
        let (_, v) = take.step(&mut s, |_, _, _| {});
        let ready = s
            .rival
            .as_ref()
            .and_then(|b| b.rival.gate)
            .is_some_and(|g| g.ready);
        turned += usize::from(was && !ready);
        // Look closely around each change and now and then otherwise.
        if ready != was || tick % 10 == 0 || (turned > 0 && !ready && tick % 3 == 0) {
            let green = signs(&s, v, scene::JADE).0;
            assert_eq!(green, ready, "at {tick}");
            lit += usize::from(ready);
            dark += usize::from(!ready);
        }
        was = ready;
    }
    assert!(
        lit > 15 && dark > 400 && turned == 3,
        "{lit} {dark} {turned}"
    );
    Ok(())
}

#[test]
fn the_ring_snaps_shut_once_and_holds_still_under_steady_camera() {
    let v = View {
        eye: Vec3::Z * 14.,
        aim: Vec3::ZERO,
        fov: 0.96,
        aspect: ASPECT,
    };
    let reach = |steady: bool, left: Option<f32>, lit: Option<f32>, level: Level| {
        let mut m = Mesh::default();
        let mark = Waymark::new(level, steady, 0.);
        scene::ring(&mut m, v, Vec3::ZERO, left, lit, mark);
        let far = |v: &crate::flight::mesh::Vertex| Vec3::from(v.position).length();
        m.vertices.iter().map(far).fold(0_f32, f32::max)
    };
    let full = Level::Full;
    let open = reach(false, Some(0.8), None, full);
    let [first, then, last] = [0., 0.3, 2.].map(|age| reach(false, None, Some(age), full));
    assert!(open > first && first > then && then == last);
    let calm = [0., 0.3, 2.].map(|age| reach(true, None, Some(age), full));
    assert_eq!(calm, [last; 3]);
    // About an eighth of the picture's height, near or far.
    assert!((0.1..0.25).contains(&(last / (14. * (v.fov * 0.5_f32).tan()))));
    assert_eq!(reach(false, None, Some(0.), Level::Off), 0.);
}

#[test]
fn a_launch_held_through_the_bow_leaves_the_saint_standing() -> Outcome {
    // Press before or during either bow, and let go before or after it ends.
    for (press, release) in [
        (Act::Meet, Act::Meet),
        (Act::Meet, Act::Bow),
        (Act::Bow, Act::Bow),
        (Act::Bow, Act::Done),
    ] {
        let mut s = opening();
        let mut take = Take::default();
        while act(&s)?.0 != Act::Meet && s.game.ticks < 6000 {
            take.step(&mut s, |_, _, _| {});
        }
        let wait = |s: &mut Session, until: Act| -> Outcome {
            for _ in 0..1200 {
                if act(s)?.0 == until && s.rival_holds() == (until != Act::Done) {
                    break;
                }
                s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
            }
            Ok(())
        };
        wait(&mut s, press)?;
        s.key(Key::ShiftLeft, true);
        for _ in 0..40 {
            s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        }
        wait(&mut s, release)?;
        s.key(Key::ShiftLeft, false);
        wait(&mut s, Act::Done)?;
        let feet = s.game.pose.feet;
        for _ in 0..240 {
            s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        }
        assert!(
            !s.gesture.flying() && s.game.grounded(),
            "{press:?} {release:?}"
        );
        let moved = s.game.pose.feet.distance(feet);
        assert!(moved < 0.05, "ran {moved} m after {press:?} {release:?}");
        // And the next launch works at the first press.
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
        for _ in 0..12 {
            s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        }
        assert!(s.game.slipping(), "no launch after {press:?} {release:?}");
    }
    Ok(())
}

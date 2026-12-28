use super::{GATE, Session, objective};
use cf_gameplay::flight::{
    Flight, HZ, Input,
    journey::{CarpPhase, CarpReel, Chapter, DOCK, Journey, Lead, Place, Progress},
};
use glam::{Vec2, Vec3, vec2};
use winit::keyboard::KeyCode as Key;

mod bridge;

fn tap(s: &mut Session, key: Key) {
    s.key(key, true);
    s.key(key, false);
}

// Use the actual camera pan and normal steering. Only press Tab when the
// diamond changes. This leaves the route, including each turn, up to the game.
fn follow(s: &mut Session, fly: bool, reached: impl Fn(&Journey, &Session) -> bool) -> bool {
    let mut target = None;
    if fly {
        tap(s, Key::ShiftLeft);
    } else {
        s.key(Key::KeyW, true);
    }
    for _ in 0..1000 {
        assert!(
            s.night.as_ref().is_some_and(|n| n.mask == 3),
            "route chipped the mask at {:?}, aiming at {:?}",
            s.game.pose.feet,
            s.focus_point()
        );
        if s.night.as_ref().is_some_and(|n| reached(n, s)) {
            return true;
        }
        let current = s.focus_point();
        if current != target {
            tap(s, Key::Tab);
            target = current;
        }
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
    }
    false
}

#[test]
fn an_early_detour_pin_can_leave_the_garden_without_earning_beetle_trust() {
    for pin in [Lead::Ox, Lead::Carp] {
        let mut p = CarpReel::start().0.progress;
        p.place = Place::Garden;
        p.trusted = false;
        p.outing.pin = pin;
        assert!(p.valid());
        let mut s = Session::default();
        s.resume_journey(p);
        assert_eq!(s.focus_point(), Some(GATE), "{pin:?}");
        assert!(follow(&mut s, true, |n, _| n.progress.place == Place::Canal));
        assert_eq!(
            s.checkpoint,
            Some(Progress {
                place: Place::Canal,
                ..p
            })
        );
        p.outing.pin = Lead::Story;
        s.resume_journey(p);
        assert_ne!(s.focus_point(), Some(GATE));
    }
}

#[test]
fn tab_and_forward_reach_the_boat_after_returning_through_the_green_arch() {
    for fly in [true, false] {
        for pin in [Lead::Story, Lead::Score, Lead::Secret] {
            let mut p = CarpReel::start().0.progress;
            p.upstream = true;
            p.finished = true;
            p.outing.chapter = Chapter::East;
            p.outing.curve = true;
            p.outing.pin = pin;
            assert!(p.valid());
            let mut s = Session::default();
            s.resume_journey(p);
            assert!(
                follow(&mut s, fly, |n, s| n.at_boat(s.game.pose)),
                "{pin:?} flying={fly} stopped at {:?}, aiming at {:?}",
                s.game.pose.feet,
                s.focus_point()
            );
            assert_eq!(s.focus_point(), Some(DOCK));
            assert_eq!(s.checkpoint, Some(p));
            assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
            tap(&mut s, Key::KeyJ);
            for _ in 0..40 {
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            }
            assert_eq!(
                s.checkpoint,
                Some(Progress {
                    place: Place::Opera,
                    upstream: false,
                    ..p
                })
            );
        }
    }
}

#[test]
fn the_path_to_a_pinned_rematch_clears_the_aviary_post() {
    for fly in [true, false] {
        let mut p = CarpReel::start().0.progress;
        p.place = Place::Aviary;
        p.finished = true;
        p.outing.curve = true;
        p.outing.pin = Lead::Ox;
        assert!(p.valid());
        let mut s = Session::default();
        s.resume_journey(p);
        assert!(
            follow(&mut s, fly, |n, _| n.progress.place == Place::Street),
            "flying={fly} stopped at {:?}, aiming at {:?}",
            s.game.pose.feet,
            s.focus_point()
        );
        assert_eq!(
            s.checkpoint,
            Some(Progress {
                place: Place::Street,
                ..p
            })
        );
    }
}

#[test]
fn leaving_the_first_carp_lesson_resumes_the_story_unless_the_player_pinned_it() {
    for upstream in [false, true] {
        let mut p = CarpReel::start().0.progress;
        p.trusted = !upstream;
        p.upstream = upstream;
        assert!(p.valid());
        let (mut n, game) = Journey::resume(p);
        let mut s = Session::default();
        s.game = game;
        let mut reel = CarpReel::default();
        for _ in 0..CarpReel::TICKS {
            let input = reel.input(&n, &s.game);
            n.step(&mut s.game, input, false);
        }
        assert_eq!(n.carp.phase(), CarpPhase::Trusted);
        assert!(n.carp.teaching());
        let mut resumed = false;
        let exit = if upstream { GATE.with_z(25.) } else { GATE };
        for _ in 0..200 {
            if !n.carp.teaching() && !n.in_passage() {
                assert_eq!(objective(&s, &n, s.game.pose).target, Some(exit));
                n.progress.outing.pin = Lead::Carp;
                assert_eq!(
                    objective(&s, &n, s.game.pose).target,
                    Some(n.carp.gates()[1])
                );
                n.progress.outing.pin = Lead::Story;
                resumed = true;
            }
            let to = exit - s.game.pose.feet;
            let input = Input {
                movement: vec2(to.x, -to.z).normalize_or_zero(),
                ..Input::default()
            };
            if n.step(&mut s.game, input, false).entered {
                break;
            }
        }
        assert!(resumed && !n.progress.outing.curve);
        assert_eq!(
            n.progress.place,
            if upstream {
                Place::Garden
            } else {
                Place::Aviary
            }
        );
    }
}

#[test]
fn a_missed_lamp_guides_the_player_back_to_the_entry_side_on_either_crossing() {
    for upstream in [false, true] {
        let mut p = CarpReel::start().0.progress;
        p.upstream = upstream;
        p.finished = upstream;
        p.outing.pin = if upstream { Lead::Fish } else { Lead::Story };
        assert!(p.valid());
        let (mut n, game) = Journey::resume(p);
        let mut s = Session::default();
        s.game = game;
        let mut reel = CarpReel::default();
        for _ in 0..355 {
            let input = reel.input(&n, &s.game);
            n.step(&mut s.game, input, false);
        }
        let gate = n.carp.gates()[1];
        let along = Vec3::Z * gate.z.signum();
        for _ in 0..235 {
            let d = along * 14. - s.game.pose.feet;
            n.step(
                &mut s.game,
                Input {
                    movement: vec2(d.x, -d.z).clamp_length_max(1.),
                    ..Input::default()
                },
                false,
            );
        }
        assert_eq!(n.carp.passed(), 1);
        let retry = objective(&s, &n, s.game.pose);
        assert!(
            retry.target.is_some_and(|at| (gate - at).dot(along) > 2.),
            "the exit side cannot lead a second crossing: {} {:?}",
            retry.action,
            retry.target
        );
        let mut waited = false;
        for _ in 0..400 {
            let mark = objective(&s, &n, s.game.pose).target;
            let movement = if let Some(at) = mark {
                let d = at - s.game.pose.feet;
                vec2(d.x, -d.z).normalize_or_zero()
            } else {
                waited = true;
                Vec2::ZERO
            };
            n.step(
                &mut s.game,
                Input {
                    movement,
                    ..Input::default()
                },
                false,
            );
            if n.carp.phase() == CarpPhase::Trusted {
                break;
            }
        }
        assert!(waited && n.carp.phase() == CarpPhase::Trusted);
        assert_eq!(n.progress, p);
    }
}

#[test]
fn a_sleeve_prompt_always_accepts_the_next_press_even_after_an_early_try() {
    use super::outing::action;
    for early in [false, true] {
        let mut p = CarpReel::start().0.progress;
        p.finished = true;
        p.outing.pin = Lead::Weaver;
        let (mut n, game) = Journey::resume(p);
        let mut s = Session::default();
        s.game = Flight::at(n.waters.weaver.foot(), 0., game.court);
        let mut offers = 0;
        for t in 1..=165 {
            n.step(&mut s.game, Input::default(), early && t == 110);
            let mut attempt = n.clone();
            attempt.step(&mut s.game.clone(), Input::default(), true);
            let offered = action(&s, &n, s.game.pose) == Some("Meet the foot");
            offers += usize::from(offered);
            assert_eq!(
                offered,
                attempt.waters.weaver.checked(),
                "beat {t} early {early}"
            );
        }
        assert!(offers > 0);
    }
}

#[test]
fn a_scout_sent_on_the_dive_cannot_displace_a_pinned_theatre_trip() {
    let mut p = CarpReel::start().0.progress;
    p.upstream = true;
    p.finished = true;
    p.outing.chapter = Chapter::Audience;
    p.outing.pin = Lead::Score;
    assert!(p.valid());
    let mut s = Session::default();
    s.resume_journey(p);
    let to_boat = s.focus_point();
    for t in 0..=100 {
        s.travel(
            Input {
                launch: t == 0,
                held: true,
                hover: true,
                ..Input::default()
            },
            false,
            t == 100,
            &mut |_, _, _| {},
        );
    }
    assert!(s.night.as_ref().is_some_and(|n| n.carp.tracking_scout()));
    assert_eq!(s.focus_point(), to_boat);
}

#[test]
fn tab_and_forward_reach_the_dance_from_the_ferry_home() {
    use cf_gameplay::flight::journey::finale::{Act, DANCE_MARK};
    for fly in [false, true] {
        let mut p = CarpReel::start().0.progress;
        p.upstream = false;
        p.finished = true;
        p.toy = true;
        p.outing.chapter = Chapter::Home;
        assert!(p.valid());
        let mut s = Session::default();
        s.resume_journey(p);
        for place in [Place::Aviary, Place::Street, Place::Square] {
            assert!(
                follow(&mut s, fly, |n, _| n.progress.place == place),
                "flying={fly} missed {place:?} from {:?}, aiming at {:?}",
                s.game.pose.feet,
                s.focus_point()
            );
        }
        // The ring takes the last few metres on foot.
        tap(&mut s, Key::KeyK);
        assert!(
            follow(&mut s, false, |n, s| n
                .dance_invitation(&s.game, s.game.pose)),
            "flying={fly} stopped at {:?}",
            s.game.pose.feet
        );
        assert_eq!(s.focus_point(), Some(DANCE_MARK));
        s.key(Key::KeyW, false);
        tap(&mut s, Key::KeyJ);
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        let act = s.night.as_ref().and_then(|n| n.finale).map(|f| f.act);
        assert_eq!(act, Some(Act::Steps));
    }
}

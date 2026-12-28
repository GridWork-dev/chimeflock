//! Play through the native keyboard/mouse timeline. Only the starting district
//! is chosen here. The encounter and the route home use normal player input.
use super::{Action, Cue, Key, Place, Progress, Session, tap, vec2};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{ceremony::Lesson, journey::CarpPhase};

fn visit(place: Place) -> Session {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place,
        fitted: true,
        through: true,
        wins: 1,
        lesson: Lesson::Final,
        trusted: true,
        groups: [Species::Beetle, Species::Starling, Species::Starling],
        ..Progress::default()
    });
    s
}

// A redraw covers two simulation steps, so key_at can put a press on the
// second one. Listening to the callback never opens a device.
fn frames(s: &mut Session, heard: &mut Vec<Cue>, count: usize) {
    for _ in 0..count {
        s.advance(1. / 60., 16. / 9., |cue, level, pan| {
            if matches!(
                cue,
                Cue::Split
                    | Cue::Feint
                    | Cue::Recall
                    | Cue::WingFirst
                    | Cue::WingSecond
                    | Cue::WingHome
                    | Cue::Shell
                    | Cue::CarpDive
                    | Cue::CarpTurn
                    | Cue::CarpLantern
                    | Cue::CarpLost
                    | Cue::CarpTrust
            ) {
                assert!(level.is_finite() && (-1. ..=1.).contains(&pan));
                heard.push(cue);
            }
        });
    }
}

fn until(s: &mut Session, heard: &mut Vec<Cue>, done: impl Fn(&Session) -> bool) {
    for _ in 0..900 {
        if done(s) {
            return;
        }
        frames(s, heard, 1);
    }
    assert!(
        done(s),
        "stalled at {:?}, {:?}, {heard:?}",
        s.game.pose.feet,
        s.checkpoint
    );
}

#[test]
fn read_the_dive_call_the_scout_and_run_both_lanterns_on_default_and_rebound_keys() {
    // Include the delay between noticing the dive and beginning a draw.
    for (remap, reaction, draw, delay) in
        [(false, 0, 10, 7), (false, 12, 19, 17), (true, 17, 14, 13)]
    {
        let mut s = visit(Place::Canal);
        let group = s.night.as_ref().map(|n| n.group);
        let start = s.checkpoint;
        let (launch, feint, forward) = if remap {
            // Taking K for the feint moves keyboard recall to a spare key.
            assert!(s.keys.bind_key(4, Key::KeyG));
            assert!(s.keys.bind_key(9, Key::KeyK));
            assert!(s.keys.bind_key(0, Key::KeyT));
            assert_ne!(s.keys.recall_key().0, Key::KeyK);
            (Key::KeyG, Key::KeyK, Key::KeyT)
        } else {
            (Key::ShiftLeft, Key::KeyQ, Key::KeyW)
        };
        let mut heard = Vec::new();
        assert!(s.mouse_aim());
        until(&mut s, &mut heard, |s| {
            s.night
                .as_ref()
                .is_some_and(|n| n.carp.phase() == CarpPhase::Dive)
        });
        frames(&mut s, &mut heard, reaction);
        s.key(launch, true);
        frames(&mut s, &mut heard, draw);
        assert!(s.gesture.charging() && !s.game.slipping());
        s.key_at(launch, false, 0.012);
        s.mouse_look(vec2(0.092, -0.023), 0.012);
        frames(&mut s, &mut heard, delay);
        assert!(s.game.slipping() && s.want_mouse);
        s.key_at(feint, true, 0.011);
        until(&mut s, &mut heard, |s| {
            s.night
                .as_ref()
                .is_some_and(|n| n.carp.phase() == CarpPhase::Follow)
        });
        assert!(s.game.feint_group().is_some());
        assert!(s.game.pose.feet.x > 0.15);
        // Give the player time to recognise the turn, then gather and run.
        frames(&mut s, &mut heard, 8);
        s.key(feint, false);
        s.key(forward, true);
        if remap {
            let call = s.keys.recall_key().0;
            tap(&mut s, call);
        } else {
            s.queue(Action::RightMouse(true), 0.011);
            s.queue(Action::RightMouse(false), 0.014);
        }
        until(&mut s, &mut heard, |s| {
            s.night.as_ref().is_some_and(|n| n.carp.passed() == 1)
        });
        s.mouse_look(vec2(-0.092, 0.023), 0.);
        s.key(Key::KeyA, true);
        until(&mut s, &mut heard, |s| s.game.pose.feet.x < -3.);
        s.key(Key::KeyA, false);
        until(&mut s, &mut heard, |s| {
            s.night
                .as_ref()
                .is_some_and(|n| n.carp.phase() == CarpPhase::Trusted)
        });
        s.key(forward, false);
        frames(&mut s, &mut heard, 28);
        // One beetle group returns with a shell click. Which group lands
        // last depends on momentum, so the final note can be either species.
        assert_eq!(heard.iter().filter(|&&c| c == Cue::Shell).count(), 1);
        assert_eq!(
            heard.iter().filter(|c| Cue::ARRIVALS.contains(c)).count(),
            2
        );
        heard.retain(|cue| !Cue::ARRIVALS.contains(cue) && *cue != Cue::Shell);
        assert_eq!(
            heard,
            [
                Cue::CarpDive,
                Cue::Split,
                Cue::Feint,
                Cue::CarpTurn,
                Cue::Recall,
                Cue::CarpLantern,
                Cue::CarpTrust
            ]
        );
        assert!(s.game.grounded() && s.game.home() == 3);
        assert!(
            s.night
                .as_ref()
                .is_some_and(|n| Some(n.group) == group && n.carp.passed() == 2)
        );
        assert_eq!(s.checkpoint, start);
    }
}

#[test]
fn holding_the_feint_through_recall_does_not_spend_it_on_a_new_flight() {
    let mut s = visit(Place::Canal);
    let group = s.night.as_ref().map(|n| n.group);
    let mut heard = Vec::new();
    s.key(Key::AltLeft, true);
    tap(&mut s, Key::ShiftLeft);
    frames(&mut s, &mut heard, 2);
    s.key(Key::KeyQ, true);
    frames(&mut s, &mut heard, 15);
    assert!(s.game.feint_group().is_some());
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::RightMouse(false), 0.);
    frames(&mut s, &mut heard, 42);
    assert!(s.game.feint_group().is_none());
    tap(&mut s, Key::ShiftLeft);
    for _ in 0..6 {
        s.key_at(Key::KeyQ, true, 0.012);
        frames(&mut s, &mut heard, 2);
    }
    assert!(s.game.slipping() && s.game.feint_group().is_none());
    s.key(Key::KeyQ, false);
    tap(&mut s, Key::KeyQ);
    frames(&mut s, &mut heard, 1);
    assert!(s.game.feint_group().is_some());
    assert_eq!(heard.iter().filter(|&&cue| cue == Cue::Feint).count(), 2);
    assert!(s.night.as_ref().is_some_and(|n| Some(n.group) == group));
}

#[test]
fn the_perch_selection_only_moves_at_home() {
    for place in [
        Place::Canal,
        Place::Garden,
        Place::Street,
        Place::Square,
        Place::Aviary,
    ] {
        let mut s = visit(place);
        let group = s.night.as_ref().map(|n| n.group);
        let mut heard = Vec::new();
        tap(&mut s, Key::KeyQ);
        frames(&mut s, &mut heard, 2);
        assert!(
            s.night
                .as_ref()
                .is_some_and(|n| (Some(n.group) != group) == (place == Place::Aviary)),
            "{place:?}"
        );
        assert!(!heard.contains(&Cue::Feint));
    }
}

#[test]
fn ignoring_the_carp_keeps_the_walk_home_and_upstream_return_open() {
    let mut s = visit(Place::Canal);
    let group = s.night.as_ref().map(|n| n.group);
    let mut heard = Vec::new();
    s.key(Key::KeyW, true);
    until(&mut s, &mut heard, |s| {
        s.checkpoint.is_some_and(|p| p.place == Place::Aviary)
    });
    // Walk beside the central post, then turn through the open side arch.
    s.key(Key::KeyD, true);
    until(&mut s, &mut heard, |s| s.game.pose.feet.x > 5.);
    s.key(Key::KeyD, false);
    until(&mut s, &mut heard, |s| s.game.pose.feet.z < -12.);
    s.key(Key::KeyD, true);
    until(&mut s, &mut heard, |s| {
        s.checkpoint
            .is_some_and(|p| p.place == Place::Canal && p.upstream)
    });
    s.key(Key::KeyD, false);
    until(&mut s, &mut heard, |s| {
        s.checkpoint.is_some_and(|p| p.place == Place::Garden)
    });
    assert!(
        s.night
            .as_ref()
            .is_some_and(|n| Some(n.group) == group && n.mask == 3)
    );
    assert!(heard.iter().all(|&cue| cue == Cue::CarpDive));
    assert_eq!(heard.len(), 2);
}

#[test]
fn a_parked_scout_cannot_recruit_the_carp_again_after_a_lost_escort() {
    let mut s = visit(Place::Canal);
    let start = s.checkpoint;
    let mut heard = Vec::new();
    s.key(Key::AltLeft, true);
    until(&mut s, &mut heard, |s| {
        s.night
            .as_ref()
            .is_some_and(|n| n.carp.phase() == CarpPhase::Dive)
    });
    tap(&mut s, Key::ShiftLeft);
    frames(&mut s, &mut heard, 16);
    tap(&mut s, Key::KeyQ);
    until(&mut s, &mut heard, |s| {
        s.night
            .as_ref()
            .is_some_and(|n| n.carp.phase() == CarpPhase::Follow)
    });
    // Remain in a hover through the loss, a new dive and its full retreat.
    for phase in [CarpPhase::Circle, CarpPhase::Dive, CarpPhase::Circle] {
        until(&mut s, &mut heard, |s| {
            s.night.as_ref().is_some_and(|n| n.carp.phase() == phase)
        });
    }
    assert!(s.game.feint_group().is_some());
    assert_eq!(
        heard,
        [
            Cue::CarpDive,
            Cue::Split,
            Cue::Feint,
            Cue::CarpTurn,
            Cue::CarpLost,
            Cue::CarpDive
        ]
    );
    assert_eq!(s.checkpoint, start);
}

#[test]
fn only_a_scout_sent_on_the_dive_gets_a_wait_prompt() -> Result<(), &'static str> {
    use crate::flight::guidance::objective;
    for timely in [false, true] {
        let mut s = visit(Place::Canal);
        let mut heard = Vec::new();
        s.key(Key::AltLeft, true);
        tap(&mut s, Key::ShiftLeft);
        frames(&mut s, &mut heard, 2);
        if !timely {
            tap(&mut s, Key::KeyQ);
        }
        until(&mut s, &mut heard, |s| {
            s.night
                .as_ref()
                .is_some_and(|n| n.carp.phase() == CarpPhase::Dive)
        });
        if timely {
            tap(&mut s, Key::KeyQ);
        }
        frames(&mut s, &mut heard, 1);
        let n = s.night.as_ref().ok_or("no canal")?;
        assert!(s.game.feint_group().is_some() && n.carp.inviting());
        let prompt = objective(&s, n, s.game.pose);
        if timely {
            assert!(prompt.sub.contains("before you recall"), "{}", prompt.sub);
        } else {
            assert!(prompt.sub.starts_with("Recall"), "{}", prompt.sub);
        }
    }
    Ok(())
}

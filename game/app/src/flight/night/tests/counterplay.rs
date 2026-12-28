//! Run the actual launch, button mapping, mouse pilot and feedback timeline.
use super::{Action, Cue, HZ, Key, Session, launch, recall, tap};
use crate::flight::pilot::feed;
use cf_gameplay::flight::ceremony::rehearsal::DuelReel;
use gilrs::Button;

fn tick(s: &mut Session, cues: &mut Vec<Cue>) {
    s.advance(1. / f64::from(HZ), 16. / 9., |cue, _, _| cues.push(cue));
}

#[test]
fn a_neutral_launch_keeps_the_earned_turn_even_with_fly_to_aim() -> Result<(), &'static str> {
    let mut aim = Session::default();
    let mut free = Session::default();
    let reel = DuelReel::Check;
    for s in [&mut aim, &mut free] {
        s.resume_journey(reel.start().0);
        s.camera.elevation = 0.127;
    }
    free.records.free_look = true;
    assert!(aim.mouse_aim() && !free.mouse_aim());
    let mut cues = Vec::new();
    for t in 0..reel.start().1 {
        let (input, strike) = reel.input(t, aim.night.as_ref().ok_or("no square")?, &aim.game);
        for s in [&mut aim, &mut free] {
            feed(s, input, false);
            if strike {
                tap(s, Key::KeyJ);
            }
            tick(s, &mut cues);
        }
        if strike {
            assert_eq!(cues.iter().filter(|&&cue| cue == Cue::Check).count(), 2);
            // Release the ground stick. An automatic forward command from
            // the view must not be interpreted as steering off this arc.
            let mut feet = Vec::new();
            for s in [&mut aim, &mut free] {
                feed(s, Default::default(), false);
                launch(s);
                for _ in 0..12 {
                    tick(s, &mut cues);
                }
                assert!(s.game.slipping());
                feet.push(s.game.pose.feet);
            }
            assert!(
                feet[0].distance(feet[1]) < 0.01,
                "Fly to aim abandoned the neutral turn: {feet:?}"
            );
            assert!(!cues.contains(&Cue::Answer));
            return Ok(());
        }
    }
    Err("Did not reach the sleeve window")
}

#[test]
fn one_scout_moves_the_charge_and_returns_on_the_same_call_with_rebound_buttons()
-> Result<(), &'static str> {
    for pad in [false, true] {
        let mut s = Session::default();
        s.resume_journey(DuelReel::Feint.start().0);
        assert!(s.mouse_aim());
        let mut heard = Vec::new();
        let mut lane = None;
        if pad {
            assert!(s.keys.bind_pad(3, Button::LeftTrigger));
        }
        launch(&mut s);
        for t in 0..300 {
            match t {
                116 => {
                    s.key(Key::AltLeft, true);
                    if pad {
                        for down in [true, false] {
                            s.queue(Action::Button(s.keys.button(Button::LeftTrigger), down), 0.);
                        }
                    } else {
                        tap(&mut s, Key::KeyQ);
                    }
                }
                160 => {
                    s.key(Key::AltLeft, false);
                    s.key(Key::KeyW, true);
                    s.key(Key::KeyA, true);
                }
                211 if pad => {
                    let call = Button::RightTrigger;
                    assert_eq!(s.keys.button(call), Button::LeftTrigger);
                    for down in [true, false] {
                        s.queue(Action::Button(s.keys.button(call), down), 0.);
                    }
                }
                211 => recall(&mut s),
                _ => {}
            }
            tick(&mut s, &mut heard);
            if t == 130 {
                assert!(s.game.feint_group().is_some());
            }
            let ox = s
                .night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .ok_or("lost the Ox")?;
            if ox.feint_age().is_finite() {
                let x = ox.cutoff();
                assert_eq!(
                    x,
                    *lane.get_or_insert(x),
                    "charge followed the player after commitment"
                );
            }
        }
        assert!(
            lane.is_some_and(|x| x.abs() > 1.),
            "no readable turn: {lane:?} {heard:?}"
        );
        assert_eq!(heard.iter().filter(|&&c| c == Cue::Feint).count(), 1);
        assert_eq!(heard.iter().filter(|&&c| c == Cue::Recall).count(), 1);
        assert_eq!(s.game.home(), 3);
        assert!(s.game.feint_group().is_none());
    }
    Ok(())
}

#[test]
fn climbing_and_level_check_exits_keep_flight_speed_through_the_handoff() -> Result<(), &'static str>
{
    let reel = DuelReel::Check;
    for elevation in [0.127, -0.30] {
        let mut s = Session::default();
        s.resume_journey(reel.start().0);
        let mut cues = Vec::new();
        for t in 0..reel.start().1 {
            let (input, strike) = reel.input(t, s.night.as_ref().ok_or("no square")?, &s.game);
            feed(&mut s, input, strike);
            tick(&mut s, &mut cues);
            if strike {
                break;
            }
        }
        assert!(cues.contains(&Cue::Check));
        s.camera.elevation = elevation;
        feed(&mut s, Default::default(), false);
        launch(&mut s);
        for t in 0..36 {
            tick(&mut s, &mut cues);
            let speed = s.game.pose.horizontal_speed();
            assert!(
                t < 12 || speed > 17.,
                "elevation {elevation}, tick {t}, speed {speed}"
            );
        }
        assert!(s.game.slipping() && !s.game.rounding_shoulder());
        assert_eq!(s.notice(), Some("Step met"));
        assert!(s.game.pose.horizontal_speed() > 19.);
        assert_eq!(s.game.pose.velocity.y > 1., elevation < 0.);
    }
    Ok(())
}

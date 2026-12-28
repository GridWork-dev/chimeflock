//! The heading and the one key beneath the dancer describe the same step.
//! Use the last scored pose, even if this redraw is between simulation ticks.
use super::{Answer, FlightKeys, Session};
use crate::flight::practice::Practice;
use cf_gameplay::flight::{
    OX, RADIUS,
    drill::{Phase, ReturnCue},
};

pub(super) fn lesson<'a>(
    s: &Session,
    trial: &Practice,
    k: &'a FlightKeys,
) -> (&'static str, (&'a str, &'a str)) {
    let d = &trial.drill;
    let p = s.game.pose;
    let look = if s.pad { "Right stick" } else { "Mouse" };
    let steer = if s.mouse_aim() { look } else { &k.steer };
    let find = (look, "Find the next bell");
    let charge = (
        k.grip,
        if s.gesture.wind >= 1. {
            "Release to launch"
        } else {
            "Hold for speed, release to fly"
        },
    );
    if d.answer == Answer::Loose {
        // The lens carries the strike and the key moves beside the mask.
        // The heading stays true for the stage without timing the press.
        let move_in = if s.gesture.charging() {
            charge
        } else if s.game.slipping() {
            (steer, "Aim for the rim")
        } else {
            (k.steer.as_str(), "Move closer")
        };
        return if crate::flight::guidance::lens::strike(s).is_some() {
            ("Catch the loose bell", move_in)
        } else {
            ("Close in on the loose bell", move_in)
        };
    }
    if d.phase == Phase::Recover {
        let title = if d.answer == Answer::Interrupt {
            "The Ox bows"
        } else {
            "Watch the other shoulder"
        };
        return (title, if s.gesture.charging() { charge } else { find });
    }
    if d.phase == Phase::Pulse {
        if d.hit {
            return ("Regain your footing", (&k.steer, "Run on"));
        }
        let radial = (p.feet - OX).with_y(0.);
        let gap = radial.length() - d.radius;
        if gap < -RADIUS {
            return ("Watch the other shoulder", find);
        }
        // At the starting mark a jump on emission lands before the
        // crest arrives. Use its observed speed and the runner's heading.
        if s.game.grounded() && !s.gesture.charging() {
            let outward = p.velocity.dot(radial.normalize_or_zero());
            let closing = d.radius / d.time.max(cf_gameplay::flight::DT) - outward;
            if gap - RADIUS > closing * 0.46 {
                return ("Watch for the wave", (&k.steer, "Move clear"));
            }
        }
        let cross = if s.gesture.charging() {
            (k.grip, "Release to fly")
        } else if s.game.slipping() {
            (if s.mouse_aim() { look } else { k.rise }, "Climb")
        } else if s.game.grounded() {
            (k.rise, "Jump the wave")
        } else {
            (k.steer.as_str(), "Steer clear")
        };
        return ("Cross the wave", cross);
    }
    if d.can_interrupt() {
        return (
            "Stay aloft for the last group",
            (&k.steer, "Steer the return"),
        );
    }
    if s.gesture.charging() {
        return ("Line up your flight", charge);
    }
    if matches!(d.answer, Answer::Ring | Answer::Rescue) {
        return ("Watch for the wave", (&k.steer, "Move clear"));
    }
    // The call is committed even if the opening arc is still playing.
    if !s.game.slipping() || !s.gesture.flying() {
        return if s.game.home() < 3 {
            ("Guide the flock home", (&k.steer, "Steer the return"))
        } else {
            // Wait for every group. A late graze earns a real rescue and
            // must take precedence over advice for the next approach.
            let title = match trial.last_call {
                Some(ReturnCue::Prepare(_) | ReturnCue::Spread) => "Wait for the bell to open",
                Some(ReturnCue::Turn) => "Call sooner on the next pass",
                Some(ReturnCue::LineUp) => "Fly closer to the rim",
                Some(ReturnCue::Recall) => "Hold your line on the return",
                None => "Fly past the lit bell",
            };
            (title, k.takeoff())
        };
    }

    match trial.effects.return_cue {
        ReturnCue::Spread => ("Give the flock room to trail", (steer, "Aim past the bell")),
        ReturnCue::Prepare(_) => ("Watch the bell open", (steer, "Hold your line")),
        ReturnCue::Recall => ("Recall through the bell", k.recall()),
        ReturnCue::Turn => ("Turn back to the bell", (k.focus, "Face bell")),
        ReturnCue::LineUp => ("Fly past the lit bell", (steer, "Line up with the bell")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::HZ;
    use winit::keyboard::KeyCode as Key;

    fn tick(s: &mut Session) {
        s.advance(1. / f64::from(HZ), 16. / 9., |_, _, _| {});
    }

    fn tap(s: &mut Session, key: Key) {
        s.key(key, true);
        s.key(key, false);
    }

    fn approach(yaw: f32, brake: bool) -> Session {
        let mut s = Session::default();
        tap(&mut s, Key::Digit2);
        s.mouse_look(glam::vec2(yaw, 0.), 0.);
        if brake {
            s.key(Key::AltLeft, true);
            s.key(Key::KeyW, true);
        }
        tap(&mut s, Key::ShiftLeft);
        s
    }

    fn exercise(s: &Session) -> Result<&Practice, &'static str> {
        s.practice.as_ref().ok_or("Missing exercise")
    }

    fn call(s: &mut Session) -> Result<Answer, &'static str> {
        tap(s, Key::KeyK);
        for _ in 0..94 {
            tick(s);
        }
        Ok(exercise(s)?.drill.answer)
    }

    #[test]
    fn blocked_and_wide_lines_get_steering_advice_without_a_false_opening()
    -> Result<(), &'static str> {
        for (yaw, ticks) in [(-0.115, 91), (0.14, 114)] {
            let mut s = approach(yaw, false);
            let keys = FlightKeys::new(&s);
            for _ in 0..ticks {
                tick(&mut s);
                let cue = exercise(&s)?.effects.return_cue;
                assert!(!matches!(cue, ReturnCue::Prepare(_) | ReturnCue::Recall));
            }
            assert_eq!(call(&mut s)?, Answer::None);
            assert_eq!(
                lesson(&s, exercise(&s)?, &keys),
                ("Fly closer to the rim", keys.takeoff())
            );
        }
        Ok(())
    }

    #[test]
    fn the_inside_group_can_ring_from_an_oblique_pass() -> Result<(), &'static str> {
        let mut s = approach(0.065, false);
        let mut setup = false;
        for _ in 0..87 {
            tick(&mut s);
            let cue = exercise(&s)?.effects.return_cue;
            if setup {
                assert!(
                    matches!(cue, ReturnCue::Prepare(_) | ReturnCue::Recall),
                    "preparation blinked off"
                );
            }
            setup |= matches!(cue, ReturnCue::Prepare(_));
        }
        assert_eq!(exercise(&s)?.effects.return_cue, ReturnCue::Recall);
        assert!(setup);
        assert_eq!(call(&mut s)?, Answer::Interrupt);
        Ok(())
    }

    #[test]
    fn steering_can_move_a_short_opening_between_probes_or_past_the_mask()
    -> Result<(), &'static str> {
        for (shift, delta, opens) in [(70, 0.01, 84), (76, 0.03, 84), (91, -0.01, 92)] {
            let mut s = approach(0.054, false);
            for t in 1..=opens {
                if t == shift {
                    s.mouse_look(glam::vec2(delta, 0.), 0.);
                }
                tick(&mut s);
                let cue = exercise(&s)?.effects.return_cue;
                if t == opens {
                    assert_eq!(cue, ReturnCue::Recall);
                } else if t >= shift {
                    assert!(
                        matches!(cue, ReturnCue::Prepare(_)),
                        "turn {shift}, tick {t}: {cue:?}"
                    );
                }
            }
            assert_eq!(call(&mut s)?, Answer::Interrupt);
        }
        Ok(())
    }

    #[test]
    fn the_first_braked_invitation_rings_with_walk_held() -> Result<(), &'static str> {
        for yaw in [0.03, 0.08] {
            let mut s = approach(yaw, true);
            let mut prepared = false;
            for _ in 0..425 {
                tick(&mut s);
                match exercise(&s)?.effects.return_cue {
                    ReturnCue::Prepare(_) => prepared = true,
                    ReturnCue::Recall => break,
                    cue => assert!(!prepared, "Interrupted setup at {yaw} by {cue:?}"),
                }
            }
            assert!(prepared);
            assert_eq!(exercise(&s)?.effects.return_cue, ReturnCue::Recall);
            assert_eq!(call(&mut s)?, Answer::Interrupt);
        }
        Ok(())
    }

    #[test]
    fn practice_stops_offering_a_clean_return_before_a_graze() -> Result<(), &'static str> {
        for (draw, first, last) in [(0, 71, 97), (60, 61, 86)] {
            for delay in [-15, 0, last - first, last - first + 1, 30, 36] {
                let mut s = Session::default();
                tap(&mut s, Key::Digit2);
                s.key(Key::ShiftLeft, true);
                for _ in 0..draw {
                    tick(&mut s);
                }
                s.key(Key::ShiftLeft, false);
                let keys = FlightKeys::new(&s);
                for t in 1..=first + delay {
                    tick(&mut s);
                    let trial = s.practice.as_ref().ok_or("Missing exercise")?;
                    let (title, action) = lesson(&s, trial, &keys);
                    if t == first - 1 {
                        assert_eq!(title, "Watch the bell open");
                    }
                    let clean = (first..=last).contains(&t);
                    assert_eq!(
                        title == "Recall through the bell",
                        clean,
                        "draw={draw} t={t}"
                    );
                    assert_eq!(action == keys.recall(), clean);
                }
                tap(&mut s, Key::KeyK);
                for _ in 0..90 {
                    tick(&mut s);
                }
                let trial = s.practice.as_ref().ok_or("Lost exercise")?;
                let d = &trial.drill;
                let expected = if delay < 0 || delay == 36 {
                    Answer::None
                } else if first + delay <= last {
                    Answer::Interrupt
                } else {
                    Answer::Loose
                };
                assert_eq!(d.answer, expected);
                if expected == Answer::None {
                    let correction = if delay < 0 {
                        "Wait for the bell to open"
                    } else {
                        "Call sooner on the next pass"
                    };
                    assert_eq!(lesson(&s, trial, &keys), (correction, keys.takeoff()));
                }
                // The Strike key is no longer part of the lesson. It sits
                // beside the mask, keyed on the lens signal, and falls back
                // to the strip off screen. The render test in `feedback`
                // (`practice_strike_follows_the_live_sleeve_even_between_redraws`)
                // checks both, and fails if the lesson names it again.
            }
        }
        Ok(())
    }
}

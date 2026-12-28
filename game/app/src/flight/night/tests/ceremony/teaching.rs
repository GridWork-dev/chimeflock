//! The same fixed steps that settle a pass must give the right correction
//! and place the two audible stamps under the feet that made them.
use super::*;
use cf_gameplay::flight::{Flight, Input};
use glam::{Vec2, vec3};

fn square(lesson: Lesson) -> Session {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        lesson,
        ..Progress::default()
    });
    s
}

#[test]
fn stamps_follow_the_two_feet_even_when_a_check_is_unavailable() -> Result<(), &'static str> {
    for lead in [-1., 1.] {
        for yaw in [0., std::f32::consts::PI] {
            let mut s = square(Lesson::Charge);
            s.game = Flight::at(vec3(0., 0., 12.), yaw, Place::Square.court());
            s.night
                .as_mut()
                .and_then(|n| n.ox.as_mut())
                .ok_or("Missing Ox")?
                .lead = lead;
            let mut pans = Vec::new();
            for t in 0..100 {
                // Both stamps fall within the cooldown of an early swing.
                s.travel(
                    Input {
                        yaw,
                        ..Input::default()
                    },
                    matches!(t, 22 | 70),
                    false,
                    &mut |cue, _, pan| {
                        if cue == Cue::Plant {
                            pans.push(pan);
                        }
                    },
                );
            }
            assert_eq!(pans.len(), 2);
            let side = lead * yaw.cos();
            assert!(
                pans[0] * side < -0.1 && pans[1] * side > 0.1,
                "lead {lead} yaw {yaw} pans {pans:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_missed_sweep_names_the_unfinished_half_on_both_passes() -> Result<(), &'static str> {
    // Replay the same north approach as the gameplay crossing test. At
    // tick 59 the flock rings but the mask turns short. A held slip
    // crosses the sweep without bringing a single group back.
    for lesson in [Lesson::Sweep, Lesson::Final] {
        for (release, tip) in [
            (Some(59), "The bell rang. Keep flying past it."),
            (None, "You crossed. Recall through the far bell."),
        ] {
            let mut s = square(Lesson::Sweep);
            let o = s
                .night
                .as_mut()
                .and_then(|n| n.ox.as_mut())
                .ok_or("Missing Ox")?;
            o.lesson = lesson;
            o.linked = lesson == Lesson::Final;
            s.game = Flight::at(vec3(-2.6, 0., -16.), 0., Place::Square.court());
            advance(&mut s, 216);
            assert_eq!(ox(&s)?.phase, Phase::Sweep);
            for t in 0..540 {
                let held = release.is_none_or(|end| t < end);
                let input = Input {
                    launch: t == 0,
                    held,
                    land: release == Some(t),
                    movement: if held { -Vec2::Y } else { Vec2::Y },
                    ..Input::default()
                };
                s.travel(input, false, false, &mut |_, _, _| {});
            }
            let o = ox(&s)?;
            assert_eq!((o.phase, o.misses), (Phase::Recover, 1));
            assert_eq!(
                (o.answered, o.crossed),
                (release.is_some(), release.is_none())
            );
            assert_eq!(s.notice(), Some(tip), "{lesson:?} {release:?}");
        }
    }
    Ok(())
}

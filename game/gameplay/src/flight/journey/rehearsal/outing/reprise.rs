//! Three returns to the hall, starting at the ferry doors. The same plays
//! drive the viewer and the tests. None set a pose or advance a story beat.
use super::{Flight, Hall, Input, Journey, OutingReel, Vec3, pull, vec2, walk};
use crate::flight::journey::opera::{Act, reprise::*};

fn approach(g: &Flight, target: Vec3, launch: bool) -> Input {
    let d = target - g.pose.center();
    Input {
        launch,
        held: true,
        hover: true,
        movement: vec2(d.x, -d.z) * 0.36,
        lift: d.y * 0.52,
        ..Input::default()
    }
}

pub(super) fn race(tick: u16, n: &Journey, g: &Flight) -> (Input, bool) {
    if tick < 130 {
        return (walk(g.pose.feet, START, 1.), tick == 110);
    }
    let gates = match n.hall.act {
        Act::Ready => 0,
        Act::Race { gates, .. } => gates,
        _ => return (Input::default(), false),
    };
    let mut input = if let Some(&target) = GATES.get(usize::from(gates)) {
        let mut i = approach(g, target - Vec3::Z * 0.85, tick == 130);
        i.movement = i.movement.clamp_length_max(0.66);
        i
    } else {
        let mut i = approach(g, FINISH + Vec3::Y * 2., false);
        if (g.pose.feet - FINISH).with_y(0.).length() < 0.6 {
            i.land = true;
            i.held = false;
        }
        i
    };
    input.hover = false;
    (input, false)
}

pub(super) fn spider(tick: u16, n: &Journey, g: &Flight) -> Input {
    if !(12..517).contains(&tick) || matches!(n.hall.act, Act::Reel) || n.progress.outing.silk {
        return Input::default();
    }
    let target = if n.hall.act == Act::Braced {
        TURN
    } else {
        CRADLE
    };
    let mut i = approach(g, target, tick == 12);
    i.feint = tick == 213;
    i
}

/// Show an early recall, then fly back to the same cradle. No restart
/// between casts, and no special permission to score the second one.
pub(super) fn rematch(tick: u16, n: &Journey, g: &Flight) -> (Input, bool) {
    let first = tick < 672;
    let t = if first { tick } else { tick - 660 };
    // The first cast misses the opening. Fly back from the real landing,
    // then wait through a pull and release on the next open beat.
    let recall = if first {
        t >= 498
    } else {
        t >= 620 && n.hall.stitch_ready
    };
    if t < 12 || recall || n.hall.act == Act::Reel || t > 495 && n.hall.act == Act::Idle {
        return (Input::default(), false);
    }
    let target = if n.hall.act == Act::Braced {
        TURN
    } else {
        CRADLE
    };
    let mut input = approach(g, target, t == 12);
    input.feint = t == 220;
    (input, t == 190)
}

pub(super) fn encore(tick: u16, n: &Journey, g: &Flight) -> (Input, bool) {
    if tick < 315 {
        return OutingReel::Opera.input(tick, n, g);
    }
    let input = if tick < 675 {
        pull(tick - 315, g, Hall::WEST)
    } else {
        pull(tick - 675, g, Hall::EAST)
    };
    (input, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::Species;
    use crate::flight::journey::{Chapter, OutingCue, opera::Beat};
    use Beat::*;
    use OutingReel::*;

    #[test]
    fn every_eligible_flock_can_answer_the_three_invitations() {
        for code in 0..27 {
            let groups = [1, 3, 9].map(|place| Species::ALL[code / place % 3]);
            let silk = groups.contains(&Species::Spider);
            for reel in [RainGallery, SilkSpider, Encore] {
                if reel == SilkSpider && silk {
                    continue;
                }
                let mut progress = reel.start().0.progress;
                progress.groups = groups;
                progress.outing.silk = silk;
                progress.outing.curve = true;
                let (mut n, mut g) = Journey::resume(progress);
                assert_eq!(g.groups, groups);
                for tick in 0..reel.ticks() {
                    let (input, strike) = reel.input(tick, &n, &g);
                    n.step(&mut g, input, strike);
                }
                assert!(n.progress.valid());
                assert_eq!(
                    n.progress.outing.rain_best > 0,
                    reel == RainGallery,
                    "{groups:?}"
                );
                assert_eq!(
                    n.progress.outing.silk,
                    silk || reel == SilkSpider,
                    "{groups:?}"
                );
                assert_eq!(n.progress.outing.encore, reel == Encore, "{groups:?}");
                assert!(g.grounded() && g.home() == 3);
            }
        }
    }

    #[test]
    fn three_invitations_use_the_real_hall_and_keep_the_ferry_promise() {
        for (reel, expected) in [
            (RainGallery, &[Ready, Boat, Gate(1), Gate(2), Gate(3)][..]),
            (SilkSpider, &[Cast, Braced, Mended]),
            (Encore, &[Overture, Shadow, Curtain]),
        ] {
            let (mut n, mut g) = reel.start();
            assert!(n.progress.valid());
            let mut beats = Vec::new();
            for tick in 0..reel.ticks() {
                let (input, strike) = reel.input(tick, &n, &g);
                let step = n.step(&mut g, input, strike);
                if let Some(OutingCue::Performance(beat)) = step.outing {
                    if let Landed(t) = beat {
                        assert!(step.flight.impact > 0.);
                        assert_eq!(n.progress.outing.rain_best, t);
                    } else {
                        if beat == Mended {
                            assert!(g.homing(2));
                        }
                        beats.push(beat);
                    }
                }
                assert_eq!(n.progress.outing.chapter, Chapter::Home);
                assert!(n.progress.valid());
            }
            assert_eq!(
                beats,
                expected,
                "{reel:?} {:?} {:?}",
                n.hall.act,
                g.pose.center()
            );
            assert_eq!(n.progress.outing.silk, reel == SilkSpider);
            assert_eq!(n.progress.outing.encore, reel == Encore);
            assert_eq!(n.progress.outing.rain_best > 0, reel == RainGallery);
            assert_eq!(n.hall.act, Act::Idle);
            assert!(g.grounded() && g.home() == 3);
        }
    }
}

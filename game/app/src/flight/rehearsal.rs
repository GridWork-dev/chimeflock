//! Three takes from the same mark. These inputs use the live clock, contacts,
//! camera and mixer. Reaching a named frame requires the actual exercise result.
use super::{Result, camera::View, input::Action, session::Session, sound::Cue};
use cf_gameplay::flight::{HZ, Pose, drill::Answer};
use glam::vec2;
use winit::keyboard::KeyCode as Key;

const TAKE: usize = 6 * HZ as usize;
const START: usize = 60;

#[derive(Clone, Default)]
pub(super) struct Rehearsal {
    answered: bool,
    interrupted: bool,
    dodged: bool,
    saved: bool,
    hit: bool,
}
impl Rehearsal {
    pub fn step(
        &mut self,
        s: &mut Session,
        frame: usize,
        mut play: impl FnMut(Cue, f32, f32),
    ) -> Result<(Pose, View, Option<&'static str>)> {
        let scene = frame / TAKE;
        let tick = frame % TAKE;
        let full = scene == 0;
        let rescue = scene == 2;
        if tick == 0 {
            s.key(Key::Digit2, true);
            s.tell(match scene {
                0 => "Wait for the whole flock",
                1 => "Land early and jump the wave",
                _ => "Rescue a loose bell",
            });
        }
        // Wind the first take under the opening hoof taps. The other two
        // use a quick press. All three leave the stone at the same moment.
        let wind_at = if full { 0 } else { START };
        if tick == wind_at {
            s.key(Key::ShiftLeft, true);
        }
        if tick == START {
            s.key(Key::KeyW, true);
            s.key(Key::ShiftLeft, false);
        }
        if tick == START + if full { 82 } else { 80 } {
            s.queue(Action::RightMouse(true), 0.);
            s.queue(Action::RightMouse(false), 0.);
            if !full {
                s.key(Key::KeyE, true);
            }
            if rescue {
                s.key(Key::KeyW, false);
            }
        }
        if tick == START + if full { 156 } else { 111 } {
            s.key(Key::KeyW, false);
        }
        if rescue && tick == START + 162 {
            s.queue(Action::Strike, 0.);
        }
        if scene == 1 && tick == 604 {
            s.key(Key::Space, true);
        }
        if scene == 1 && tick == 605 {
            s.key(Key::Space, false);
        }
        // Turn back toward the leading shoulder after clearing it.
        let orbit = if rescue {
            1.48
        } else if full {
            2.72
        } else {
            2.22
        };
        let progress = |n: usize| {
            let x = (n.saturating_sub(START + 190) as f32 / 188.).min(1.);
            x * x * (3. - 2. * x)
        };
        let step = progress(tick + 1) - progress(tick);
        s.mouse_look(vec2(-orbit, -0.07) * step, 0.);
        let (pose, view) = s.advance(1. / f64::from(HZ), 16. / 9., |cue, w, pan| {
            match cue {
                Cue::Answer if scene == 1 => self.answered = true,
                Cue::Interrupt if full => self.interrupted = true,
                Cue::Strike if rescue => self.saved = true,
                Cue::Stumble if rescue => self.hit = true,
                _ => {}
            }
            play(cue, w, pan);
        });
        let p = s.practice.as_ref().ok_or("Missing practice rig")?;
        if tick == TAKE - 1 {
            let correct = match scene {
                0 => p.interrupts == 1 && self.interrupted,
                1 => {
                    self.dodged = !p.drill.hit
                        && p.drill.radius
                            > (pose.feet - cf_gameplay::flight::OX).with_y(0.).length();
                    self.answered && self.dodged && p.drill.answer == Answer::Ring
                }
                _ => self.saved && self.hit && p.drill.answer == Answer::Rescue,
            };
            if p.rings != 1 || !correct {
                return Err(format!(
                    "Unexpected exchange on take {}: {:?}, hit {}",
                    scene + 1,
                    p.drill.answer,
                    p.drill.hit
                )
                .into());
            }
        }
        let shot = match (scene, tick.checked_sub(START)) {
            (0, Some(0)) => Some("practice"),
            (0, Some(72)) => Some("approach"),
            (0, Some(110)) => Some("answered"),
            (0, Some(147)) => Some("interrupt"),
            (1, Some(138)) => Some("late"),
            (1, Some(581)) => Some("clear"),
            (2, Some(144)) => Some("loose"),
            (2, Some(175)) => Some("rescue"),
            (2, Some(570)) => Some("wave"),
            _ => None,
        };
        Ok((pose, view, shot))
    }
}
/// Replay the same invitation twice for the turn study, the HUD and
/// the contact timing test. No warp to a stop or prefilled bell state.
pub(super) fn return_line(s: &mut Session, tick: usize, bank: bool) {
    use cf_gameplay::flight::journey::{Place, Progress};
    if tick == 0 {
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            ..Progress::default()
        });
    }
    // Leave from the same mark as the float swings back across the lane.
    let Some(t) = tick.checked_sub(657) else {
        return;
    };
    if t == 0 {
        s.key(Key::KeyW, true);
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
    }
    if bank {
        match t {
            0 => s.key(Key::KeyD, true),
            28 => s.key(Key::KeyD, false),
            44 => s.key(Key::KeyA, true),
            72 => s.key(Key::KeyA, false),
            _ => {}
        }
    }
    if t == if bank { 132 } else { 112 } {
        s.queue(Action::RightMouse(true), 0.);
        s.queue(Action::RightMouse(false), 0.);
    }
    if t == 243 {
        s.key(Key::KeyW, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_distinct_passes_ring_once_each() -> Result<()> {
        let mut takes = Rehearsal::default();
        let mut session = Session::default();
        let mut captured = std::collections::BTreeSet::new();
        let mut bells = 0;
        let mut plants = 0;
        let mut gestures = Vec::new();
        for tick in 0..super::super::route::TICKS {
            let (_, _, shot) = takes.step(&mut session, tick, |c, _, _| {
                if matches!(c, Cue::LaunchReady | Cue::Split | Cue::Recall) {
                    gestures.push((tick / TAKE, c));
                }
                plants += usize::from(c == Cue::Plant);
                bells += usize::from(c == Cue::Answer)
            })?;
            if let Some(name) = shot {
                assert!(captured.insert(name));
                let drill = &session.practice.as_ref().ok_or("No bell")?.drill;
                match name {
                    "answered" => assert!(drill.can_interrupt()),
                    "loose" => assert_eq!(drill.answer, Answer::Loose),
                    "late" => assert!(session.game.grounded() && drill.answer == Answer::Ring),
                    "rescue" => assert_eq!(drill.answer, Answer::Rescue),
                    _ => {}
                }
            }
        }
        assert_eq!(
            gestures,
            [
                (0, Cue::LaunchReady),
                (0, Cue::Split),
                (0, Cue::Recall),
                (1, Cue::Split),
                (1, Cue::Recall),
                (2, Cue::Split),
                (2, Cue::Recall),
            ]
        );
        assert_eq!(bells, 3);
        assert_eq!(
            plants, 4,
            "only the two uninterrupted takes wind up the wave"
        );
        assert_eq!(captured.len(), 9);
        assert!(takes.answered && takes.interrupted && takes.dodged && takes.saved && takes.hit);
        Ok(())
    }
}

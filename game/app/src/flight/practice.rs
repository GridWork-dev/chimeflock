//! Presentation of an optional exchange. Contacts and recovery stay in gameplay.
use super::{
    guardian::{PLANTS, practice_hoof},
    resonance::Resonance,
    sound::Cue,
};
use cf_gameplay::flight::{
    Events, Flight, Input, OX, Pose, Release,
    drill::{Answer, Drill, Feedback, Phase, ReturnCue},
};
use glam::{Quat, Vec3};

#[derive(Clone, Default)]
pub(super) struct Practice {
    pub drill: Drill,
    pub effects: Resonance,
    /// The invitation visible when an unanswered call began.
    pub last_call: Option<ReturnCue>,
    /// A turn only means "too late" if this pass had an opening.
    had_window: bool,
    pub rings: u32,
    pub interrupts: u32,
}
impl Practice {
    pub fn step(
        &mut self,
        game: &mut Flight,
        before: Pose,
        events: Events,
        strike: bool,
        (input, returning): (Input, Release),
        mut play: impl FnMut(Cue, f32, f32),
    ) -> Feedback {
        let first = game.ticks == 1;
        let before_time = self.drill.time;
        // The exercise follows the tuning its flight started with.
        self.drill.feel = game.feel;
        let feedback = self.drill.step(before, game.pose, events, strike);
        feedback.apply_hit(game);
        if events.split || self.drill.phase != Phase::Windup || self.drill.answer != Answer::None {
            self.last_call = None;
        } else if events.recall && !feedback.short_call {
            self.last_call = Some(match self.effects.return_cue {
                ReturnCue::Turn if !self.had_window => ReturnCue::LineUp,
                cue => cue,
            });
        }
        self.effects.step(game.pose, &self.drill, feedback);
        self.effects.return_cue =
            self.drill
                .return_cue(game, input, returning, self.effects.return_cue);
        self.had_window = match self.effects.return_cue {
            ReturnCue::Recall => true,
            ReturnCue::Turn => self.had_window,
            _ => false,
        };
        // Use the listener's right vector, including when flying backwards.
        let right = Quat::from_rotation_y(input.yaw) * Vec3::X;
        let pan_at = |at: Vec3| ((at - game.pose.center()).dot(right) * 0.17).clamp(-0.87, 0.87);
        let pan = pan_at(self.drill.target(game.pose.time));
        if first || feedback.ready {
            play(Cue::Hoof, 0.94, pan_at(OX));
        }
        if self.drill.phase == Phase::Windup {
            for (i, mark) in PLANTS.into_iter().enumerate() {
                if before_time < mark && self.drill.time >= mark {
                    let foot = if i == 0 {
                        -self.drill.side
                    } else {
                        self.drill.side
                    };
                    play(
                        Cue::Plant,
                        if i == 0 { 0.64 } else { 0.94 },
                        pan_at(practice_hoof(&self.drill, foot)),
                    );
                }
            }
        }
        if feedback.graze {
            play(Cue::Graze, 0.96, pan);
        }
        if feedback.rescue {
            play(Cue::Strike, 0.86, pan);
        }
        if feedback.ring {
            self.rings += 1;
            play(Cue::Answer, 0.85, pan);
        }
        if feedback.interrupt {
            self.interrupts += 1;
            play(Cue::Interrupt, 0.94, pan);
        }
        if feedback.pulse {
            play(Cue::Pulse, 1., pan_at(OX) * 0.43);
        }
        if feedback.hit {
            play(Cue::Stumble, 1., 0.);
        }
        feedback
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::{HZ, drill::practice_flight};
    use std::f32::consts::PI;

    #[test]
    fn each_practice_hoof_sounds_on_the_side_seen_from_the_current_lane() {
        for yaw in [0., PI] {
            let mut game = practice_flight();
            let mut practice = Practice::default();
            let mut steps = Vec::new();
            for _ in 0..5 * HZ as usize {
                let before = game.pose;
                let input = Input {
                    yaw,
                    ..Input::default()
                };
                let events = game.step(input);
                practice.step(
                    &mut game,
                    before,
                    events,
                    false,
                    (
                        input,
                        Release {
                            yaw,
                            ..Release::default()
                        },
                    ),
                    |cue, _, pan| {
                        if cue == Cue::Plant {
                            steps.push(pan);
                        }
                    },
                );
            }
            assert_eq!(steps.len(), 2);
            let direction = yaw.cos();
            let far = steps[0] * direction;
            let near = steps[1] * direction;
            assert!(
                far < near && near < 0.,
                "Both feet are to the left at the start: {steps:?} at {yaw}"
            );
        }
    }
}

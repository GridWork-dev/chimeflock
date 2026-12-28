//! Small invitations on the way to the next arch. Re-entering a place
//! resets the physical interaction. None of them restrict travel.
use super::{DT, Flight, Journey, Place, Pose, Tick};
use crate::flight::layout::{GARDEN, SQUARE, v};
use glam::{Vec3, vec3};

pub const KITE: Vec3 = v(SQUARE.place.kite);
/// The lotus favour. Its file position is upstream; the far side mirrors z.
pub const fn lotus(upstream: bool) -> Vec3 {
    let at = GARDEN.place.lotus;
    vec3(at[0], at[1], if upstream { at[2] } else { -at[2] })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Favor {
    Kite,
    Pace(u8),
    Lotus,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Favors {
    /// Seconds since the contact, for the cloth, fireworks and floating lights.
    pub kite: Option<f32>,
    pub lotus: Option<f32>,
    pub salute: Option<f32>,
    pub steps: u8,
}

impl Journey {
    pub fn kite_out(&self) -> bool {
        self.progress.place == Place::Aviary
            && self.progress.fitted
            && (!self.progress.trusted || self.progress.finished)
    }

    pub fn beside_ox(&self, p: Pose) -> bool {
        self.progress.place == Place::Square
            && self.progress.opened()
            && self.ox.is_none()
            && self.finale.is_none()
            && p.feet.distance(self.parade()) < 6.8
    }

    pub fn parade_forward(&self) -> Vec3 {
        let (x, z) = self.parade_yaw.sin_cos();
        vec3(x, 0., z)
    }

    fn walking_together(&self, before: Pose, p: Pose) -> bool {
        let forward = self.parade_forward();
        let flank = Vec3::Y.cross(forward);
        let step = p.feet - before.feet;
        // Keep clear of the spine. Allow a diagonal correction,
        // but the step must carry us more along the parade than across it.
        let side = (p.feet - self.parade()).dot(flank);
        side.abs() > 0.8 && step.dot(forward) > step.dot(flank).abs()
    }

    pub(super) fn visit_favors(&mut self, game: &Flight, before: Pose, tick: &mut Tick) {
        if tick.entered || self.ox.is_some() || self.broken() {
            return;
        }
        for t in [
            &mut self.favors.kite,
            &mut self.favors.lotus,
            &mut self.favors.salute,
        ]
        .into_iter()
        .flatten()
        {
            *t += DT;
        }
        let p = game.pose;
        tick.favor = match self.progress.place {
            Place::Aviary
                if self.kite_out()
                    && self.favors.kite.is_none()
                    && (game.slipping() || tick.flight.recall)
                    && p.center().distance(KITE) < 1.4 =>
            {
                self.favors.kite = Some(0.);
                Some(Favor::Kite)
            }
            Place::Canal
                if self.river_echo
                    && self.favors.lotus.is_none()
                    && Self::brush(game, before, lotus(self.progress.upstream), 1.65).is_some() =>
            {
                self.favors.lotus = Some(0.);
                Some(Favor::Lotus)
            }
            Place::Square
                if self.favors.salute.is_none()
                    && tick.flight.step
                    && game.grounded()
                    && self.beside_ox(p)
                    && self.walking_together(before, p) =>
            {
                self.favors.steps += 1;
                if self.favors.steps == 3 {
                    self.favors.salute = Some(0.);
                }
                Some(Favor::Pace(self.favors.steps))
            }
            _ => None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Input, ceremony::Lesson, journey::Progress};
    use glam::Vec2;
    use std::f32::consts::PI;

    #[test]
    fn a_salute_needs_steps_with_the_ox_instead_of_steps_away() {
        for (flank, direction) in [
            (1., Vec2::X),
            (-1., Vec2::NEG_X),
            (1., Vec2::NEG_Y),
            (1., Vec2::Y),
            (-1., Vec2::Y),
        ] {
            let (mut night, mut game) = Journey::resume(Progress {
                place: Place::Square,
                fitted: true,
                through: true,
                wins: 1,
                lesson: Lesson::Final,
                ..Progress::default()
            });
            // Start level with the ribs, walking as the procession heads north.
            night.opened_for = 0.;
            night.parade_yaw = PI + 0.33;
            game = Flight::at(night.parade() + Vec3::X * (3.2 * flank), 0., game.court);
            let mut footfalls = 0;
            let mut earned = Vec::new();
            for _ in 0..240 {
                let tick = night.step(
                    &mut game,
                    Input {
                        movement: direction * 0.18,
                        ..Input::default()
                    },
                    false,
                );
                if tick.flight.step && night.beside_ox(game.pose) {
                    footfalls += 1;
                }
                if let Some(Favor::Pace(i)) = tick.favor {
                    earned.push(i);
                }
            }
            assert!(footfalls >= 3, "{direction:?}: {footfalls} steps");
            if direction == Vec2::Y {
                assert_eq!(earned, [1, 2, 3]);
                assert!(night.favors.salute.is_some());
            } else {
                assert!(earned.is_empty(), "{direction:?}: {earned:?}");
                assert!(night.favors.salute.is_none());
            }
        }
    }
}

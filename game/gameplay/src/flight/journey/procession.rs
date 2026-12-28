//! The procession after the shared bow. The invitation and north arch
//! stay open while the lantern houses roll along the edge of the square.

use super::{DT, Flight, Journey, Vec3, ease, finale::STAGE, vec3};
use crate::flight::wrap;

/// Seconds for the Ox to walk from the stage back onto its lap.
const REJOIN: f32 = 9.;

/// The wheels run east and west, twice around for one lap of the Ox.
/// Even the left house stays clear of the entire north arch.
pub(super) fn cart(t: f32) -> Vec3 {
    vec3(12.75 - 2.85 * (t * 0.42).sin(), 0., -20.25)
}

#[derive(Clone, Copy, Debug)]
pub struct Parade {
    pub ox: Vec3,
    pub cart: Vec3,
    pub yaw: f32,
    pub metres: f32,
    pub speed: f32,
}

impl Journey {
    pub fn parade(&self) -> Vec3 {
        if self.finale.is_some() {
            return STAGE;
        }
        match self.since_dance() {
            Some(t) if t < REJOIN => STAGE.lerp(Self::route(t), ease(t / REJOIN)),
            Some(t) => Self::route(t),
            None => Self::route(self.opened_for),
        }
    }

    /// Seconds since the Ox turned away from the last dance on this visit.
    pub fn since_dance(&self) -> Option<f32> {
        self.from_stage.map(|left| self.opened_for - left)
    }

    fn route(t: f32) -> Vec3 {
        if t < 12. {
            vec3(-4.1 - 4.4 * ease(t / 9.), 0., -13. - 12. * ease(t / 12.))
        } else {
            let a = (t - 12.) * 0.21;
            vec3(-8.5 + 2.1 * a.sin(), 0., -7.5 - 17.5 * a.cos())
        }
    }

    fn parade_pose(&self) -> Parade {
        Parade {
            ox: self.parade(),
            cart: cart(self.opened_for),
            yaw: self.parade_yaw,
            metres: self.travelled,
            speed: self.parade_speed,
        }
    }

    /// The roof, passenger and planted hooves use the same fraction as the
    /// mask. Only the two fixed-step endpoints participate in collision.
    pub fn sampled_parade(&self, fraction: f32) -> Parade {
        let b = self.parade_pose();
        let Some(a) = self.previous_parade.filter(|_| !self.in_passage()) else {
            return b;
        };
        let f = fraction.clamp(0., 1.);
        Parade {
            ox: a.ox.lerp(b.ox, f),
            cart: a.cart.lerp(b.cart, f),
            yaw: a.yaw + wrap(b.yaw - a.yaw) * f,
            metres: a.metres + (b.metres - a.metres) * f,
            speed: a.speed + (b.speed - a.speed) * f,
        }
    }

    pub(super) fn advance_parade(&mut self, game: &mut Flight) {
        let previous = self.parade_pose();
        self.previous_parade = Some(previous);
        self.opened_for += DT;
        let delta = self.parade() - previous.ox;
        let distance = delta.length();
        self.travelled += distance;
        self.parade_speed += (distance / DT - self.parade_speed) * 0.12;
        if distance > 1e-5 {
            self.parade_yaw += wrap(delta.x.atan2(delta.z) - self.parade_yaw) * 0.08;
        }
        game.set_float(Some(cart(self.opened_for)));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Journey, Moment, Place, Progress, rehearsal::Tour};
    use crate::flight::{
        FLOAT_DEPTH, FLOAT_HEIGHT, FLOAT_WIDTH, Flight, Input, RADIUS, ceremony::Lesson,
    };
    use glam::{Vec2, Vec3, vec2, vec3};

    fn square(wins: u16) -> (Journey, Flight) {
        Journey::resume(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins,
            ..Progress::default()
        })
    }

    #[test]
    fn the_float_rejoins_on_the_first_stride_after_the_shared_bow() {
        let (mut n, mut g) = square(0);
        let mut tour = Tour::default();
        for _ in 0..3600 {
            let (input, strike) = tour.input(&n, &g);
            let tick = n.step(&mut g, input, strike);
            if tick.moment == Some(Moment::JoinParade) {
                break;
            }
        }
        assert!(n.ox.is_none() && n.progress.wins == 1);
        assert!(g.float_center().is_some_and(|p| p.z < n.parade().z));
        assert_eq!(g.court.solids.len(), n.scenery.solids.len() + 3);
    }

    #[test]
    fn the_roof_carries_a_rider_while_the_cart_leaves_the_arch_and_paving_clear()
    -> Result<(), &'static str> {
        let (mut n, mut g) = square(1);
        let start = g.float_center().ok_or("No cart on the return visit")?;
        g.pose.feet = start + Vec3::Y * FLOAT_HEIGHT;
        let mut excursion = 0_f32;
        let saved = n.progress;
        for _ in 0..3600 {
            let previous = n.parade();
            let tick = n.step(&mut g, Input::default(), false);
            let cart = g.float_center().ok_or("Lost the cart during a turn")?;
            excursion = excursion.max(start.distance(cart));
            assert!(
                g.grounded()
                    && g.pose
                        .feet
                        .abs_diff_eq(cart + Vec3::Y * FLOAT_HEIGHT, 0.001)
            );
            let halfway = n.sampled_parade(0.5);
            assert!(halfway.ox.abs_diff_eq(previous.lerp(n.parade(), 0.5), 1e-5));
            let soles = g.interpolated(0.5).feet;
            assert!(soles.abs_diff_eq(halfway.cart + Vec3::Y * FLOAT_HEIGHT, 0.001));
            assert_eq!(g.court.solids.len(), n.scenery.solids.len() + 3);
            assert!(cart.x - FLOAT_WIDTH * 0.5 > 4.2 + 2. * RADIUS);
            assert!(cart.x + FLOAT_WIDTH * 0.5 < 21.44 - 2. * RADIUS);
            for s in &n.scenery.solids {
                let reach = s.size() * 0.5 + vec3(FLOAT_WIDTH * 0.5, 0., FLOAT_DEPTH * 0.5);
                let d = (s.center() - cart).abs();
                assert!(d.x > reach.x + RADIUS || d.z > reach.z + RADIUS);
            }
            assert_eq!(n.progress, saved);
            assert!(tick.favor.is_none() && !tick.flight.step);
        }
        assert!(excursion > 2.);
        Ok(())
    }

    #[test]
    fn the_two_houses_block_a_runner_but_the_center_stays_open() -> Result<(), &'static str> {
        for offset in [-3., 0., 3.] {
            let (mut n, mut g) = square(1);
            let cart = g.float_center().ok_or("No cart to walk under")?;
            g.pose.feet = cart + vec3(offset, 0., 3.2);
            let mut blocked = false;
            for _ in 0..78 {
                let cart = g.float_center().ok_or("No cart during the walk")?;
                let dx = cart.x + offset - g.pose.feet.x;
                let input = Input {
                    movement: vec2(dx * 2., 1.),
                    ..Input::default()
                };
                let tick = n.step(&mut g, input, false);
                blocked |= tick.flight.wall.is_some();
                assert_eq!(n.mask, 3);
            }
            assert_eq!(blocked, offset != 0.);
            if blocked {
                assert!(g.pose.feet.z >= cart.z + FLOAT_DEPTH * 0.5 + RADIUS - 0.001);
            } else {
                assert!(g.pose.feet.z < cart.z - FLOAT_DEPTH * 0.5);
            }
        }
        Ok(())
    }

    #[test]
    fn taking_the_rematch_in_flight_keeps_the_first_return_playable() -> Result<(), &'static str> {
        for wins in [1, 2] {
            let (mut n, mut g) = square(wins);
            for t in 0..200 {
                let invite = n.invitation(g.pose);
                let tick = n.step(
                    &mut g,
                    Input {
                        movement: Vec2::Y,
                        launch: t == 0,
                        held: true,
                        ..Input::default()
                    },
                    invite,
                );
                if tick.moment == Some(Moment::Rematch) {
                    break;
                }
            }
            let o =
                n.ox.as_ref()
                    .ok_or("Invitation did not start the rematch")?;
            assert!(
                g.slipping() && !o.is_set_up(g.pose),
                "entry alone is not a line"
            );
            let mut cued = false;
            let mut called = false;
            let mut answer = false;
            for _ in 0..260 {
                let o = n.ox.as_ref().ok_or("Lost the rematch")?;
                cued |= o.release_now();
                let (input, strike) = crate::flight::ceremony::rehearsal::pilot(o, &g);
                let tick = n.step(&mut g, input, strike);
                assert!(
                    !tick.flight.split,
                    "the first pass must work without a second launch"
                );
                assert!(
                    !tick.bell.short_call,
                    "the approach to the first bell did not count"
                );
                called |= tick.flight.recall;
                if tick.bell.ring {
                    answer = true;
                    break;
                }
            }
            assert!(
                cued && called && answer,
                "wins={wins}: cue={cued} recall={called} answer={answer}"
            );
        }
        Ok(())
    }

    #[test]
    fn walking_through_the_invitation_keeps_the_arch_free_and_a_rematch_replaces_the_cart() {
        for replay in [false, true] {
            let (mut n, mut g) = square(1);
            let mut invited = false;
            for _ in 0..850 {
                invited |= n.invitation(g.pose);
                let tick = n.step(
                    &mut g,
                    Input {
                        movement: Vec2::Y,
                        ..Input::default()
                    },
                    invited && replay,
                );
                assert!(tick.flight.wall.is_none());
                if tick.entered || tick.moment == Some(Moment::Rematch) {
                    break;
                }
            }
            assert!(invited);
            if replay {
                assert!(
                    n.ox.as_ref()
                        .is_some_and(|o| Some(o.float()) == g.float_center())
                );
                assert_eq!(g.court.solids.len(), n.scenery.solids.len() + 3);
            } else {
                assert_eq!(n.progress.place, Place::Garden);
                assert!(g.float_center().is_none());
            }
        }
    }
}

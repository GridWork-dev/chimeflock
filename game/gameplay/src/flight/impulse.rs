//! Takeoff and glide impulses. Ordinary inputs keep the base movement curve.
use super::{DT, Events, Flight, Input, ease, feel, seconds};
use glam::Vec3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Impulse {
    #[default]
    None,
    /// Release with forward momentum while the groups are still behind.
    Carry,
    /// A single takeoff, from a quick press (zero) to full wind-up (one).
    Launch(f32),
    /// A new downstroke in an ongoing slip.
    Beat,
}

impl Impulse {
    /// Match choreography and lighting to the lifetime of an accepted push.
    pub fn progress(self, age: f32) -> f32 {
        if self == Self::None {
            return 1.;
        }
        (age / (f32::from(self.duration()) * DT)).clamp(0., 1.)
    }

    fn duration(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Carry => seconds(0.25),
            Self::Launch(_) => seconds(0.45),
            Self::Beat => seconds(0.30),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Pulse {
    active: Impulse,
    tick: u16,
    launch: Impulse,
    carry: bool,
    coast: u8,
}

impl Flight {
    /// Age belongs to the actual movement, including after a buffered split.
    pub fn pulse(&self) -> Option<(Impulse, f32)> {
        let p = &self.pulse;
        (p.active != Impulse::None).then_some((p.active, f32::from(p.tick) * DT))
    }

    pub(super) fn update_pulse(&mut self, c: Input, e: Events) {
        let airborne = self.slipping() && !self.recall_pending;
        let p = &mut self.pulse;
        // Expire the old wingbeat before accepting this tick's release.
        if p.active != Impulse::None {
            p.tick += 1;
            if p.tick >= p.active.duration() {
                p.finish();
            }
        }
        p.coast = if !c.coast
            || c.hover
            || c.movement.length_squared() >= 0.18_f32.powi(2)
            || e.split
            || c.land
        {
            0
        } else if e.recall && !e.short_slip {
            17
        } else {
            p.coast.saturating_sub(1)
        };
        if c.land {
            *p = Pulse::default();
            return;
        }
        // Requests travel with their existing input buffers. Nothing
        // changes velocity until a takeoff or recall actually happens.
        if c.cancel_launch {
            p.launch = Impulse::None;
        } else if c.launch && (e.split || self.launches > 0) {
            p.launch = match c.impulse {
                Impulse::Launch(w) if w.is_finite() => Impulse::Launch(w.clamp(0., 1.)),
                _ => Impulse::None,
            };
        }
        if c.impulse == Impulse::Carry && !c.held && (self.recall_pending || e.recall) {
            p.carry = true;
        }

        p.active = if e.split {
            std::mem::take(&mut p.launch)
        } else if e.recall {
            if std::mem::take(&mut p.carry) {
                Impulse::Carry
            } else {
                Impulse::None
            }
        } else if c.impulse == Impulse::Beat && airborne && p.active == Impulse::None {
            Impulse::Beat
        } else {
            return;
        };
        p.tick = 0;
    }
}

impl Pulse {
    /// Keep the next queued takeoff when the current glide touches down.
    pub(super) fn finish(&mut self) {
        self.active = Impulse::None;
        self.coast = 0;
        self.tick = 0;
    }

    /// Extra metres per second at the wing. Build to the downstroke and
    /// feather out through the same bank and vertical damping as a normal slip.
    pub(super) fn thrust(&self, l: &feel::Launch) -> f32 {
        let peak = match self.active {
            Impulse::Launch(w) => l.thrust + l.windup_thrust * w,
            Impulse::Beat => l.beat_thrust,
            _ => return 0.,
        };
        let t = f32::from(self.tick + 1) / f32::from(self.active.duration());
        peak * ease(t / 0.11) * (1. - ease((t - 0.32) / 0.68))
    }

    pub(super) fn coast_weight(&self) -> f32 {
        ease(f32::from(self.coast) * 0.25)
    }

    fn glide_weight(&self) -> f32 {
        if self.active != Impulse::Carry {
            return 0.;
        }
        let t = f32::from(self.tick) * DT;
        1. - ease((t - 0.095) / 0.155)
    }

    /// The open cloak catches the air on a fast, shallow pass. The body
    /// keeps descending, and a dive or collision can still cut it short.
    pub(super) fn gravity_scale(&self, velocity: Vec3) -> f32 {
        if self.active != Impulse::Carry {
            return 1.;
        }
        let airspeed = ease(velocity.with_y(0.).length() / 16.);
        let shallow = ease((velocity.y + 2.) / 1.4);
        1. - 0.86 * self.glide_weight() * airspeed * shallow
    }

    /// Keep the actual heading when no key is down. The glide follows
    /// a player's turn, and cannot restore speed lost against a wall.
    pub(super) fn glide(&self, direction: Vec3, velocity: Vec3, normal: Vec3, fly: f32) -> Vec3 {
        if self.active != Impulse::Carry {
            return normal;
        }
        let heading = if direction.length_squared() < 0.0004 {
            velocity / velocity.length().max(fly)
        } else {
            direction
        };
        normal.lerp(heading * 24.5, self.glide_weight())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{CEILING, Court, Kind, OPEN_TIME, RADIUS, Solid};
    use glam::{Vec2, vec3};

    fn court() -> Flight {
        Flight::at(vec3(0., 0., 22.), 0., Court { solids: vec![] })
    }

    fn fly(start: bool, impulse: Impulse) -> Input {
        Input {
            movement: Vec2::Y,
            held: true,
            launch: start,
            impulse,
            ..Input::default()
        }
    }

    #[test]
    fn the_compulsory_opening_is_a_short_call_even_after_a_fast_dive() {
        let open = seconds(OPEN_TIME);
        for release in [0, 1, open, open + 1, open + 2] {
            let mut game = court();
            let mut summary = Events::default();
            for i in 0..=open + 3 {
                let e = game.step(Input {
                    held: i < release,
                    lift: -1.,
                    ..fly(i == 0, Impulse::None)
                });
                assert_eq!(e.recall, i == release.max(open));
                assert_eq!(e.short_slip, e.recall && release <= open);
                summary.combine(e);
            }
            assert_eq!(summary.short_slip, release <= open);
        }
    }

    #[test]
    fn a_recall_keeps_its_glide_on_the_last_tick_of_launch() {
        let thrust = Impulse::Launch(1.);
        for delay in [
            thrust.duration() - 1,
            thrust.duration(),
            thrust.duration() + 1,
        ] {
            let mut game = court();
            for tick in 0..delay {
                game.step(fly(tick == 0, thrust));
            }
            let recall = game.step(Input {
                coast: true,
                ..Input::default()
            });
            assert!(recall.recall && !recall.short_slip);
            assert_eq!(game.pulse.coast_weight(), 1., "age {delay}");
        }
    }

    #[test]
    fn a_charge_steepens_the_launch_then_converges_on_normal_flight() {
        let pass = |impulse| {
            let mut g = court();
            let mut peak = 0_f32;
            for tick in 0..115 {
                let first = tick == 0;
                g.step(fly(first, if first { impulse } else { Impulse::None }));
                peak = peak.max(g.pose.horizontal_speed());
                assert!(g.pose.velocity.is_finite());
                if first {
                    assert!(g.pose.horizontal_speed() < 5.);
                }
            }
            assert!(g.pulse().is_none());
            assert!((g.pose.horizontal_speed() - 19.5).abs() < 0.01);
            (peak, g.pose.feet)
        };
        let plain = pass(Impulse::None);
        let light = pass(Impulse::Launch(0.));
        let full = pass(Impulse::Launch(1.));
        assert!(light.0 > plain.0 + 1. && full.0 > light.0 + 4.);
        assert!(full.1.z < light.1.z - 1.25);
        assert_eq!(full, pass(Impulse::Launch(1.4)));
        assert_eq!(plain, pass(Impulse::Launch(f32::NAN)));
    }

    #[test]
    fn a_beat_is_one_airborne_pulse_and_cannot_stack() {
        let mut game = court();
        for i in 0..60 {
            game.step(fly(i == 0, Impulse::None));
        }
        let mut repeated = game.clone();
        let mut peak = 0_f32;
        for i in 0..36 {
            repeated.step(fly(false, Impulse::Beat));
            game.step(fly(
                false,
                if i == 0 { Impulse::Beat } else { Impulse::None },
            ));
            assert_eq!(game.pose, repeated.pose);
            assert_eq!(game.pulse(), Some((Impulse::Beat, i as f32 * DT)));
            peak = peak.max(game.pose.horizontal_speed());
        }
        assert!((25.0..28.1).contains(&peak));
        game.step(fly(false, Impulse::None));
        assert!(game.pulse().is_none());
        game.step(fly(false, Impulse::Beat));
        assert_eq!(game.pulse(), Some((Impulse::Beat, 0.)));
        game.step(Input::default());
        assert!(game.pulse().is_none());
    }

    #[test]
    fn carry_keeps_momentum_and_steering_through_the_last_group() {
        let mut coast = court();
        for tick in 0..64 {
            coast.step(fly(tick == 0, Impulse::None));
        }
        let mut baseline = coast.clone();
        let mut turn = coast.clone();
        let mut wings = 0;
        for tick in 0..75 {
            let c = Input {
                impulse: if tick == 0 {
                    Impulse::Carry
                } else {
                    Impulse::None
                },
                ..Input::default()
            };
            baseline.step(Input::default());
            let e = coast.step(c);
            wings += e.wings;
            turn.step(Input {
                movement: Vec2::X,
                ..c
            });
            if tick == 0 {
                assert!(e.recall);
                assert_eq!(coast.pulse(), Some((Impulse::Carry, 0.)));
            }
            if tick == 23 {
                assert!(coast.pose.feet.z < baseline.pose.feet.z - 1.75);
                assert!(coast.pose.horizontal_speed() > 14.);
                assert!(turn.pose.feet.x > 1.8);
            }
        }
        assert!(coast.grounded() && coast.pulse().is_none());
        assert_eq!(wings, 3);
        assert!(!turn.slipping() && turn.grounded() && turn.home() == 3);
    }

    #[test]
    fn boosts_align_with_buffered_edges_and_cancel_on_early_land() {
        let mut g = court();
        g.step(fly(true, Impulse::None));
        g.step(Input {
            impulse: Impulse::Carry,
            ..Input::default()
        });
        assert!(g.pulse().is_none());
        for _ in 0..seconds(OPEN_TIME) {
            if g.step(Input::default()).recall {
                break;
            }
        }
        assert_eq!(g.pulse(), Some((Impulse::Carry, 0.)));
        let weight = Impulse::Launch(0.55);
        assert!(!g.step(fly(true, weight)).split);
        let split = (0..20).any(|_| g.step(fly(false, Impulse::None)).split);
        assert!(split);
        assert_eq!(g.pulse(), Some((weight, 0.)));
        let e = g.step(Input {
            land: true,
            impulse: Impulse::Carry,
            ..Input::default()
        });
        assert!(e.recall);
        assert!(g.pulse().is_none());
    }

    #[test]
    fn the_wing_cannot_carry_the_mask_through_a_wall_or_above_the_ceiling() {
        let wall = Solid {
            kind: Kind::Pier,
            min: vec3(-1., 0., -0.02),
            max: vec3(1., 5., 0.02),
        };
        for (pulse, start) in [
            (Impulse::Launch(1.), 0),
            (Impulse::Beat, 8),
            (Impulse::Carry, 20),
        ] {
            let mut pass = Flight::at(vec3(0., 0., 6.), 0., Court { solids: vec![wall] });
            let mut climb = Flight::at(vec3(0., CEILING - 2., 6.), 0., Court { solids: vec![] });
            let mut hit = false;
            let mut highest = 0_f32;
            for tick in 0..60 {
                let released = pulse == Impulse::Carry && tick >= start;
                let impulse = if tick == start { pulse } else { Impulse::None };
                let input = Input {
                    held: !released,
                    movement: if released { Vec2::ZERO } else { Vec2::Y },
                    ..fly(tick == 0, impulse)
                };
                let e = pass.step(input);
                if !hit && e.wall.is_some() {
                    hit = true;
                    assert_eq!(pass.pulse().map(|(kind, _)| kind), Some(pulse));
                }
                if e.wall.is_some() || (hit && released) {
                    assert_eq!(pass.pose.velocity.z, 0.);
                }
                assert!(pass.pose.feet.z >= wall.max.z + RADIUS - 0.0001);
                climb.step(Input { lift: 1., ..input });
                highest = highest.max(climb.pose.feet.y);
                assert!(climb.pose.feet.y <= CEILING);
            }
            assert!(hit);
            assert!(highest > CEILING - 0.5, "{pulse:?} reached {highest}");
        }
    }

    #[test]
    fn diving_into_the_stones_ends_the_surge_on_the_contact_tick() {
        let mut game = court();
        for tick in 0..30 {
            game.step(Input {
                lift: -1.,
                ..fly(tick == 0, Impulse::None)
            });
        }
        let e = game.step(Input {
            impulse: Impulse::Carry,
            ..Input::default()
        });
        assert!(e.recall && game.grounded());
        assert!(game.pulse().is_none());
    }

    #[test]
    fn all_three_impulses_can_answer_both_shoulders_without_surrendering_a_hit() {
        use crate::flight::ceremony::{Ceremony, Lesson, Phase, rehearsal};
        use crate::flight::journey::Place;
        for lead in [-1., 1.] {
            for choice in [Impulse::Carry, Impulse::Launch(1.), Impulse::Beat] {
                let mut g = Flight::at(vec3(3.8 * lead, 0., 22.), 0., Place::Square.court());
                let mut ox = Ceremony::new(Lesson::Final, lead);
                let (mut strokes, mut rings, mut hit, mut interrupts) = (0, 0, false, 0);
                let mut age = 0;
                for _ in 0..1080 {
                    ox.prepare(&mut g);
                    let (mut i, strike) = rehearsal::pilot(&ox, &g);
                    if i.launch {
                        age = 0;
                    }
                    i.impulse = match choice {
                        Impulse::Carry if g.slipping() && !i.held => choice,
                        Impulse::Launch(_) if i.launch => choice,
                        Impulse::Beat if i.held && age == 16 => choice,
                        _ => Impulse::None,
                    };
                    let before = g.pose;
                    let e = g.step(i);
                    age += 1;
                    strokes += usize::from(g.pulse() == Some((choice, 0.)));
                    let note = ox.step(&mut g, before, e, strike);
                    hit |= note.hit;
                    rings += usize::from(note.ring);
                    interrupts += usize::from(note.interrupt);
                    if ox.phase == Phase::Bow {
                        break;
                    }
                }
                assert_eq!(
                    (strokes, rings, interrupts, hit, ox.misses, ox.phase),
                    (2, 2, 1, false, 0, Phase::Bow),
                    "{choice:?} {lead}"
                );
            }
        }
    }
}

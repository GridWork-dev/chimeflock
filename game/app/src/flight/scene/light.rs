//! Scoring supplies the actual impact location. A short wash of coloured
//! light then reaches the bronze, cloth and the same objects in the mirror.
//! The shader receives a fixed-size set of recent, grounded contacts.
use super::{CHIMES, World};
use crate::flight::pageant;
use bytemuck::{Pod, Zeroable};
use cf_gameplay::flight::{
    DT, Impulse,
    ceremony::{Ceremony, Phase},
    drill::Answer,
    journey::{KITE, Place, StreetChime, lotus},
};
use glam::{Vec3, vec3};

const GOLD: Vec3 = vec3(1., 0.48, 0.105);
const JADE: Vec3 = vec3(0.135, 1., 0.78);
const VERMILION: Vec3 = vec3(1., 0.21, 0.08);

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Pod, Zeroable)]
pub(in crate::flight) struct Accent {
    pub source: [f32; 4],
    pub tint: [f32; 4],
    // Premultiplied colour and the outward distance from the collar.
    pub foil: [f32; 4],
    pub ripples: [[f32; 4]; 3],
}

#[derive(Clone, Copy)]
struct Flash {
    at: Vec3,
    age: f32,
    color: Vec3,
    power: f32,
}

// Sample the gold-to-jade turn at the rendered pose. Advancing colour only
// at simulation ticks leaves a visible step in a short, bright interrupt.
fn interrupt_color(age: f32, lag: f32) -> Vec3 {
    GOLD.lerp(JADE, ((age - lag) / 0.062).clamp(0., 1.))
}

fn chime(o: &Ceremony, lag: f32) -> Option<Flash> {
    if o.phase == Phase::Bow && o.time >= 1.1 {
        return Some(Flash {
            at: (o.bell(-1.) + o.bell(1.)) * 0.5,
            age: o.time - 1.1,
            color: GOLD,
            power: 1.55,
        });
    }
    if o.planted()
        && let Some(age) = o.double_plant_age()
        && (0.0..0.72).contains(&age)
    {
        return Some(Flash {
            at: o.stamping_hoof()?,
            age,
            color: GOLD,
            power: 1.22,
        });
    }
    let c = o.last?;
    let age = o.ring_age();
    let stop = o.interrupt_age();
    if o.double_turn && stop < 0.74 {
        return Some(Flash {
            at: if o.low_stop { c.at } else { c.target },
            age: stop,
            color: JADE,
            power: 1.85,
        });
    }
    if stop <= age && stop < 0.74 {
        // The third group arrests the charge. The second light comes
        // from the planted shoulder and travels back across the wet lane.
        return Some(Flash {
            at: c.target,
            age: stop,
            color: interrupt_color(stop, lag),
            power: 1.4,
        });
    }
    Some(Flash {
        at: c.target,
        age,
        color: if c.group.is_none() { VERMILION } else { GOLD },
        power: 1.12,
    })
}

impl World<'_> {
    fn flash(self, lag: f32) -> Option<Flash> {
        if let Some(run) = self.run {
            let at = run.gate(run.next.checked_sub(1)?)?.center;
            return (run.flash() > 0.).then_some(Flash {
                at,
                age: (1. - run.flash()) * 0.72,
                color: JADE,
                power: 0.49,
            });
        }
        if let Some(n) = self.night {
            if let Some(ox) = &n.ox {
                return chime(ox, lag);
            }
            if n.progress.place == Place::Street {
                // The outer note supersedes the first. Neither follows the
                // player once the chimes have started swinging.
                let (at, when, color) = if let Some(hit) = n.street.shell {
                    (StreetChime::Shell.at(), hit, vec3(0.66, 0.88, 1.))
                } else {
                    (StreetChime::Jade.at(), n.street.jade?, JADE)
                };
                return Some(Flash {
                    at,
                    age: (n.age - when).max(0.),
                    color,
                    power: 0.85,
                });
            }
            // The two bells touch in the bow that closes the last dance.
            if let Some((at, age)) = pageant::chord(n) {
                return Some(Flash {
                    at,
                    age,
                    color: GOLD,
                    power: 1.55,
                });
            }
            if let Some(age) = n.favors.kite {
                return Some(Flash {
                    at: KITE,
                    age,
                    color: GOLD,
                    power: 0.62,
                });
            }
            if let Some(age) = n.favors.lotus {
                return Some(Flash {
                    at: lotus(n.progress.upstream),
                    age,
                    color: JADE,
                    power: 0.88,
                });
            }
            return None;
        }
        if let Some(p) = self.practice {
            let t = p.effects.ring_time()?;
            let (age, color, power) = match p.drill.answer {
                Answer::Rescue => (self.game.pose.time - t, VERMILION, 1.12),
                Answer::Interrupt => (p.drill.time, interrupt_color(p.drill.time, lag), 1.4),
                _ => (self.game.pose.time - t, GOLD, 1.12),
            };
            return Some(Flash {
                at: p.drill.target(t),
                age,
                color,
                power,
            });
        }
        let at = CHIMES.get(self.game.last_chime?)?.center;
        Some(Flash {
            at,
            age: 1. - self.game.resonance,
            color: GOLD,
            power: 0.72,
        })
    }

    // The player can have flown well past the struck bell. Let its
    // colour run from collar to cuff even when the Ox is behind us.
    fn foil(self, lag: f32, contact: Option<Flash>) -> [f32; 4] {
        if self.steady || !self.effects.particles {
            return [0.; 4];
        }
        // The amber footfall belongs to the square, never to the Saint.
        let bell = self.practice.is_some()
            || self
                .night
                .and_then(|n| n.ox.as_ref())
                .is_some_and(|o| !o.planted());
        let (ink, phase, strength) = if let Some(f) = contact
            && bell
            && f.age < 0.34
        {
            (f.color, (f.age - lag).max(0.) / 0.34, 0.78 * f.power)
        } else if let Some((impulse, age)) = self.game.pulse() {
            let (color, amplitude) = match impulse {
                Impulse::Beat => (vec3(0.17, 0.68, 1.), 0.73),
                Impulse::Carry => (VERMILION, 0.48),
                Impulse::Launch(pull) => (GOLD, 0.32 + 0.49 * pull),
                Impulse::None => return [0.; 4],
            };
            (color, impulse.progress((age - lag).max(0.)), amplitude)
        } else if self.wind > 0. {
            return (GOLD * (self.wind * 0.37))
                .extend(1.5 - self.wind * 0.84)
                .to_array();
        } else {
            return [0.; 4];
        };
        let envelope = (phase * 9.).min(1.) * (1. - phase * phase);
        (ink * (strength * envelope))
            .extend(0.16 + phase * 2.3)
            .to_array()
    }

    pub(in crate::flight) fn accent(self, time: f32) -> Accent {
        if self.fitting.is_some() {
            return Accent::default();
        }
        let mut out = Accent::default();
        // Orbiting an input replay or a frozen moment changes the lens
        // only. Keep the quiet lighting for isolated asset studies.
        if self.title || self.stage.no_accent {
            return out;
        }
        if self.effects.particles {
            out.ripples = self.wake.puddles(time);
        }
        let lag = (self.game.pose.time - time).clamp(0., DT);
        let contact = self.flash(lag);
        out.foil = self.foil(lag, contact);
        if let Some(f) = contact {
            let age = (f.age - lag).max(0.);
            let decay = (1. - age / 0.72).max(0.);
            let power = f.power * (0.68 + 0.32 * (age / 0.041).min(1.)) * decay * decay;
            if power > 0.001 {
                out.source = f.at.extend(age).to_array();
                out.tint = f.color.extend(power).to_array();
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::flight::{input::Action, session::Session};
    use cf_gameplay::flight::{
        DT, HZ,
        journey::{Place, Progress},
    };

    #[test]
    fn double_turn_lights_the_sounding_sole_only_on_the_stamp() -> Result<(), &'static str> {
        use super::{Ceremony, GOLD, chime};
        for side in [-1., 1.] {
            let mut o = Ceremony::double_turn(side);
            let mut stamps = 0;
            for tick in 1..400 {
                o.time = tick as f32 * DT;
                if o.planted() && stamps == 0 {
                    let flash = chime(&o, 0.).ok_or("Missing stamp light")?;
                    assert_eq!(Some(flash.at), o.stamping_hoof());
                    assert_eq!(flash.color, GOLD);
                    stamps += 1;
                } else if !o.planted() || tick == 399 {
                    assert!(chime(&o, 0.).is_none());
                }
            }
            assert_eq!(stamps, 1);
        }
        Ok(())
    }

    #[test]
    fn a_real_return_lights_the_point_of_contact_once_and_fades() -> Result<(), &'static str> {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            ..Progress::default()
        });
        s.key(winit::keyboard::KeyCode::ShiftLeft, true);
        s.key(winit::keyboard::KeyCode::ShiftLeft, false);
        let mut call = None;
        let mut gold = false;
        let mut jade = false;
        let mut blended = false;
        let mut sleeve = [false; 2];
        for tick in 0..430 {
            if call == Some(tick) {
                s.queue(Action::RightMouse(true), 0.);
                s.queue(Action::RightMouse(false), 0.);
            }
            let (p, _) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            let o = s
                .night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .ok_or("lost square")?;
            if o.release_now() && call.is_none() {
                call = Some(tick + 24);
            }
            let a = s.world().accent(p.time);
            assert_eq!(a, s.world().accent(p.time));
            if a.tint[3] > 0. {
                let c = o.last.ok_or("a pass lit the stones before the return")?;
                assert_eq!(&a.source[..3], &c.target.to_array());
                let mut replay = s.world();
                replay.effects.inspection = true;
                assert_eq!(replay.accent(p.time), a);
                replay.stage.no_accent = true;
                assert_eq!(replay.accent(p.time), Default::default());
                if (DT..0.06).contains(&o.interrupt_age()) {
                    // An orbit or high-refresh display can sample the colour
                    // between simulation ticks just like the moving sleeve.
                    let [before, midway, now] =
                        [DT, DT * 0.5, 0.].map(|lag| s.world().accent(s.game.pose.time - lag).tint);
                    assert!(before[0] > midway[0] && midway[0] > now[0]);
                    assert!(before[1] < midway[1] && midway[1] < now[1]);
                    blended = true;
                }
                gold |= a.tint[0] > a.tint[1];
                jade |= a.tint[1] > a.tint[0];
                sleeve[0] |= a.foil[0] > a.foil[1] && a.foil[0] > 0.5;
                sleeve[1] |= a.foil[1] > a.foil[0] && a.foil[1] > 0.5;
                let mut quiet = s.world();
                quiet.steady = true;
                assert_eq!(quiet.accent(p.time).foil, [0.; 4]);
                quiet.steady = false;
                quiet.effects.particles = false;
                assert_eq!(quiet.accent(p.time).foil, [0.; 4]);
                assert_eq!(quiet.accent(p.time).source, a.source);
            }
        }
        assert!(gold && jade && blended && sleeve == [true; 2]);
        assert_eq!(s.world().accent(s.game.pose.time).foil, [0.; 4]);
        assert_eq!(s.world().accent(s.game.pose.time).tint, [0.; 4]);
        Ok(())
    }
}

//! An input-only rehearsal shared by the package check, the film and tests.
//! Observations are immutable. No branch grants trust or rings a bell.
#[cfg(test)]
use crate::flight::Species;
pub mod outing;

use super::{GATE, Journey, KITE, PERCH, Place, TOY, Trust, cart};
use crate::flight::{Flight, Input, ceremony};
use glam::{Vec3, vec2, vec3};

fn walk(p: Vec3, target: Vec3, pace: f32) -> Input {
    let d = target - p;
    Input {
        movement: (vec2(d.x, -d.z) * 0.54).clamp_length_max(pace),
        ..Input::default()
    }
}
fn slip(game: &Flight, target: Vec3) -> Input {
    Input {
        launch: !game.slipping(),
        held: true,
        ..walk(game.pose.feet, target, 1.)
    }
}
#[derive(Default)]
pub struct Tour {
    station: u8,
    wait: usize,
    last: Option<Place>,
    pub retry_charge: bool,
}

impl Tour {
    pub fn input(&mut self, n: &Journey, g: &Flight) -> (Input, bool) {
        let progress = n.progress;
        let p = g.pose.feet;
        if self.last != Some(progress.place) {
            self.station = 0;
            self.wait = 0;
            self.last = Some(progress.place);
        }
        let still = Input::default();
        let exit = walk(p, GATE - Vec3::Z * 2., 1.);
        let mut strike = false;
        let i = match progress.place {
            Place::Opera => still, // The first-night tour never boards the ferry.
            Place::Aviary if !progress.fitted => {
                if n.age < 1.6 {
                    still
                } else if p.z > 17.4 {
                    walk(p, Vec3::ZERO, 0.83)
                } else if p.z > 12. {
                    slip(g, Vec3::ZERO)
                } else {
                    walk(p, vec3(-3., 0., 6.), 0.82)
                }
            }
            Place::Aviary if !progress.trusted || progress.finished => {
                if !progress.finished && p.z <= 6. && p.z > KITE.z - 0.7 {
                    // A separate climb after the first recall frees the
                    // swallow. Keep moving as the wings fold at the gate.
                    let mut pass = slip(g, KITE - Vec3::Z * 2.);
                    pass.lift = f32::from(p.y < 1.48);
                    pass
                } else if p.z > -4. {
                    walk(p, vec3(-3.8, 0., -6.), 0.86)
                } else {
                    exit
                }
            }
            Place::Street => {
                // Track the aperture a little ahead of the moving paper.
                let anchor = cart(n.age + ((p.z - 5.) / 19.5).clamp(0., 0.6));
                if p.z > 14. {
                    walk(p, vec3(anchor.x, 0., 10.), 0.76)
                } else if p.z > 2.95 {
                    slip(g, vec3(anchor.x, 0., p.z - 3.))
                } else if !progress.toy && p.z > -6. {
                    walk(p, TOY + Vec3::Z * 3., 0.87)
                } else if !progress.toy && p.z > -12.2 {
                    slip(g, TOY - Vec3::Z * 3.)
                } else if !progress.toy && g.slipping() {
                    walk(p, TOY, 0.2)
                } else {
                    exit
                }
            }
            Place::Square => {
                if let Some(ox) = &n.ox {
                    if self.retry_charge
                        && ox.misses == 0
                        && matches!(ox.phase, ceremony::Phase::Tell | ceremony::Phase::Charge)
                    {
                        return (walk(p, vec3(9., 0., 20.), 0.75), false);
                    }
                    return ceremony::rehearsal::pilot(ox, g);
                }
                if n.opened_for < 1.2 {
                    still
                } else {
                    walk(p, GATE, 0.7)
                }
            }
            Place::Garden if !progress.trusted => {
                let target = if n.trust.following {
                    Trust::at(n.trust.angle + 0.285)
                } else {
                    n.trust.guide()
                };
                walk(p, target, 0.72)
            }
            Place::Garden if n.trust.join < 1. => still,
            Place::Garden => exit,
            Place::Canal if n.progress.upstream => walk(p, vec3(0., 0., 28.), 1.),
            Place::Canal => {
                if p.z < 13. && p.z > -4.5 {
                    slip(g, GATE)
                } else {
                    walk(p, GATE, 0.94)
                }
            }
            Place::Aviary => {
                let start = vec3(-2.8, 0., 10.);
                match self.station {
                    0 => {
                        if n.at_perch(g.pose) && g.home() == 3 {
                            strike = true;
                            self.station = 1;
                        }
                        walk(p, PERCH, 0.8)
                    }
                    1 => {
                        if p.distance(start) < 0.035 && g.pose.horizontal_speed() < 0.08 {
                            self.station = 2;
                        }
                        walk(p, start, 0.7)
                    }
                    2 => {
                        self.wait += 1;
                        if self.wait < 64 {
                            still
                        } else {
                            self.station = 3;
                            slip(g, start - Vec3::Z * 16.)
                        }
                    }
                    _ => {
                        let target = start - Vec3::Z * 24.;
                        if p.z > -1.42 && !n.progress.finished {
                            slip(g, target)
                        } else {
                            walk(p, target, 1.)
                        }
                    }
                }
            }
        };
        (i, strike)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::journey::{Moment, Progress};
    #[test]
    fn from_the_tailor_through_a_missed_read_to_a_new_body() {
        for miss in [false, true] {
            let (mut n, mut g) = Journey::resume(Progress::default());
            let mut tour = Tour {
                retry_charge: miss,
                ..Tour::default()
            };
            let mut locations = vec![Place::Aviary];
            let mut missed = false;
            let mut met = false;
            let mut strips = [false; 2];
            let mut two_bodies = false;
            for j in 0..(120 * 135) {
                let (i, hit) = tour.input(&n, &g);
                let step = n.step(&mut g, i, hit);
                missed |= step.bell.missed;
                met |= step.bell.meet;
                if locations.last() != Some(&n.progress.place) {
                    locations.push(n.progress.place);
                }
                if step.entered || step.moment.is_some() || j % 1200 == 0 {
                    eprintln!(
                        "{:.2} {:?} {:?} {:?} {:.2}",
                        j as f32 / 120.,
                        n.progress.place,
                        step.moment,
                        g.pose.feet,
                        n.trust.angle
                    );
                }
                for (i, f) in n.flick.iter().enumerate() {
                    strips[i] |= n.progress.mixed() && *f > 0.;
                }
                two_bodies |= step.moment == Some(Moment::NewBody);
                assert!(n.progress.valid() && !n.broken(), "{:?}", n.progress);
                if two_bodies {
                    break;
                }
            }
            assert_eq!(
                locations,
                [
                    Place::Aviary,
                    Place::Street,
                    Place::Square,
                    Place::Garden,
                    Place::Canal,
                    Place::Aviary
                ]
            );
            assert!(two_bodies && met && n.progress.finished);
            assert_eq!(missed, miss);
            assert_eq!(n.progress.wins, 1);
            assert_eq!(strips, [true, true]);
            assert_eq!(
                n.progress.groups,
                [Species::Starling, Species::Starling, Species::Beetle]
            );
            assert!(n.progress.toy);
            let (loaded, flight) = Journey::resume(n.progress);
            assert_eq!(loaded.progress, n.progress);
            assert_eq!(flight.groups, g.groups);
        }
    }
}

#[cfg(test)]
mod mixed {
    use super::*;
    use crate::flight::{
        ceremony::Lesson,
        journey::{Moment, Progress, STRIPS},
    };

    fn ready() -> (Journey, Flight) {
        Journey::resume(Progress {
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            trusted: true,
            groups: [Species::Starling, Species::Starling, Species::Beetle],
            ..Progress::default()
        })
    }

    #[test]
    fn a_real_ribbon_contact_still_counts_when_the_mask_brakes_to_hover() {
        let (mut n, saved) = ready();
        let mut g = Flight::at(vec3(-2.4, 0., 10.), 0., saved.court);
        g.groups = saved.groups;
        let mut recalled = false;
        for i in 0..260 {
            let fly = g.pose.feet.z > 0.6;
            let held = !recalled && (fly || g.pose.horizontal_speed() > 1.8);
            if !held {
                recalled = true;
            }
            let step = n.step(
                &mut g,
                Input {
                    movement: if fly { vec2(0., 1.) } else { vec2(0., 0.) },
                    launch: i == 0,
                    held,
                    ..Input::default()
                },
                false,
            );
            if step.flight.recall {
                assert!(g.pose.horizontal_speed() < 2.);
            }
        }
        assert!(recalled && g.home() == 3);
        assert!(
            n.brushed.iter().any(Option::is_some),
            "stopped at {:?}",
            g.pose.feet
        );
        assert!(n.progress.finished, "Missing credit for the hover return");
    }

    #[test]
    fn cycling_the_cursor_cannot_redirect_a_pending_exchange() {
        let (mut n, saved) = ready();
        let mut g = Flight::at(PERCH + Vec3::Z * 1.6 - Vec3::Y * PERCH.y, 0., saved.court);
        g.groups = saved.groups;
        let tick = n.step(
            &mut g,
            Input {
                launch: true,
                held: true,
                ..Input::default()
            },
            true,
        );
        assert_eq!(tick.moment, Some(Moment::Queued));
        let selected = n.group;
        assert_eq!(n.pending_group(), Some(selected));
        n.select(1);
        assert_ne!(n.group, selected);
        for _ in 0..90 {
            n.step(&mut g, Input::default(), false);
            if n.pending_group().is_none() {
                break;
            }
        }
        assert_eq!(n.pending_group(), None);
        assert_eq!(n.exchanged, selected);
        assert_eq!(g.groups, [Species::Starling; 3]);
    }

    #[test]
    fn a_mixed_call_away_from_the_ribbons_cannot_finish_the_night() {
        let (mut n, mut g) = ready();
        for i in 0..190 {
            let d = vec3(5., 0., 6.) - g.pose.feet;
            let input = Input {
                movement: vec2(d.x, -d.z).normalize_or_zero(),
                launch: i == 0,
                held: i < 99,
                ..Input::default()
            };
            n.step(&mut g, input, false);
            assert!(g.pose.feet.distance(STRIPS[0]) > 4.);
        }
        assert_eq!(g.home(), 3);
        assert_eq!(n.flick, [0.; 2]);
        assert!(!n.progress.finished);
    }
}

//! Input-only takes. The nested session never opens a window or archive.
//! Its pilot always sees the authored camera, even while we orbit a replay.
use super::{
    Subject::{self, *},
    View, outing,
    story::{self, ASPECT, Chapter},
};
use crate::flight::{
    Result,
    capture::{MouseLine, Pilot, bats, feed},
    comparison::Style,
    panel::Panel,
    rehearsal::{self, Rehearsal},
    rival::pilot as rival,
    route,
    session::Session,
    sound::Cue,
};
use cf_gameplay::flight::{
    HALF_DEPTH, HZ, Input, Pose,
    ceremony::{Phase, rehearsal::DuelReel},
    journey::{CarpReel, Place, rehearsal::outing::OutingReel},
};
use glam::{Quat, Vec3, vec2, vec3};
use std::collections::BTreeMap;
use winit::keyboard::KeyCode as Key;

const DT: f64 = 1. / HZ as f64;
const APPROACH: usize = 600;

pub(super) fn last_tick(subject: Subject) -> Option<u16> {
    if let Some(reel) = outing::reel(subject) {
        return Some(reel.ticks());
    }
    Some(match subject {
        FreeFlight => route::TICKS as u16,
        BellPractice => 3 * super::BELL_TAKE,
        Rival => rival::TICKS,
        Bats => bats::TICKS,
        Carry | Launch | Wingbeat => Pilot::TICKS,
        RoofRun => 1000,
        WaterRun => 1340,
        Inside | Wide => 780,
        Sleeve => DuelReel::Check.start().1,
        Feint => DuelReel::Feint.start().1,
        WindCarp => CarpReel::TICKS,
        // The third impact is at 2567. Hold the break for 180 ticks,
        // then let the renewed mask take the mark for another 100.
        Recovery => 2567 + 180 + 100,
        _ => Chapter::get(subject)?.last,
    })
}

#[derive(Clone)]
enum PilotTrack {
    Chapter(Chapter),
    Flight,
    Bells(Rehearsal),
    Style(Pilot),
    Run(MouseLine),
    Turn { inside: bool },
    Duel(DuelReel),
    Carp(CarpReel),
    Outing(OutingReel),
    Recovery { retried: bool },
    Rival(rival::Take),
    Bats,
}

// Record only simulation participants. A Session also owns an optional
// viewer, controls for real devices and menu state. Never clone the host.
fn copy_playback(from: &Session, to: &mut Session) {
    to.game.clone_from(&from.game);
    to.night.clone_from(&from.night);
    to.checkpoint = from.checkpoint;
    to.saved = from.saved;
    to.coach = from.coach;
    to.fracture_age = from.fracture_age;
    to.camera.clone_from(&from.camera);
    to.presented = from.presented;
    to.aim_lift = from.aim_lift;
    to.bow_start = from.bow_start;
    to.controls.clone_from(&from.controls);
    to.records = from.records;
    to.menu = from.menu;
    to.panel = from.panel;
    to.practice.clone_from(&from.practice);
    to.rival.clone_from(&from.rival);
    to.comparison.clone_from(&from.comparison);
    to.gesture.clone_from(&from.gesture);
    to.run.clone_from(&from.run);
    to.new_best = from.new_best;
    to.prior_best = from.prior_best;
    to.wake.clone_from(&from.wake);
    to.idle = from.idle;
    to.reset_cue = from.reset_cue;
    to.debt = from.debt;
    to.timeline.clone_from(&from.timeline);
}

struct Frame {
    session: Box<Session>,
    track: PilotTrack,
    previous: View,
    lens: View,
}

#[test]
fn a_scrub_checkpoint_remembers_a_recent_focus_but_never_trains_the_host() {
    let mut session = Session::default();
    session.start_run(cf_gameplay::flight::journey::Place::Street);
    session.prior_best = Some(590);
    session.idle = 0.;
    assert!(session.fade(session.game.pose).route < 0.5);
    session.coach.remind();
    let mut restored = Session::default();
    copy_playback(&session, &mut restored);
    assert_eq!(
        restored.fade(restored.game.pose).route,
        session.fade(session.game.pose).route
    );
    for _ in 0..300 {
        restored.coach.route_step(false, false);
    }
    assert!(restored.fade(restored.game.pose).route < 0.5);
    assert_eq!(session.fade(session.game.pose).route, 1.);
}

pub(super) struct Replay {
    session: Box<Session>,
    track: PilotTrack,
    previous: View,
    lens: View,
    keys: BTreeMap<u16, Frame>,
}

impl Replay {
    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn new(subject: Subject, steady: bool) -> Option<Self> {
        last_tick(subject)?;
        let mut s = Box::<Session>::default();
        s.options.steady = steady;
        let track = match subject {
            FreeFlight => PilotTrack::Flight,
            BellPractice => {
                s.key(Key::Digit2, true);
                PilotTrack::Bells(Rehearsal::default())
            }
            Carry | Launch | Wingbeat => {
                let style = match subject {
                    Carry => Style::Carry,
                    Wingbeat => Style::Wingbeat,
                    _ => Style::Launch,
                };
                s.compare(style);
                PilotTrack::Style(Pilot::new(style))
            }
            Bats => {
                s.exercise(true);
                PilotTrack::Bats
            }
            Rival => {
                s.face_rival();
                PilotTrack::Rival(rival::Take::default())
            }
            RoofRun | WaterRun => {
                s.start_run(if subject == RoofRun {
                    Place::Street
                } else {
                    Place::Canal
                });
                PilotTrack::Run(MouseLine::default())
            }
            Inside | Wide => {
                // Skip five seconds of standing at the mark. The float and
                // the invitation must still advance through those exact ticks.
                let inside = subject == Inside;
                for tick in 0..APPROACH {
                    rehearsal::return_line(&mut s, tick, inside);
                    s.advance(DT, ASPECT, |_, _, _| {});
                }
                PilotTrack::Turn { inside }
            }
            Sleeve | Feint => {
                let reel = if subject == Sleeve {
                    DuelReel::Check
                } else {
                    DuelReel::Feint
                };
                s.resume_journey(reel.start().0);
                PilotTrack::Duel(reel)
            }
            Recovery => {
                s.resume_journey(DuelReel::Check.start().0);
                PilotTrack::Recovery { retried: false }
            }
            WindCarp => {
                let (n, g) = CarpReel::start();
                s.enter_scene(n, g);
                PilotTrack::Carp(CarpReel::default())
            }
            _ => {
                if let Some(reel) = outing::reel(subject) {
                    let (n, g) = reel.start();
                    s.enter_scene(n, g);
                    PilotTrack::Outing(reel)
                } else {
                    PilotTrack::Chapter(Chapter::get(subject)?)
                }
            }
        };
        let lens = if let PilotTrack::Chapter(chapter) = track {
            chapter.restore(&mut s, None, 0)?.1
        } else {
            s.advance(0., ASPECT, |_, _, _| {}).1
        };
        Some(Self {
            session: s,
            track,
            previous: lens,
            lens,
            keys: BTreeMap::new(),
        })
    }

    pub fn restore(&mut self, current: u16, next: u16) -> Option<u16> {
        let mut at = (current <= next).then_some(current);
        if let Some((&tick, key)) = self.keys.range(..=next).next_back()
            && at.is_none_or(|now| tick > now)
        {
            copy_playback(&key.session, &mut self.session);
            self.track = key.track.clone();
            self.previous = key.previous;
            self.lens = key.lens;
            at = Some(tick);
        }
        // A cold seek can skip whole districts before local checkpoints
        // have been collected, in either direction.
        if let PilotTrack::Chapter(chapter) = self.track
            && let Some((tick, view)) = chapter.restore(&mut self.session, at, next)
        {
            self.previous = view;
            self.lens = view;
            at = Some(tick);
        }
        at
    }

    pub fn step(&mut self, tick: u16, play: &mut dyn FnMut(Cue, f32, f32)) -> Result<()> {
        // One sparse checkpoint every half second. Holding the back-step
        // key never pays the whole performance again. Switching drops them.
        if tick.is_multiple_of(HZ as u16 / 2) {
            self.keys.entry(tick).or_insert_with(|| {
                let mut saved = Box::<Session>::default();
                copy_playback(&self.session, &mut saved);
                Frame {
                    session: saved,
                    track: self.track.clone(),
                    previous: self.previous,
                    lens: self.lens,
                }
            });
        }
        let s = &mut *self.session;
        self.previous = self.lens;
        self.lens = match &mut self.track {
            PilotTrack::Chapter(chapter) => chapter.step(s, tick, play),
            PilotTrack::Flight => route::step(s, play),
            PilotTrack::Bells(pilot) => pilot.step(s, tick.into(), play)?.1,
            PilotTrack::Bats => bats::step(s, tick, play)?.1,
            PilotTrack::Rival(take) => take.step(s, play).1,
            PilotTrack::Style(pilot) => {
                pilot.fly(s, tick)?;
                s.advance(DT, ASPECT, play).1
            }
            PilotTrack::Run(pilot) => {
                if !s.run.as_ref().is_some_and(|run| run.complete()) {
                    pilot.drive(s, tick)?;
                }
                s.advance(DT, ASPECT, play).1
            }
            PilotTrack::Turn { inside } => {
                let t = usize::from(tick) + APPROACH;
                rehearsal::return_line(s, t, *inside);
                if t == 900 || t == 956 {
                    s.key(Key::KeyD, t == 900);
                }
                s.advance(DT, ASPECT, play).1
            }
            PilotTrack::Duel(reel) => {
                let n = s.night.as_ref().ok_or("Missing ceremony")?;
                let action = reel.input(tick, n, &s.game);
                story::travel(s, action, play)
            }
            PilotTrack::Recovery { retried } => {
                if !*retried {
                    if s.panel == Panel::Broken && s.menu.is_some() {
                        if s.fracture_age >= 1.5 - 0.5 * DT as f32 {
                            s.key(Key::Enter, true);
                            s.key(Key::Enter, false);
                            *retried = true;
                        }
                    } else {
                        let ox = s
                            .night
                            .as_ref()
                            .and_then(|n| n.ox.as_ref())
                            .ok_or("Missing sweep")?;
                        let mut input = Input::default();
                        if matches!(ox.phase, Phase::Pivot | Phase::Sweep) {
                            let d = ox.sweep_point(0.5) - s.game.pose.feet;
                            input.movement = vec2(d.x, -d.z).clamp_length_max(1.);
                        }
                        if ox.phase == Phase::Pivot && ox.time < 0.015 {
                            s.key(Key::Tab, true);
                            s.key(Key::Tab, false);
                        }
                        feed(s, input, false);
                    }
                }
                s.advance(DT, ASPECT, play).1
            }
            PilotTrack::Carp(pilot) => {
                let n = s.night.as_ref().ok_or("Missing canal")?;
                let input = pilot.input(n, &s.game);
                story::travel(s, (input, false), play)
            }
            PilotTrack::Outing(reel) => {
                let n = s.night.as_ref().ok_or("Missing second outing")?;
                let action = reel.input(tick, n, &s.game);
                story::travel(s, action, play)
            }
        };
        Ok(())
    }

    // Pair studies need room to see both ends of the action. For a chase
    // shot place the orbit pivot on the sight line at the mask's depth,
    // never at the camera's look-ahead point just beyond the near plane.
    fn authored(&self, p: Pose) -> View {
        let alpha = (1. - (self.session.game.pose.time - p.time) * HZ).clamp(0., 1.);
        if let Some(n) = &self.session.night {
            let pair = match self.track {
                PilotTrack::Outing(reel) => return outing::view(reel, n, p, alpha),
                PilotTrack::Carp(_) => {
                    let fish = n.carp.sample(alpha).0;
                    // Straighten and climb over the last lantern so the
                    // emerging mask and the carp have separate silhouettes.
                    let reveal = ((-fish.z - 8.) / 5.).clamp(0., 1.);
                    let side = vec3(0.60, 0.28, 1.);
                    let high = vec3(0.035, 0.52, 1.);
                    let axis = side.lerp(high, reveal * reveal * (3. - 2. * reveal));
                    Some((fish, axis, 7.8))
                }
                PilotTrack::Duel(DuelReel::Check) => n.ox.as_ref().map(|ox| {
                    // Keep the sleeve in front of the right shoulder.
                    (
                        ox.sampled(alpha).origin() + Vec3::Y * 2.,
                        vec3(1., 0.22, -0.42),
                        7.55,
                    )
                }),
                PilotTrack::Turn { .. } | PilotTrack::Duel(_) => n.ox.as_ref().map(|ox| {
                    (
                        ox.sampled(alpha).origin() + Vec3::Y * 2.,
                        vec3(-0.54, 0.51, 1.),
                        11.8,
                    )
                }),
                _ => None,
            };
            if let Some((partner, axis, offset)) = pair {
                let aim = p.center().lerp(partner, 0.56);
                let distance = offset + p.center().distance(partner) * 0.75;
                let mut eye = aim + axis.normalize() * distance;
                eye.z = eye.z.min(HALF_DEPTH - 0.8);
                if matches!(self.track, PilotTrack::Carp(_)) {
                    // Lower the lens before the fish ducks under the span
                    // and hold it there until the whole arm clears the roof.
                    let approach = (5. - aim.z) / 6.;
                    let exit = (eye.z + 6.) / 4.;
                    let t = approach.min(exit).clamp(0., 1.);
                    eye.y += (2.38 - eye.y) * t * t * (3. - 2. * t);
                }
                return View {
                    eye,
                    aim,
                    fov: 46f32.to_radians(),
                    aspect: ASPECT,
                };
            }
        }
        // Keep the follow camera smooth at quarter speed, but never
        // interpolate across an arch transition or between practice takes.
        let mut lens = self.lens;
        if alpha < 1. && self.previous.eye.distance_squared(lens.eye) < 4. {
            lens.aim = self.previous.aim.lerp(lens.aim, alpha);
            lens.eye = self.previous.eye.lerp(lens.eye, alpha);
            lens.fov = self.previous.fov + (lens.fov - self.previous.fov) * alpha;
        }
        let ray = (lens.aim - lens.eye).normalize();
        let distance = (p.center() - lens.eye).dot(ray).max(0.57);
        View {
            aim: lens.eye + ray * distance,
            ..lens
        }
    }

    pub fn orbit(&self) -> (f32, f32, f32) {
        let view = self.authored(self.session.game.pose);
        let arm = view.eye - view.aim;
        (
            arm.x.atan2(arm.z),
            arm.y.atan2(arm.with_y(0.).length()),
            arm.length(),
        )
    }

    pub fn view(&self, aspect: f32, p: Pose, orbit: Option<(f32, f32, f32)>) -> View {
        let mut v = self.authored(p);
        if let Some((yaw, elevation, distance)) = orbit {
            let axis = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-elevation) * Vec3::Z;
            v.eye = v.aim + axis * distance;
            let s = &self.session;
            let court = s.night.as_ref().map_or(&s.game.court, |n| &n.scenery);
            let limit = court.camera_limit(v.aim, v.eye, 0.14);
            // The midpoint of a pair can itself lie inside the moving Ox.
            if distance * limit > 0.22 {
                v.eye = v.aim.lerp(v.eye, limit);
            }
            v.eye.y = v.eye.y.max(0.16);
        }
        if aspect < ASPECT {
            v.fov = 2. * ((v.fov * 0.5).tan() * ASPECT / aspect.max(0.5)).atan();
        }
        v.aspect = aspect;
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_reel_stops_a_seek_without_replaying_stale_cues() -> Result<()> {
        let mut host = Session::default();
        host.key(Key::KeyI, true);
        let i = host.inspect.as_mut().ok_or("Missing viewer")?;
        i.select(Feint);
        i.reel.as_mut().ok_or("Missing take")?.session.night = None;
        i.seek(30);
        assert!(!i.playing && i.tick == 0 && i.cues.is_empty());
        i.reset();
        i.advance(0.1);
        assert!(i.playing && i.tick == 12);

        i.seek(Feint.last_tick().ok_or("Missing endpoint")?);
        i.play();
        i.cues.push((Cue::Stumble, 1., 0.));
        i.simulate();
        assert_eq!(i.tick, 0);
        assert!(i.playing && i.cues.is_empty());
        Ok(())
    }
}

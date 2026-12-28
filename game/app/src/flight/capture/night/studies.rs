//! Wait for a real crossing, tap or catch, then let the paper unfold.
//! A second chase camera can watch the trail without steering the player.
use super::{
    ASPECT, DT, HZ, Journey, Key, Place, Pose, Result, Session, Sheet, Vec3, View, tap, vec2, wrap,
};
use crate::flight::camera::Camera;
use cf_gameplay::flight::Species;
use std::f32::consts::PI;

// Delay in simulation ticks after the event, independent of route time.
const SHOTS: [(&str, usize); 6] = [
    ("fitting", 30),
    ("gap", 22),
    ("paper-ox", 44),
    ("bend", 29),
    ("current", 31),
    ("ribbon", 14),
];

#[derive(Default)]
pub(super) struct Shutter {
    reverse: Option<Camera>,
    started: [Option<usize>; SHOTS.len()],
    saved: [bool; SHOTS.len()],
}

impl Shutter {
    pub(super) fn frame(
        &mut self,
        n: &Journey,
        now: usize,
        pose: Pose,
        chase: View,
    ) -> Option<(&'static str, View)> {
        let p = n.progress;
        // Begin the orbit before the brush. Use the game's normal boom,
        // walls, damped lens and subject framing throughout the turn.
        let angle = match p.place {
            // Look up from below the paper so the folds cross the sky.
            Place::Street if p.through => Some((-2.43, -0.27, 2.5)),
            Place::Garden if n.trust.following => Some((PI - 0.17, 0.48, 0.)),
            _ => None,
        };
        let reverse = if let Some((yaw, tilt, zoom)) = angle {
            let camera = self.reverse.get_or_insert_with(|| {
                let mut camera = Camera::default();
                camera.scroll(zoom);
                camera
            });
            let pan = vec2(wrap(camera.yaw - yaw), tilt - camera.elevation);
            camera.turn(pan.clamp_length_max(4.8 * DT));
            Some(camera.update(pose, &n.scenery, ASPECT, DT, false))
        } else {
            self.reverse = None;
            None
        };
        let distinct = matches!(n.brushed, [Some(a), Some(b)] if p.groups[a] == Species::Starling && p.groups[b] == Species::Beetle);
        let ready = [
            p.place == Place::Aviary && p.fitted && n.collar < 1.,
            p.place == Place::Street && p.through,
            p.place == Place::Street && p.toy,
            p.place == Place::Garden && n.trust.beats == 8 && n.trust.following && !p.trusted,
            p.place == Place::Canal && n.river_echo,
            p.place == Place::Aviary && p.mixed() && distinct && n.flick[1] > 0.,
        ];
        for (i, ((name, delay), live)) in SHOTS.into_iter().zip(ready).enumerate() {
            if live && now == *self.started[i].get_or_insert(now) + delay {
                let view = if matches!(name, "paper-ox" | "bend") {
                    reverse?
                } else {
                    chase
                };
                self.saved[i] = true;
                return Some((name, view));
            }
        }
        None
    }

    pub(super) fn check(&self) -> Result<()> {
        for ((name, _), seen) in SHOTS.into_iter().zip(self.saved) {
            if !seen {
                return Err(format!("Missed the {name} effect on the first visit").into());
            }
        }
        Ok(())
    }
}

// Begin at the title, walk diagonally toward the lens, catch the rear
// heel just as it leaves the paving. Use the ordinary wheel and HUD toggle.
pub(super) fn walk(sheet: Option<&mut Sheet>) -> Result<()> {
    let mut s = Session::welcome(Default::default(), None);
    for key in [Key::Enter, Key::KeyH] {
        tap(&mut s, key);
    }
    s.scroll(2.);
    s.mouse_look(vec2(0.13, 0.09), 0.);
    for key in [Key::AltLeft, Key::KeyD, Key::KeyS] {
        s.key(key, true);
    }
    for _ in 0..360 {
        let (p, v) = s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        if p.stride < PI * 3. + 0.48 {
            continue;
        }
        if !s.game.grounded() || !(1.0..2.2).contains(&p.gait_speed) || s.title {
            return Err(
                format!("Expected an Option walk, measured {:.2} m/s", p.gait_speed).into(),
            );
        }
        for at in [p.feet + p.forward() * 0.54, p.feet + Vec3::Y * 1.93] {
            let screen = v.project(at);
            if !screen.is_some_and(|uv| uv.min_element() > 0.07 && uv.max_element() < 0.93) {
                return Err(format!("The walking portrait cropped the Saint at {screen:?}").into());
            }
        }
        if let Some(sheet) = sheet {
            sheet.save("night-walk.png", &s, p, v)?;
        }
        return Ok(());
    }
    Err("The Option walk never completed three steps".into())
}

#[cfg(test)]
mod tests {
    use super::super::{LENGTH, Performance};
    use super::*;
    use cf_gameplay::flight::journey::{TOY, cart};

    #[test]
    fn real_events_open_the_shutter_even_after_a_missed_charge() -> Result<()> {
        let mut s = Session::welcome(Default::default(), None);
        let mut track = Performance::new(true);
        let mut shutter = Shutter::default();
        assert!(shutter.check().is_err());
        let mut saved = Vec::new();
        for _ in 0..LENGTH {
            let (p, v) = track.step(&mut s, |_, _, _| {})?;
            let n = s.night.as_ref().ok_or("No first night")?;
            if let Some((name, view)) = shutter.frame(n, track.tick, p, v) {
                if name == "paper-ox" {
                    for at in [TOY, cart(n.age) + Vec3::Y * 4.] {
                        assert!(
                            view.project(at).is_some_and(
                                |uv| uv.min_element() > 0.09 && uv.max_element() < 0.91
                            ),
                            "lost the little ox on its way to the float at {at} {:?}",
                            view.project(at)
                        );
                    }
                }
                saved.push(name);
            }
        }
        track.check(&s)?;
        shutter.check()?;
        assert_eq!(saved, SHOTS.map(|(name, _)| name));
        Ok(())
    }

    #[test]
    fn option_walk_keeps_the_toe_and_mask_fully_in_frame() -> Result<()> {
        walk(None)
    }
}

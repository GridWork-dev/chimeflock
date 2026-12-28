//! Two control traces, one lens. Keep the paving fixed between shots so
//! the weight-bearing leg, the shoulder and the two arcs can be compared.
use super::{ASPECT, Cue, HZ, Phase, Result, Session, Sheet, View, vec3};
use crate::flight::rehearsal::return_line;

pub(super) fn pair(mut sheet: Option<&mut Sheet>) -> Result<()> {
    let v = View {
        eye: vec3(-3.92, 6.97, 6.81),
        aim: vec3(0.8, 1.63, -4.4),
        aspect: ASPECT,
        fov: 41f32.to_radians(),
    };
    for (bank, name) in [(false, "night-wide.png"), (true, "night-inside.png")] {
        let mut s = Session::default();
        let (mut ring, mut check) = (None, None);
        let mut saved = false;
        for i in 0..2000 {
            return_line(&mut s, i, bank);
            // Clear the yoke after the shared trace ends. This lateral
            // step occurs after the ring and the decision to pivot.
            if i == 900 || i == 956 {
                s.key(super::Key::KeyD, i == 900);
            }
            s.hidden = true;
            let (p, _) = s.advance(1. / f64::from(HZ), ASPECT, |cue, _, _| match cue {
                Cue::Answer => ring = Some(i + 1),
                Cue::Interrupt => check = Some(i + 1),
                _ => {}
            });
            let o = s
                .night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .ok_or("Left the turn")?;
            if o.phase != Phase::Sweep || o.progress() < 0.315 {
                continue;
            }
            if ring != Some(824) || check != bank.then_some(834) || bank != o.interrupted {
                return Err(format!("Unexpected {name} contact {ring:?} or stop {check:?}").into());
            }
            // Keep the mask out of the yoke's silhouette. The ordinary
            // chase-camera cutaway must not eat the horn or the far bell.
            let mask = v.project(p.center()).ok_or("Lost the Saint")?;
            let face = v
                .project(o.origin() + vec3(0., 2.4, 0.))
                .ok_or("Lost the Ox")?;
            let rim = v.project(o.target()).ok_or("Lost the bell")?;
            if mask.x - face.x < 0.236 || face.x - rim.x < 0.102 || mask.x > 0.932 {
                return Err(format!("Overlapping {name} mask {mask} brow {face} rim {rim}").into());
            }
            for at in [o.planted_hoof(), o.bell(-1.), o.bell(1.), o.sweep_point(1.)] {
                if !v
                    .project(at)
                    .is_some_and(|uv| uv.min_element() >= 0.065 && uv.max_element() <= 0.935)
                {
                    return Err(format!("Turn cropped {name} at {at}, {:?}", v.project(at)).into());
                }
            }
            if let Some(sheet) = sheet.as_deref_mut() {
                sheet.save(name, &s, p, v)?;
            }
            saved = true;
            break;
        }
        if !saved {
            return Err(format!("Did not reach {name}").into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_bells_and_the_entire_arc_fit_the_same_lens() -> Result<()> {
        pair(None)
    }
}

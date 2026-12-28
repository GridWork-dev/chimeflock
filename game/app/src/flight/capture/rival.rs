//! The robe's trial through the live session. One pilot feeds the film, its
//! sound, the Scene viewer and the stills.
use super::{BufWriter, Cue, IsTerminal, Result, Score, Session, Sheet, Write};
use crate::flight::rival::pilot::{TICKS, Take};
use cf_gameplay::flight::{DT, rival::Act};

pub(in crate::flight) fn opening() -> Session {
    let mut s = Session::default();
    s.face_rival();
    // The recording has a keyboard and mouse, as most players do.
    s.want_mouse = true;
    s
}

fn finished(s: &Session) -> bool {
    s.rival.as_ref().is_some_and(|b| b.rival.act == Act::Done)
}

/// `--rival-reel` writes raw frames and `--rival-score` the stereo mix.
pub(in crate::flight) fn film(audio_only: bool, bats: bool) -> Result<()> {
    let stdout = std::io::stdout();
    if stdout.is_terminal() {
        return Err("Use the recording tool for binary output".into());
    }
    let mut out = BufWriter::new(stdout.lock());
    let mut sheet = if audio_only {
        None
    } else {
        Some(Sheet::create(1600, 900)?)
    };
    let mut score = Score::new();
    let mut samples = [0f32; 800];
    let mut s = if bats { Session::default() } else { opening() };
    let ticks = if bats { super::bats::TICKS } else { TICKS };
    let mut take = Take::default();
    for tick in 0..ticks {
        let mut sounds = Vec::new();
        let play = |cue, weight, pan| sounds.push((cue, weight, pan));
        let (p, v) = if bats {
            super::bats::step(&mut s, tick, play)?
        } else {
            take.step(&mut s, play)
        };
        if let Some(sheet) = &mut sheet {
            if tick % 2 == 1 {
                sheet.render(&s, p, v);
                out.write_all(&sheet.pixels()?)?;
            }
            continue;
        }
        for (cue, weight, pan) in sounds {
            if !matches!(cue, Cue::Step | Cue::DanceFirst | Cue::DanceSecond) {
                eprintln!("{:.3}s  {cue:?}", f32::from(tick) * DT);
            }
            score.play(cue, weight, pan);
        }
        score.theme(s.theme());
        score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut samples);
        let fade = (f32::from(tick) / 28.)
            .min(f32::from(ticks - 1 - tick) / 118.)
            .min(1.);
        for value in &mut samples {
            *value *= fade;
        }
        out.write_all(bytemuck::cast_slice(&samples))?;
    }
    out.flush()?;
    if bats {
        return Ok(());
    }
    if !finished(&s) {
        return Err("The recording ended before the bow did".into());
    }
    eprintln!("The robe. Each exchange lost and then won, and the bow.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::capture::View;
    use glam::Vec3;
    use std::path::Path;

    /// `CF_RIVAL_AT` lists seconds. A trailing `c` moves the lens close to
    /// the robe and `f` looks at the front of it.
    #[test]
    #[ignore = "writes stills to CF_RIVAL_STILLS"]
    fn rival_stills() -> Result<()> {
        let folder = std::env::var_os("CF_RIVAL_STILLS").ok_or("Set CF_RIVAL_STILLS")?;
        let folder = Path::new(&folder);
        let list = std::env::var("CF_RIVAL_AT").unwrap_or_else(|_| "1,2.5,4".into());
        let shots: Vec<(u16, &str, char)> = list
            .split(',')
            .map(|item| {
                let lens = item.chars().last().filter(|c| c.is_alphabetic());
                let time = item.trim_end_matches(char::is_alphabetic);
                let tick = time.parse::<f32>().map(|t| (t / DT) as u16)?;
                Ok((tick, item, lens.unwrap_or('p')))
            })
            .collect::<Result<_>>()?;
        let mut sheet = Sheet::create(1600, 900)?;
        let mut s = opening();
        let mut take = Take::default();
        for tick in 0..TICKS {
            let act = s.rival.as_ref().map(|b| (b.rival.act, b.rival.lights));
            let (p, v) = take.step(&mut s, |cue, _, _| {
                if !matches!(cue, Cue::Step | Cue::DanceFirst | Cue::DanceSecond) {
                    eprintln!("{:.2}s {cue:?}", f32::from(tick) * DT);
                }
            });
            let now = s.rival.as_ref().map(|b| (b.rival.act, b.rival.lights));
            if now != act {
                eprintln!("{:.2}s {now:?}", f32::from(tick) * DT);
            }
            for &(at, name, lens) in &shots {
                if at != tick {
                    continue;
                }
                let robe = s.rival.as_ref().ok_or("Lost the trial")?.rival.pose;
                let near = |way: Vec3| View {
                    eye: robe.center() + way * 3. + Vec3::Y * 0.5,
                    aim: robe.center() + Vec3::Y * 0.1,
                    fov: 0.72,
                    ..v
                };
                let side = robe.forward().cross(Vec3::Y);
                let view = match lens {
                    'c' => near((side * 0.8 - robe.forward()).normalize()),
                    'f' => near((side * 0.5 + robe.forward()).normalize()),
                    _ => v,
                };
                s.hidden = lens != 'p';
                sheet.render(&s, p, view);
                s.hidden = false;
                let path = folder.join(format!("{name}.png"));
                cf_runtime::readback::write_png(&path, 1600, 900, &sheet.pixels()?)?;
            }
        }
        assert!(finished(&s));
        Ok(())
    }
}

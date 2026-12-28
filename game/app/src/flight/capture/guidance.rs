//! Stills of every guidance level. Run with a folder in
//! CF_GUIDANCE_STILLS and `cargo test guidance_stills -- --ignored`.
//! Synthetic sessions and the offscreen target only. Nothing is shown.
use super::{Result, Session, Sheet};
use crate::flight::camera::View;
use cf_gameplay::flight::{
    HZ, Pose,
    ceremony::REACH,
    journey::{Place, Progress},
};
use glam::{Vec3, vec2};
use std::path::Path;
use winit::keyboard::KeyCode as Key;

const NAMES: [&str; 3] = ["full", "light", "off"];
const SIZE: (u32, u32) = (1280, 720);
const ASPECT: f32 = 16. / 9.;

fn level(s: &mut Session, i: usize) {
    s.options.guidance = crate::flight::guidance::Level::ALL[i];
}

fn journey(place: Place, i: usize) -> Session {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place,
        fitted: true,
        through: true,
        ..Progress::default()
    });
    level(&mut s, i);
    // Show the same muted, still and particle-free frame at every level.
    s.options.muted = true;
    s.options.steady = true;
    s.options.effects.particles = false;
    // Let the opening fade clear before any still.
    for _ in 0..(2 * HZ as usize) {
        s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
    }
    s
}

// A closing pass inside the strike buffer, just short of reach. `gap` is
// the distance past reach: positive folds the wings, negative opens them.
fn loose(i: usize) -> Result<(Session, Pose, View)> {
    near(i, 0.21)
}

fn near(i: usize, gap: f32) -> Result<(Session, Pose, View)> {
    let mut s = journey(Place::Square, i);
    let (_, base) = s.advance(0., ASPECT, |_, _, _| {});
    let o = s
        .night
        .as_mut()
        .and_then(|n| n.ox.as_mut())
        .ok_or("Missing Ox")?;
    o.loose = 0.9;
    let at = o.target() - Vec3::Y * 1.16;
    s.game.pose = Pose {
        feet: at + Vec3::X * (REACH + gap),
        velocity: Vec3::NEG_X * 12.,
        airborne: 0.5,
        ..s.game.pose
    };
    let p = s.game.pose;
    let v = View {
        eye: p.center() + Vec3::X * 4.8 + Vec3::Y * 1.3 + Vec3::Z * 0.9,
        aim: p.center() - Vec3::X * 2.,
        fov: base.fov,
        aspect: ASPECT,
    };
    Ok((s, p, v))
}

fn charge(i: usize) -> (Session, Pose, View) {
    let mut s = journey(Place::Street, i);
    s.key(Key::ShiftLeft, true);
    for _ in 0..HZ as usize {
        s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
    }
    let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
    (s, p, v)
}

fn behind(i: usize) -> (Session, Pose, View) {
    let mut s = journey(Place::Street, i);
    s.advance(0.02, ASPECT, |_, _, _| {});
    s.turn(vec2(std::f32::consts::PI * 0.9, 0.));
    let (p, v) = s.advance(0.02, ASPECT, |_, _, _| {});
    (s, p, v)
}

/// Tells a cloth colour from the rest of the frame.
type Cloth = fn([f32; 3]) -> bool;

/// Saturated gold brocade.
fn gold([r, g, b]: [f32; 3]) -> bool {
    r > 170. && g > 110. && g < r * 0.9 && b < g * 0.6
}

/// The Ox's red cloth.
fn red([r, g, b]: [f32; 3]) -> bool {
    r > 140. && g < r * 0.45 && b < r * 0.45
}

// Share of a cloth where the lens wings sit, either side of the centre
// dot. Coral wing and dark keyline pixels are not counted.
fn share(rgba: &[u8], cloth: Cloth) -> f32 {
    let (w, h) = (SIZE.0 as i32, SIZE.1 as i32);
    let (mut hit, mut all) = (0., 0.);
    for y in h / 2 - 6..h / 2 + 12 {
        for x in w / 2 - 16..w / 2 + 16 {
            if (x - w / 2).abs() < 4 {
                continue;
            }
            let k = ((y * w + x) * 4) as usize;
            let [r, g, b] = [rgba[k], rgba[k + 1], rgba[k + 2]].map(f32::from);
            let coral = r > 200. && (110. ..190.).contains(&g) && (80. ..160.).contains(&b);
            if coral || r.max(g).max(b) < 45. {
                continue;
            }
            all += 1.;
            if cloth([r, g, b]) {
                hit += 1.;
            }
        }
    }
    if all > 0. { hit / all } else { 0. }
}

// The same pass with the lens held over the most of one cloth on the Ox.
fn over(sheet: &mut Sheet, gap: f32, cloth: Cloth) -> Result<(Session, Pose, View)> {
    let i = 0;
    let (s, p, v) = near(i, gap)?;
    let mut best = (-1., v);
    for dy in -16..=16 {
        for dz in -8..=8 {
            let aim = v.aim + Vec3::new(0., dy as f32 * 0.08, dz as f32 * 0.08);
            let view = View { aim, ..v };
            sheet.render(&s, p, view);
            let share = share(&sheet.pixels()?, cloth);
            if share > best.0 {
                best = (share, view);
            }
        }
    }
    eprintln!("cloth share around the lens {:.2}", best.0);
    Ok((s, p, best.1))
}

fn save(sheet: &mut Sheet, folder: &Path, name: &str, s: &Session, p: Pose, v: View) -> Result<()> {
    sheet.render(s, p, v);
    let bytes = sheet.pixels()?;
    let path = folder.join(format!("{name}.png"));
    cf_runtime::readback::write_png(&path, SIZE.0, SIZE.1, &bytes)?;
    eprintln!("{}", path.display());
    Ok(())
}

#[test]
#[ignore = "writes stills to CF_GUIDANCE_STILLS"]
fn guidance_stills() -> Result<()> {
    let Some(folder) = std::env::var_os("CF_GUIDANCE_STILLS") else {
        return Err("Set CF_GUIDANCE_STILLS to an empty folder".into());
    };
    let folder = Path::new(&folder);
    let mut sheet = Sheet::create(SIZE.0, SIZE.1)?;
    for (i, name) in NAMES.into_iter().enumerate() {
        let (s, p, v) = loose(i)?;
        save(&mut sheet, folder, &format!("loose-bell-{name}"), &s, p, v)?;
        let (s, p, v) = charge(i);
        save(&mut sheet, folder, &format!("full-charge-{name}"), &s, p, v)?;
        let (s, p, v) = near(i, -0.05)?;
        save(&mut sheet, folder, &format!("open-wings-{name}"), &s, p, v)?;
        let (s, p, v) = behind(i);
        save(
            &mut sheet,
            folder,
            &format!("off-screen-goal-{name}"),
            &s,
            p,
            v,
        )?;
    }
    let cloths: [(&str, Cloth); 2] = [("gold", gold), ("red", red)];
    for ((stage, gap), (name, cloth)) in [("folded", 0.21), ("open", -0.05)]
        .into_iter()
        .flat_map(|s| cloths.map(|c| (s, c)))
    {
        let (s, p, v) = over(&mut sheet, gap, cloth)?;
        save(
            &mut sheet,
            folder,
            &format!("{stage}-wings-over-{name}-full"),
            &s,
            p,
            v,
        )?;
    }
    Ok(())
}

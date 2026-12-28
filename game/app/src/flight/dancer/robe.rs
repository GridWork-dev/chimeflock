//! The Saint's cut with nobody inside. The bones, sleeves, skirts and wings
//! are the Saint's own in undyed cloth. An empty hood replaces the mask, and
//! the sash, the flock and every red thread stay behind.
use super::*;
use crate::flight::ink::mix;

const CLOTH: u32 = 0xe9f1f7;
const FOLD: u32 = 0x7f8db0;
const VOID: u32 = 0x04060c;
const EMBER: u32 = 0xffb43f;
const SOCKET: u32 = 0xb9c2d6;

/// `wind` draws the empty sleeves back before a leap. `lights` of the three
/// collar lamps burn, and `glow` lifts the newest one while it catches.
pub(in crate::flight) fn draw_robe(m: &mut Mesh, p: &Pose, wind: f32, lights: u8, glow: f32) {
    let start = m.vertices.len();
    let mot = &Motion::prepared(p, wind, None);
    let rig = build_rig(p, mot);
    if rig.pelvis.scale > 0.001 {
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            draw_leg(m, &rig, mot, rig.legs[i]);
            draw_arm_and_sleeve(m, &rig, mot, rig.arms[i], side);
        }
        draw_torso_and_obi(m, &rig, mot);
        draw_layered_skirt(m, &rig, mot);
    }
    plumage::train(m, &rig, mot);
    for side in [-1., 1.] {
        let wing = Wing {
            frame: rig.mantle,
            mot,
            side,
        };
        wing.draw(m);
        wing.epaulette(m);
    }
    // Bleach the whole costume. Only light and shade survive the dye.
    for v in &mut m.vertices[start..] {
        let [r, g, b, _] = v.color;
        let shade = f32::from(r.max(g).max(b)) / 255.;
        let [_, r, g, b] = mix(FOLD, CLOTH, shade.sqrt() * 1.15).to_be_bytes();
        v.color = [r, g, b, Material::Silk as u8];
        v.glow = 0.34 + 0.3 * shade;
    }
    hood(m, rig.mask);
    lamps(m, rig.mask, lights, glow);
}

// A deep cowl, open at the front onto nothing at all.
fn hood(m: &mut Mesh, mask: Frame) {
    const ARC: usize = 12;
    let ring = |z: f32, wide: f32, tall: f32, drop: f32| -> [Vec3; ARC + 1] {
        std::array::from_fn(|i| {
            let a = (i as f32 / ARC as f32 - 0.5) * 5.3;
            mask.point(Vec3::new(
                wide * a.sin(),
                0.015 + tall * a.cos() - drop,
                z + 0.05 * (1. - a.cos()),
            ))
        })
    };
    let cloth = [
        ring(-0.175, 0.168, 0.212, 0.),
        ring(-0.05, 0.196, 0.232, 0.004),
        ring(0.095, 0.176, 0.192, 0.018),
        ring(0.215, 0.108, 0.112, 0.055),
        ring(0.36, 0.048, 0.05, 0.13),
        ring(0.50, 0.008, 0.01, 0.235),
    ];
    let old = m.material;
    m.material = Material::Silk;
    for (row, pair) in cloth.windows(2).enumerate() {
        for i in 0..ARC {
            let shade = if (i + row) % 2 == 0 { 0.96 } else { 0.8 };
            m.quad(
                pair[0][i],
                pair[1][i],
                pair[1][i + 1],
                pair[0][i + 1],
                mix(FOLD, CLOTH, shade),
                0.62,
            );
        }
    }
    let lip = ring(-0.19, 0.148, 0.188, 0.);
    let throat = ring(-0.02, 0.128, 0.16, 0.01);
    let end = mask.point(Vec3::new(0., 0., 0.02));
    for i in 0..ARC {
        m.quad(
            cloth[0][i],
            cloth[0][i + 1],
            lip[i + 1],
            lip[i],
            CLOTH,
            0.85,
        );
        m.quad(lip[i], lip[i + 1], throat[i + 1], throat[i], VOID, 0.);
        m.tri(throat[i], throat[i + 1], end, VOID, 0.);
    }
    m.tri(throat[0], throat[ARC], end, VOID, 0.);
    m.material = old;
}

// Three round lamps sit in front of the collar and three behind it, so a
// catch can be counted from either side.
fn lamps(m: &mut Mesh, mask: Frame, lights: u8, glow: f32) {
    let old = m.material;
    m.material = Material::Chime;
    for back in [-1., 1.] {
        for (i, angle) in LAMP_ANGLES.into_iter().enumerate() {
            let lit = i < usize::from(lights);
            let newest = lit && i + 1 == usize::from(lights);
            let at = mask.point(Vec3::new(
                angle.sin() * 0.25 * back,
                -0.185 + 0.05 * angle.sin().abs(),
                angle.cos() * 0.235 * back,
            ));
            let swell = if newest { glow } else { 0. };
            // An empty setting stays close to the cloth. Three dark ones
            // read as a face on the back of the hood.
            let size = mask.scale * if lit { 0.056 + 0.035 * swell } else { 0.03 };
            let (color, shine) = if lit {
                (EMBER, 2.6 + 2.6 * swell)
            } else {
                (SOCKET, 0.3)
            };
            m.oval(at, Vec3::splat(size), 8, 6, color, shine);
        }
    }
    m.material = old;
}

//! The hall after the ferry promise. The invitation marks stay low and
//! quiet. Only the active performance unfurls its full set of silks.
mod loom;
mod sash;
use super::*;
use crate::flight::silk::{self, filament};
use cf_gameplay::flight::journey::{
    Lead,
    opera::{Act, Beat, RACE_TICKS, reprise::*},
};

const CORAL: u32 = 0xfa655d;
const PEARL: u32 = 0xffefc9;

pub(super) fn performance(n: &Journey, t: f32) -> Option<(usize, f32)> {
    let act = n.hall.act;
    let pin = n.progress.outing.pin;
    let result = n.hall.last_result(t);
    let stage = match act {
        Act::Ready => Some(0),
        Act::Race { gates, .. } => Some(usize::from(gates) + 1),
        Act::Idle => match result {
            Some(Beat::Landed(_)) => Some(5),
            Some(Beat::Time | Beat::Rail) => Some(6),
            _ if pin == Lead::Race => Some(0),
            _ => None,
        },
        _ => None,
    }?;
    let boat = if stage == 0 {
        0.
    } else {
        n.hall
            .boat_start
            .map_or(0., |s| (t - s) / (DT * f32::from(RACE_TICKS)))
    };
    Some((stage, boat))
}
pub(super) fn draw(
    m: &mut Mesh,
    n: &Journey,
    g: &Flight,
    p: Pose,
    t: f32,
    motion: Motion,
    mark: Waymark,
) {
    if let Some((stage, boat)) = performance(n, t) {
        rain::draw(
            m,
            t,
            motion,
            stage,
            boat,
            mark,
            n.hall.landing == Landing::Drop,
        );
    } else {
        rain::invitation(m, t, motion, mark);
    }
    if !matches!(n.hall.act, Act::Race { .. } | Act::Ready) {
        loom::draw(m, n, g, p, t, motion, mark);
    }
}

/// A jointed paper crane on the second scrim, facing the painted one.
/// The wing tips follow the elbow a beat late. The other singer's final
/// pull folds the puppet back into the waterline as the moon comes down.
pub(super) fn shadow(m: &mut Mesh, drop: f32, spread: f32, t: f32) {
    let center = vec3(0., WATER + 5.16 * (1. - drop) + 0.08, -24.66);
    let pt = |x, y| center + vec3(x, y, 0.) * spread;
    let dye = 0x21132e;
    let wine = 0x5d1a39;
    let stroke = |m: &mut Mesh, a: Vec3, b: Vec3, w: f32, tint| {
        let n = (b - a).cross(Vec3::Z).normalize_or_zero();
        stripe(m, a, b, n * w * spread, tint, 0.26);
    };
    m.material = Material::Silk;
    let wing = (t * 2.35).sin();
    let body = pt(0., 0.55 + wing * 0.071);
    // Two separate spars, then a row of long, parted primaries.
    for (sign, ink) in [(-1., wine), (1., dye)] {
        let top = body + vec3(sign * 1.21, 0.97 + 0.27 * wing, 0.) * spread;
        let wrist = top + vec3(sign * 1.13, -0.15 + 0.19 * (t * 2.35 - 0.46).sin(), 0.) * spread;
        let fold = body + vec3(sign * 1.21, 0.21, 0.) * spread;
        m.quad(body, top, wrist, fold, ink, 0.26);
        for k in 0..9 {
            let f = k as f32 / 9.;
            let base = fold.lerp(wrist, f);
            let end = fold.lerp(wrist, f + 1. / 9.);
            let tip = base
                + vec3(
                    sign * (1.24 + f * 0.63),
                    -0.44 + f * 1.09 + 0.28 * (t * 2.35 - 0.7 - f * 0.42).sin(),
                    0.,
                ) * spread;
            let spine = base.lerp(tip, 0.57) + Vec3::Y * 0.16 * spread;
            m.quad(base, end, spine, base.lerp(tip, 0.44), ink, 0.24);
            m.tri(spine, base.lerp(tip, 0.44), tip, ink, 0.19);
        }
        stroke(m, body, top, 0.047, ink);
        stroke(m, top, wrist, 0.046, ink);
    }
    let hip = pt(0.68, 0.43);
    m.quad(
        body - Vec3::X * 0.31 * spread,
        body + Vec3::Y * 0.32 * spread,
        hip,
        pt(0.12, 0.22),
        dye,
        0.2,
    );
    for k in 0..3 {
        let k = k as f32;
        m.tri(
            hip,
            pt(0.07, 0.24),
            pt(1.83 + k * 0.38, 0.03 + k * 0.12),
            dye,
            0.2,
        );
    }
    let neck =
        |u: f32| body + vec3(-0.12 - 0.83 * u + 0.21 * (u * TAU).sin(), 1.05 * u, 0.012) * spread;
    for k in 0..12 {
        let u = k as f32 / 12.;
        stroke(m, neck(u), neck(u + 1. / 12.), 0.121 - 0.063 * u, dye);
    }
    let head = neck(1.);
    let x = Vec3::X * spread;
    let y = Vec3::Y * spread;
    let n = Vec3::Z * 0.008;
    m.quad(
        head - x * 0.29,
        head + y * 0.166,
        head + x * 0.17,
        head - y * 0.13,
        dye,
        0.14,
    );
    m.tri(
        head - y * 0.092,
        head + y * 0.059,
        head - x * 1.14 - y * 0.27,
        dye,
        0.18,
    );
    m.tri(
        head - x * 0.16 + y * 0.094 + n,
        head + x * 0.064 + y * 0.26 + n,
        head + x * 0.14 + y * 0.063 + n,
        0xd52729,
        0.66,
    );
    m.tri(
        head - x * 0.19 + n,
        head - x * 0.075 + y * 0.05 + n,
        head - x * 0.074 - y * 0.016 + n,
        HONEY,
        0.91,
    );
}

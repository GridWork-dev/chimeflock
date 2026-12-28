//! A light version of the title portrait's fired enamel, cuffs and head pins.
//! Wearable pieces follow their bone, including the fold into the flying mask.
use super::*;
use glam::vec3;

pub(super) fn hand(m: &mut Mesh, chest: Frame, wrist: Vec3, dir: Vec3, side: f32, mot: &Motion) {
    // Rotate in chest space to keep a continuous mitten silhouette as a
    // sleeve changes from hanging straight down to reaching overhead.
    let local = chest.rot.conjugate() * dir;
    let f = Frame {
        origin: wrist,
        rot: chest.rot * Quat::from_rotation_arc(Vec3::NEG_Z, local),
        scale: chest.scale,
    };
    let curl = (0.33 + mot.gait.run * 0.67)
        * (1. - mot.palms)
        * (1. - mot.response.cast(side))
        * (1. - mot.windup);
    let p = |x, y, length: f32| f.point(vec3(side * x, y, -length));
    let palm = p(0., 0., 0.076);
    let up = f.dir(Vec3::Y);
    let sc = f.scale;
    emit_limb_segment(
        m,
        wrist,
        palm,
        0.026 * sc,
        0.021 * sc,
        0.026 * sc,
        0.038 * sc,
        up,
        IVORY_SHADE,
        0.26,
    );
    let knuckle = p(-0.005 * curl, 0., 0.122 - 0.012 * curl);
    let tips = p(-0.01 - 0.045 * curl, -0.004, 0.153 - 0.044 * curl);
    emit_limb_segment(
        m,
        palm,
        knuckle,
        0.021 * sc,
        0.014 * sc,
        0.038 * sc,
        0.033 * sc,
        up,
        IVORY_MAIN,
        0.31,
    );
    emit_limb_segment(
        m,
        knuckle,
        tips,
        0.014 * sc,
        0.008 * sc,
        0.033 * sc,
        0.016 * sc,
        up,
        IVORY_SHADE,
        0.24,
    );
    let base = p(0., 0.018, 0.021);
    let tip = p(-0.026 - 0.007 * curl, 0.051 - 0.015 * curl, 0.081);
    emit_limb_segment(
        m,
        base,
        tip,
        0.017 * sc,
        0.009 * sc,
        0.013 * sc,
        0.008 * sc,
        up,
        IVORY_MAIN,
        0.28,
    );
}

pub(super) fn temples(m: &mut Mesh, mask: Frame, mot: &Motion) {
    for side in [-1., 1.] {
        // Set the pin against the dark rim, between the two porcelain
        // shells. The small rosette echoes the much closer title portrait.
        let p = |x, y, z| mask.point(vec3(side * x, y, z));
        let center = p(0.145, 0.013, 0.009);
        let facet = |i: usize, x, r: f32| {
            let a = (i % 8) as f32 * TAU / 8.;
            p(x, 0.013 + r * a.cos(), 0.009 + r * a.sin())
        };
        for i in 0..8 {
            let arc = |x, r| [facet(i, x, r), facet(i + 1, x, r)];
            let [a, b] = arc(0.106, 0.042);
            let [c, d] = arc(0.13, 0.038);
            let [e, f] = arc(0.136, 0.023);
            m.quad(a, b, d, c, GOLD_DARK, 0.22);
            m.quad(
                c,
                d,
                f,
                e,
                if i % 2 == 0 { GOLD_BRIGHT } else { GOLD_RICH },
                0.47,
            );
            m.tri(e, f, center, VERMILION_BRIGHT, 0.43 + 0.6 * mot.windup);
        }
        pendant(m, mask, center, side, mot);
        // Fire a fine gilt line under each opening. Follow the curve of
        // the lower lid so it stays distinct from the light behind it.
        let lash = |t: f32, offset| {
            let v = 0.045 + 0.216 * t - 4. * t * (1. - t) * (0.18 - 0.07 * t);
            porcelain(mask, side * (0.095 + 0.585 * t), v - offset, true, 0.004)
        };
        for i in 0..8 {
            let a = i as f32 / 8.;
            let b = a + 0.125;
            m.quad(
                lash(a, 0.026),
                lash(b, 0.026),
                lash(b, 0.057),
                lash(a, 0.057),
                GOLD_RICH,
                0.46,
            );
        }
        // A fine gold seam follows the nape and turns under the chin.
        // Keep clear of the red swallow and the three moving collar lamps.
        for i in 0..8 {
            let line = |t: f32, width| {
                let u = 0.78 - 0.23 * (2. * t - 1.).powi(2);
                porcelain(mask, (u + width) * side, 0.88 - t * 1.62, false, 0.005)
            };
            let a = i as f32 / 8.;
            let b = a + 0.125;
            m.quad(
                line(a, 0.),
                line(a, 0.04),
                line(b, 0.04),
                line(b, 0.),
                GOLD_RICH,
                0.53,
            );
        }
    }
}

// A short, jointed cord hangs from the pin. Each section follows the
// last with fixed length even on a dive or the compression of a landing.
fn pendant(m: &mut Mesh, mask: Frame, pin: Vec3, side: f32, mot: &Motion) {
    let stream = 0.68 * mot.air_speed + 0.32 * mot.scatter;
    let across = mask.dir(Vec3::X) * mask.scale;
    let mut at = pin;
    let mut last = Vec3::NEG_Y;
    for i in 0..4 {
        let t = i as f32 / 3.;
        let sway = 0.12 * mot.wind(1.8 * t + side) + 0.15 * mot.bank;
        let step = (mot.stride - 1.2 * t).cos() * mot.ground * mot.gait.moving;
        let trail = 0.21 + 1.1 * stream + 0.35 * mot.windup + side * 0.11 * step;
        let local = vec3(
            side * (0.38 - 0.32 * t) + sway,
            0.34 * t * mot.landing,
            trail,
        );
        last = (mask.dir(local) - Vec3::Y * (1. - 0.85 * stream)).normalize_or(Vec3::NEG_Y);
        let tip = at + last * (0.027 * mask.scale);
        let width = across * 0.007;
        m.quad(
            at - width,
            at + width,
            tip + width,
            tip - width,
            VERMILION,
            0.34,
        );
        at = tip;
    }
    let axis = last.cross(across).normalize_or(mask.dir(Vec3::Z)) * mask.scale;
    let front = at + axis * 0.014;
    let back = at - axis * 0.014;
    let top = at - last * (0.022 * mask.scale);
    let end = at + last * (0.024 * mask.scale);
    for edge in [at - across * 0.017, at + across * 0.017] {
        m.tri(top, edge, front, GOLD_BRIGHT, 0.52);
        m.tri(top, back, edge, GOLD_RICH, 0.41);
        m.tri(front, edge, end, GOLD_RICH, 0.43);
        m.tri(back, end, edge, GOLD_DARK, 0.41);
        let fringe = end + last * (0.045 * mask.scale) + (edge - at) * 0.89;
        m.tri(end, end.lerp(edge, 0.45), fringe, VERMILION_BRIGHT, 0.39);
    }
}

#[cfg(test)]
mod tests;

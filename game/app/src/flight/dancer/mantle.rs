//! The shoulder fan and second lap of silk follow the same frames as the
//! mantle and skirt. Only the free ends move independently of the lining.
use super::*;
use crate::flight::ink::mix;
use glam::vec3;

impl Wing<'_> {
    pub(super) fn flex(&self, vane: &mut plumage::Vane, u: f32, length: f32, pair: f32) {
        let m = self.mot;
        let load = m.hem - 0.65 * m.landing;
        let beat = m.downstroke(u, length);
        let ripple = m.wind(4.8 * u + 1.7 * length + self.side * 0.24);
        let step = (m.stride - 2.4 * length - u).cos() * self.side * m.gait.moving * m.ground;
        let tip =
            length * length * smoothstep(0.13, 0.93, u) * (1. - m.response.cast(self.side)).powi(2);
        let lag = 0.055 * step + 0.022 * ripple + 0.12 * load - 0.14 * beat;
        let turn = m.bank * self.side * m.flight;
        let gain = m.cut.plumes;
        vane.sweep += self.frame.dir(vec3(
            self.side * (0.116 + gain * (0.115 * load + 0.054 * turn)),
            0.039 * pair + gain * lag,
            0.06 * pair + gain * (0.106 * m.stream + 0.038 * step - 0.072 * turn),
        )) * tip;
        vane.twist += self.frame.dir(Vec3::Z.lerp(Vec3::Y, m.scatter))
            * tip
            * gain
            * (0.065 * turn + 0.34 * lag);
    }

    // Three overlapping lance-shaped coverts wrap from the front of the
    // shoulder to the back. Each returns with its own group.
    pub(super) fn epaulette(&self, mesh: &mut Mesh) {
        let m = self.mot;
        let dye = m.dye();
        let out = self.frame.dir(Vec3::X) * self.side;
        let up = self.frame.dir(Vec3::Y);
        let back = self.frame.dir(Vec3::Z);
        let open = m.scatter;
        for row in 0..3 {
            let r = row as f32;
            let missing = m.petals[row];
            let flutter = m.cut.plumes
                * (0.10 * (m.hem - m.landing * 0.74)
                    + 0.026 * m.wind(1.8 * r + self.side)
                    + 0.043 * self.side * m.ground * m.gait.run * (m.stride - r * 0.55).cos());
            let root = self.point(0.31, 0.01 + 0.12 * r, 0.008);
            let rim = self.point(0.99, 0.09 + 0.26 * r, 0.005);
            let end = rim
                + out * (0.167 - 0.034 * r + 0.056 * m.windup)
                + up * ((0.131 - 0.053 * r) * (1. - open) + flutter)
                + back * (0.130 * r + 0.007);
            let tip = root.lerp(
                end,
                (1. - 0.78 * missing) * (1. - 0.51 * m.response.cast(self.side)),
            );
            let tip = over_street(tip, 0.026, 0.16);
            let across = (back * (0.118 + 0.022 * open) + up * (0.083 - 0.045 * open))
                * (1. - 0.85 * missing);
            let high = (up - back * 0.56) * 0.055;
            let c = root.lerp(tip, 0.46) + high * 0.15 + up * 0.024 * (1. - missing);
            let l = over_street(c - across, 0.016, 0.12);
            let h = over_street(c + across, 0.016, 0.12);
            let ridge = over_street(c + high, 0.026, 0.12);
            let catch = mix(dye.shoulder, 0x88e5df, 0.36 - 0.10 * r);
            mesh.tri(root, l, ridge, dye.main, 0.10);
            mesh.tri(l, tip, ridge, mix(dye.sheen, catch, 0.56), 0.19);
            mesh.tri(root, ridge, h, dye.fold, 0.04);
            mesh.tri(ridge, tip, h, catch, 0.2);
            let nib = ridge.lerp(tip, 0.68);
            mesh.tri(
                l.lerp(tip, 0.54) + high * 0.045,
                tip,
                nib + high * 0.045,
                GOLD_RICH,
                0.36,
            );
            mesh.tri(
                nib + high * 0.045,
                tip,
                h.lerp(tip, 0.54) + high * 0.045,
                IVORY_MAIN,
                0.37,
            );
            // Slender split rachis, drawn on top of the folded faces.
            let base = root.lerp(ridge, 0.25);
            mesh.tri(
                base,
                ridge - across * 0.087 + high * 0.08,
                tip,
                GOLD_BRIGHT,
                0.35,
            );
            mesh.tri(
                base,
                tip,
                ridge + across * 0.09 + high * 0.08,
                GOLD_RICH,
                0.23,
            );
        }
    }
}

// Cut the outer layer short enough to reveal the long lining in a stride.
// The two ink faces meet at an off-centre pleat, piped with warm silk.
pub(super) fn lap(
    mesh: &mut Mesh,
    mid: &[Vec3; 6],
    left: &[Vec3; 6],
    right: &[Vec3; 6],
    rad: Vec3,
    m: &Motion,
    index: usize,
) {
    let dye = m.dye();
    let side = if index.is_multiple_of(2) { 1. } else { -1. };
    let sway = m.cut.robe * (0.034 * m.wind(index as f32) + 0.11 * m.hem + 0.058 * m.gait.run);
    let mut edge = [mid[0]; 3];
    for i in 0..=3 {
        let t = i as f32 / 3.;
        let spread = (right[i] - left[i]) * 0.60;
        let bias = side * t * t * 0.36;
        let ridge = mid[i] + rad * (0.032 + t * t * (0.062 + sway)) + spread * bias;
        let fold = ridge - rad * (0.026 + 0.018 * t);
        let next = [fold - spread, ridge, fold + spread];
        if i > 0 {
            mesh.quad(edge[0], edge[1], next[1], next[0], dye.main, 0.10);
            mesh.quad(edge[1], edge[2], next[2], next[1], dye.sheen, 0.13);
        }
        edge = next;
    }
    let apex = mid[3].lerp(mid[4], if index == 0 { 0.38 } else { 0.76 }) + rad * (0.115 + sway);
    for (j, colour) in [dye.quill, dye.shoulder].into_iter().enumerate() {
        let a = edge[j];
        let b = edge[j + 1];
        mesh.tri(a, b, apex, colour, 0.19);
        let corner = edge[2 * j];
        mesh.tri(
            corner + rad * 0.003,
            corner.lerp(edge[1], 0.22) + rad * 0.004,
            apex + rad * 0.006,
            if index < 3 { GOLD_BRIGHT } else { GOLD_RICH },
            0.41,
        );
    }
}

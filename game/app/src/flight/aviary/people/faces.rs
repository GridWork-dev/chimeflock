//! Hairpins, folded paper and lacquered thread mark each dancer by silhouette.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hair {
    Pins,
    Knots,
    Plumes,
    Horns,
    Braids,
}

impl Figure {
    pub(super) fn head(self, m: &mut Mesh, c: Vec3, yaw: f32, style: Hair, t: f32, gust: f32) {
        let elder = style == Hair::Pins;
        let hair = if elder { 0x596080 } else { HAIR };
        let k = if elder { 1. } else { 1.19 };
        let head = Self {
            feet: self.at(c),
            yaw: self.yaw + yaw,
            scale: self.scale * k,
            pitch: self.tilt,
            ..self
        };
        let q = |x, y, z| head.at(vec3(x, y, z));
        let size = head.scale;
        let side = q(1., 0., 0.) - head.feet;
        let up = Vec3::Y * size;
        let ahead = q(0., 0., 1.) - head.feet;
        let cap = |m: &mut Mesh, p: Vec3, r: Vec3, ink: u32| {
            if r.max_element() <= 0.06 {
                bead(m, p, side * r.x, up * r.y, ahead * r.z, ink);
            } else {
                self.cut.oval(m, p, r * size, 9, 5, ink, 0.2);
            }
        };
        cap(m, q(0., 0., 0.), vec3(0.162, 0.185, 0.157), SKIN);
        cap(m, q(0., 0.039, -0.059), vec3(0.182, 0.191, 0.168), hair);
        cap(m, q(0., 0.125, -0.006), vec3(0.171, 0.114, 0.164), hair);
        let smile = |m: &mut Mesh, x: f32, y: f32, r: f32, z: f32, c: u32| {
            for sign in [-1., 1.] {
                let a = q(x, y - 0.009, z);
                let b = q(x + sign * r, y + 0.002, z - 0.008);
                cord(m, a, b, 0.008 * size, c);
            }
        };
        smile(m, 0., -0.081, 0.046, 0.147, MULBERRY);
        m.tri(
            q(-0.018, -0.035, 0.15),
            q(0., 0.022, 0.156),
            q(0.021, -0.037, 0.173),
            WARM,
            0.39,
        );
        // Each child catches a short blink on a different part of the quiet bar.
        let blink = ((t.rem_euclid(3.6) - 3.17).abs() / 0.097).clamp(0.14, 1.);
        for sign in [-1., 1.] {
            let x = sign * 0.062;
            let brow = [q(sign * 0.036, 0.057, 0.159), q(sign * 0.109, 0.044, 0.116)];
            cord(m, brow[0], brow[1], 0.013 * size, hair);
            if elder {
                smile(m, x, 0.013, 0.032, 0.147, HAIR);
                let eye = q(x, 0.012, 0.159);
                if self.cut.fine() {
                    loop_band(m, eye, side * 0.058, up * 0.052, 0.84, GOLD, 0.7);
                } else {
                    let rim = [up * 0.052, side * 0.058, up * -0.052, side * -0.058];
                    for i in 0..4 {
                        cord(m, eye + rim[i], eye + rim[(i + 1) % 4], 0.009 * size, GOLD);
                    }
                }
            } else {
                cap(m, q(x, 0.009, 0.15), vec3(0.023, 0.034 * blink, 0.017), INK);
                if self.cut.fine() {
                    cap(
                        m,
                        q(x + 0.003, 0.009 + 0.009 * blink, 0.165),
                        Vec3::splat(0.008 * blink),
                        PAPER,
                    );
                }
            }
            cap(
                m,
                q(sign * 0.108, -0.049, 0.105),
                vec3(0.03, 0.019, 0.019),
                0xcf6045,
            );
            let ear = q(sign * 0.154, -0.012, -0.012);
            cap(m, ear, vec3(0.034, 0.049, 0.036), SKIN);
            if elder {
                let knot = q(
                    sign * 0.143,
                    -0.16,
                    0.022 + 0.035 * (t * 2.9).cos() - 0.104 * gust,
                );
                cord(m, ear, knot, 0.006 * size, GOLD);
                cap(m, knot, vec3(0.018, 0.033, 0.018), SEA);
            } else {
                head.ornament(m, sign, style, t, gust);
            }
            // Keep the bangs off the cheek and the face out of the hat.
            m.tri(
                q(sign * 0.025, 0.161, 0.141),
                q(sign * 0.161, 0.126, 0.081),
                q(sign * 0.133, 0.033, 0.102),
                hair,
                0.18,
            );
        }
        if elder {
            cord(
                m,
                q(-0.019, 0.014, 0.159),
                q(0.019, 0.014, 0.159),
                0.008 * size,
                GOLD,
            );
            cap(m, q(0., 0.224, -0.085), vec3(0.123, 0.111, 0.141), hair);
            for i in 0..2 {
                let tip = q(-0.265, 0.279 + i as f32 * 0.065, -0.064);
                cord(m, q(0.235, 0.174, -0.12), tip, 0.011 * size, GOLD);
                cap(m, tip, Vec3::splat(0.031), if i == 0 { SEA } else { LEMON });
            }
        }
    }

    fn ornament(self, m: &mut Mesh, side: f32, style: Hair, t: f32, gust: f32) {
        let q = |x, y, z| self.at(vec3(x * side, y, z));
        let wave = (t * 5.4 + side * 0.72).sin();
        let base = q(0.126, 0.186, 0.084);
        let (knot, color) = match style {
            Hair::Pins => return,
            Hair::Knots => {
                self.cut.oval(
                    m,
                    q(0.137, 0.173, -0.03),
                    Vec3::splat(0.099 * self.scale),
                    7,
                    4,
                    HAIR,
                    0.2,
                );
                m.tri(
                    base,
                    q(0.267, 0.277 + 0.023 * wave, 0.109),
                    q(0.228, 0.13, 0.093),
                    POPPY,
                    0.98,
                );
                m.tri(
                    base,
                    q(0.047, 0.29, 0.084),
                    q(0.074, 0.15, 0.114),
                    GINGER,
                    0.67,
                );
                let tail = q(
                    0.219,
                    -0.052 + 0.093 * gust,
                    -0.039 - 0.28 * gust + wave * 0.063,
                );
                m.tri(base, q(0.186, 0.145, 0.055), tail, POPPY, 0.49);
                (base, LEMON)
            }
            Hair::Plumes => {
                // Two paper feathers folded back over the ears like the Saint's mantle.
                for i in 0..2 {
                    let h = i as f32;
                    let tip = q(
                        0.261 - h * 0.073,
                        0.23 + 0.155 * h + 0.032 * wave - 0.061 * gust,
                        -0.203 - 0.156 * gust,
                    );
                    let ridge = base.lerp(tip, 0.48) + Vec3::Y * 0.042;
                    m.tri(base, ridge, tip, PAPER, 0.61);
                    m.tri(base, tip, ridge - Vec3::Y * 0.103, SEA, 0.61);
                    cord(m, base, tip, 0.009, GOLD);
                }
                (base, POPPY)
            }
            Hair::Horns => {
                let mid = q(0.241, 0.222, 0.051);
                self.cut.tube(
                    m,
                    base,
                    mid,
                    0.056 * self.scale,
                    0.041 * self.scale,
                    5,
                    GOLD,
                    0.47,
                );
                self.cut.tube(
                    m,
                    mid,
                    q(0.288, 0.353, -0.034),
                    0.042 * self.scale,
                    0.004 * self.scale,
                    5,
                    PAPER,
                    0.58,
                );
                self.stitch(
                    m,
                    vec3(0., 0.141, 0.158),
                    vec3(0.136 * side, 0.182, 0.091),
                    0.019,
                    CLAY,
                );
                (base, LEMON)
            }
            Hair::Braids => {
                let end = q(
                    0.209 + 0.054 * wave,
                    -0.261 + gust * 0.123,
                    -0.135 - gust * 0.291,
                );
                let braid = q(0.149, 0.039, -0.074);
                for i in 0..4 {
                    let p = braid.lerp(end, i as f32 * 0.25);
                    self.cut
                        .oval(m, p, Vec3::splat(0.064 * self.scale), 5, 3, HAIR, 0.18);
                }
                m.tri(
                    end,
                    end + Vec3::X * 0.042,
                    end - Vec3::Y * 0.08,
                    POPPY,
                    0.62,
                );
                (end, SEA)
            }
        };
        let r = self.scale * 0.052;
        bead(m, knot, Vec3::X * r, Vec3::Y * r, Vec3::Z * r, color);
    }
}

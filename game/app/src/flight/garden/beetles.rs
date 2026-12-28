//! Ivory elytra turn out from the shoulder joints to expose a luminous
//! blue abdomen. The flock uses the same silhouette at one third scale.
use super::*;

struct Beetle {
    p: Vec3,
    right: Vec3,
    up: Vec3,
    front: Vec3,
    length: f32,
}

impl Beetle {
    fn new(p: Vec3, heading: Vec3, length: f32) -> Self {
        let z = heading.normalize_or(Vec3::NEG_Z);
        let x = z.cross(Vec3::Y).normalize_or(Vec3::X);
        Self {
            p,
            right: x * length,
            up: x.cross(z) * length,
            front: z * length,
            length,
        }
    }

    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p + self.right * x + self.up * y + self.front * z
    }

    fn draw(&self, m: &mut Mesh, open: f32, t: f32, detailed: bool) {
        m.material = Material::Porcelain;
        let front = self.at(0., 0., 0.48);
        let collar = self.at(0., 0.165, 0.255);
        let base = self.at(0., -0.136, 0.16);
        let end = self.at(0., -0.052, -0.5);
        let spark = 0.24 + 1.19 * open;
        for side in [-1., 1.] {
            let ledge = self.at(0.21 * side, 0., 0.25);
            let cheek = self.at(0.152 * side, 0.005, 0.394);
            let rump = self.at(0.246 * side, -0.058, -0.15);
            m.tri(collar, ledge, cheek, CELADON, 0.42);
            m.tri(collar, cheek, front, BLUE, 0.24);
            m.tri(front, cheek, base, INK, 0.09);
            m.tri(base, cheek, ledge, BLUE, 0.18);
            m.tri(ledge, base, rump, INK, 0.22);
            m.tri(base, rump, end, BLUE, 0.36);
            m.tri(collar, ledge, rump, JADE, 0.45);
            m.tri(collar, rump, end, 0x49eedd, spark);
            let eye = self.at(side * 0.126, 0.067, 0.389);
            let eye_y = self.up * 0.029 + self.front * (-0.016);
            let eye_x = (self.right * 0.035 - self.front * 0.028) * side;
            m.quad(
                eye + eye_y,
                eye + eye_x,
                eye - eye_y,
                eye - eye_x,
                GLOW,
                spark + 0.7,
            );

            self.case(m, open, side, detailed);
            self.wing(m, open, side, t, detailed);
            self.legs(m, open, side, t, detailed);
        }
    }

    // Both plates are lofted along the body with the trailing edges
    // opening furthest. The narrow seam and spots follow the shell.
    fn case(&self, m: &mut Mesh, open: f32, side: f32, detailed: bool) {
        let plate = |z: f32, width: f32, high: f32| {
            let swing = (0.25 - z).max(0.) * open;
            let f = |x: f32, y: f32| {
                self.at(
                    side * (x + 0.405 * swing),
                    y + 0.23 * swing,
                    z + 0.095 * swing,
                )
            };
            [
                f(0.004, high * 0.90),
                f(0.029, high * 0.98),
                f(width * 0.61, high * 0.83),
                f(width, -0.008),
                f(0.025, -0.042),
            ]
        };
        let mut prev = plate(0.245, 0.20, 0.168);
        if detailed {
            Self::cap(m, prev);
        }
        for (z, width, high) in [
            (0.092, 0.293, 0.241),
            (-0.17, 0.28, 0.208),
            (-0.487, 0.049, 0.038),
        ] {
            let next = plate(z, width, high);
            for (k, (ink, glow)) in [
                (GOLD, 0.95),
                (PORCELAIN, 0.43),
                (0x96e3e8, 0.29),
                (BLUE, 0.21),
            ]
            .into_iter()
            .enumerate()
            {
                m.quad(prev[k], prev[k + 1], next[k + 1], next[k], ink, glow);
            }
            m.quad(prev[4], prev[0], next[0], next[4], JADE, 0.24);
            if detailed {
                // Hairline gold on the lower rim turns with the shell.
                let a = prev[3] + self.right * (side * 0.004);
                let b = next[3] + self.right * (side * 0.004);
                m.quad(a, b, b + self.up * 0.009, a + self.up * 0.009, GOLD, 0.64);
            }
            if z < 0.0 {
                let center = prev[2].lerp(next[2], 0.35);
                let long = (next[2] - prev[2]) * 0.28;
                let ext = self.up * 0.008 + self.right * (side * 0.009);
                if detailed {
                    let p = center + ext * 1.5;
                    let short = self.up * 0.022 - self.right * (side * 0.017);
                    m.quad(
                        p + long * 0.65,
                        p + short,
                        p - long * 0.65,
                        p - short,
                        GOLD,
                        0.63,
                    );
                }
                m.quad(
                    center + long + ext,
                    center.lerp(prev[1], 0.28) + ext,
                    center - long + ext,
                    center.lerp(prev[3], 0.3) + ext,
                    BLUE,
                    0.27,
                );
            }
            prev = next;
        }
        if detailed {
            Self::cap(m, prev);
        }
    }

    fn wing(&self, m: &mut Mesh, open: f32, side: f32, t: f32, detailed: bool) {
        // Veined wings beat almost edge-on. Fold them under the cases
        // when the creature withdraws.
        if open > 0.01 {
            let root = self.at(side * 0.106, 0., 0.153);
            let beat = (t * 41.).sin() * 0.37;
            let tip = self.at(side * (0.21 + 0.43 * open), beat * open, -0.20 * open);
            let elbow = self.at(side * (0.24 + 0.18 * open), beat * 0.66 * open, 0.175);
            let tail = self.at(side * (0.19 + 0.23 * open), beat * 0.77 * open, -0.292);
            m.quad(root, elbow, tip, tail, 0x5bcee5, 0.6);
            if detailed {
                let lift = self.up * 0.006;
                for edge in [elbow, tip, tail] {
                    m.tube(
                        root + lift,
                        edge + lift,
                        0.007 * self.length,
                        0.003 * self.length,
                        3,
                        0xffe9aa,
                        0.56,
                    );
                }
            } else {
                m.tri(
                    root,
                    elbow,
                    tip.lerp(elbow, 0.63) + self.up * 0.005,
                    PORCELAIN,
                    0.76,
                );
            }
        }
    }

    fn legs(&self, m: &mut Mesh, open: f32, side: f32, t: f32, detailed: bool) {
        for leg in [-1., 0., 1.] {
            let origin = self.at(side * 0.119, -0.04, leg * 0.17);
            let lift = 0.024 * (t * 17. + side * leg).sin();
            let knee = self.at(side * (0.21 + open * 0.106), -0.038, leg * 0.215);
            let toe = self.at(
                side * (0.20 + open * 0.177),
                -0.128 + lift,
                leg * 0.253 - 0.045,
            );
            if detailed {
                let r = self.length;
                m.tube(origin, knee, 0.024 * r, 0.018 * r, 5, JADE, 0.14);
                m.tube(knee, toe, 0.019 * r, 0.011 * r, 5, GOLD, 0.4);
            } else {
                let breadth = self.front * 0.021;
                m.tri(origin, knee + breadth, knee - breadth, GOLD, 0.4);
                m.tri(knee + breadth, knee - breadth, toe, INK, 0.1);
            }
        }
    }

    fn cap(m: &mut Mesh, [a, b, c, d, e]: [Vec3; 5]) {
        m.tri(a, b, e, GOLD, 0.47);
        m.tri(b, c, e, CELADON, 0.32);
        m.tri(c, d, e, JADE, 0.28);
    }
}

pub(super) fn flock(m: &mut Mesh, center: Vec3, forward: Vec3, scale: f32, t: f32) {
    let insect = Beetle::new(center, forward, 0.4 * scale);
    insect.draw(m, 0.65 + 0.12 * (t * 8.).cos(), t, false);
}

pub(super) fn guide(m: &mut Mesh, t: f32, guide: Vec3, closed: f32, trusted: bool, reply: f32) {
    // On a missed bend the shell closes against the light. Reopen
    // gradually without reversing the direction of the next approach.
    let closed = closed.clamp(0., 1.);
    let ease = closed * closed * (3. - 2. * closed);
    let open = (1. - ease) * if trusted { 0.52 + 0.48 * reply } else { 1. };
    let angle = guide.x.atan2(guide.z) + 0.12 * (t * 2.1).sin() * open;
    let bearing = vec3(angle.cos(), (t * 2.65).sin() * 0.14 * open, -angle.sin());
    let length = if trusted { 0.55 } else { 1.15 };
    let insect = Beetle::new(guide, bearing, length);
    insect.draw(m, open, t, true);
    let signal = if trusted { 0xff7644 } else { 0xffca47 };
    for side in [-1., 1.] {
        let elbow = insect.at(side * 0.172, 0.125, 0.47);
        let tip = insect.at(
            side * (0.16 + 0.16 * open),
            0.19 + 0.054 * (t * 5. + side).sin(),
            0.42 + 0.23 * open,
        );
        let root = insect.at(side * 0.094, 0.081, 0.36);
        m.tube(root, elbow, 0.016 * length, 0.012 * length, 5, BLUE, 0.1);
        m.tube(elbow, tip, 0.012 * length, 0.008 * length, 5, GOLD, 0.5);
        m.oval(
            tip,
            Vec3::splat(0.036 * length),
            5,
            3,
            signal,
            0.43 + open * 1.45,
        );
    }

    let jewel = insect.at(0., 0.193, 0.231);
    m.tube(
        jewel - insect.up * 0.048,
        jewel - insect.up * 0.004,
        0.079 * length,
        0.062 * length,
        8,
        GOLD,
        0.39,
    );
    m.oval(
        jewel,
        Vec3::splat(0.045 * length),
        7,
        5,
        signal,
        0.43 + 1.48 * open,
    );
    if trusted {
        return;
    }
    // A small reflected pool of light pins the hovering beetle to the
    // path. Its pointed wake follows the outward direction of travel.
    let ground = guide.with_y(0.044);
    let radius = 0.39 + 0.27 * open + 0.024 * (t * 5.).sin();
    m.material = Material::Bronze;
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let at = |theta: f32, r: f32| ground + vec3(theta.sin(), 0., theta.cos()) * r;
        let tint = if i % 3 == 0 { signal } else { CELADON };
        m.tri(
            at(a, radius),
            at(a + 0.10, radius + 0.072),
            at(a + 0.19, radius),
            tint,
            0.65 + open * 0.82,
        );
    }
    let center = guide.with_y(0.);
    let tangent = vec3(center.z, 0., -center.x).normalize_or(Vec3::X);
    for i in 0..10 {
        let age = (t * 0.9 + i as f32 * 0.1).fract();
        let q = guide - tangent * age * 1.85 + Vec3::Y * (0.05 + 0.21 * (i as f32 + t * 3.).sin());
        let x = (0.035 * (1. - age) + 0.008) * insect.right;
        let y = (0.061 * (1. - age) + 0.009) * Vec3::Y;
        m.quad(q + x, q - y, q - x, q + y, GLOW, 0.65 + open * 1.24);
    }
}

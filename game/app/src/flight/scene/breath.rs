//! Small folded strokes follow the shoulder and wrist. The three shapes
//! distinguish collecting air, throwing it down and riding it home. Use
//! the accepted impulse, so a buffered press can't paint a false launch.
use super::{Material, Mesh};
use cf_gameplay::flight::{Impulse, Pose};
use glam::Vec3;
use std::f32::consts::PI;

const LINING: u32 = 0xffbf69;
const PAPER: u32 = 0xffebbd;
const BLUE: u32 = 0x68dce2;

struct Stroke {
    at: Vec3,
    back: Vec3,
    side: Vec3,
    up: Vec3,
}

impl Stroke {
    fn new(p: Pose, sign: f32) -> Self {
        let axes = glam::Quat::from_rotation_y(p.yaw)
            * glam::Quat::from_rotation_x(p.pitch * 0.66)
            * glam::Quat::from_rotation_z(-p.bank * 0.44);
        Self {
            at: p.center(),
            back: axes * Vec3::Z,
            side: axes * Vec3::X * sign,
            up: axes * Vec3::Y,
        }
    }

    fn point(&self, reach: f32, rise: f32, trail: f32) -> Vec3 {
        let p = self.at + self.side * reach + self.up * rise + self.back * trail;
        p.with_y(p.y.max(0.05))
    }

    // Split each quill on the spine, with a shorter dark underside.
    fn quill(&self, m: &mut Mesh, center: Vec3, half: Vec3, width: Vec3, ink: u32) {
        let clearance = half.y.abs().max(width.y.abs()) + 0.018;
        let center = center.with_y(center.y.max(clearance));
        let tip = center + half;
        let base = center - half;
        m.tri(base, center + width, tip, ink, 1.18);
        m.tri(
            base.lerp(tip, 0.2),
            tip,
            center - width * 0.62,
            0x4d94ad,
            0.68,
        );
    }

    fn gather(&self, m: &mut Mesh, pull: f32) {
        // Three small vanes converge on each side of the folded mantle.
        // Their position also reads in the stationary, untimed wind-up.
        for i in 0..3 {
            let f = i as f32;
            let a = (pull * 1.5 - 0.25 * f).clamp(0., 1.);
            let at = self.point(
                1.05 + 0.18 * f - 0.33 * pull,
                -0.81 + 0.86 * pull - 0.13 * f,
                0.04 + 0.17 * f,
            );
            let along = self.up - self.side * (0.33 + 0.16 * f);
            self.quill(m, at, along * 0.105 * a, self.side * 0.041 * a, LINING);
        }
    }

    fn arc(&self, m: &mut Mesh, impulse: Impulse, time: f32) {
        let t = impulse.progress(time);
        let w = (t * PI).sin().max(0.).sqrt();
        if w < 0.025 {
            return;
        }
        let curve = |u: f32| {
            let turn = (u * PI).sin();
            match impulse {
                Impulse::Carry => self.point(
                    0.58 + 0.26 * turn + 0.59 * u,
                    -0.13 + 0.12 * turn - 0.21 * u,
                    0.35 + (0.4 + 1.46 * w) * u + 0.56 * t,
                ),
                Impulse::Launch(charge) => self.point(
                    0.4 + (0.54 + 0.63 * charge) * (u + 0.38 * t),
                    0.19 - u * 0.94 + turn * 0.28,
                    0.24 + 0.81 * u + t * (0.65 + 1.3 * charge),
                ),
                Impulse::Beat => self.point(
                    0.75 + 0.79 * u + turn * 0.27 + 0.45 * t,
                    0.68 - 0.93 * t - 0.58 * u + 0.1 * turn,
                    0.04 + 1.3 * t + 0.24 * u,
                ),
                Impulse::None => self.at,
            }
        };
        let (ink, width) = match impulse {
            Impulse::Carry => (LINING, 0.019),
            Impulse::Beat => (BLUE, 0.037),
            _ => (PAPER, 0.026),
        };
        let nib = (self.up * 0.87 + self.side * 0.4) * width * w;
        let mut from = curve(0.);
        let mut base = from;
        for i in 1..=12 {
            let u = i as f32 / 12.;
            let tip = curve(u);
            let edge = tip + nib * (u * PI).sin();
            m.quad(from, base, edge, tip, ink, 1.05);
            if matches!(i, 5 | 8 | 11) {
                self.quill(
                    m,
                    tip - self.up * (0.084 + 0.16 * t),
                    (tip - from).normalize_or_zero() * (0.105 * w),
                    nib * 0.78,
                    PAPER,
                );
            }
            from = tip;
            base = edge;
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: Pose, wind: f32, pulse: Option<(Impulse, f32)>) {
    if wind <= 0. && pulse.is_none() {
        return;
    }
    let old = m.material;
    m.material = Material::Feather;
    for sign in [-1., 1.] {
        let stroke = Stroke::new(p, sign);
        if wind > 0. {
            stroke.gather(m, wind);
        }
        if let Some((impulse, age)) = pulse {
            stroke.arc(m, impulse, age);
        }
    }
    m.material = old;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_gestures_leave_distinct_finite_marks_only_during_the_push() {
        fn trace(p: Pose, charge: f32, pulse: Option<(Impulse, f32)>) -> Vec<[f32; 3]> {
            let mut m = Mesh::default();
            draw(&mut m, p, charge, pulse);
            assert!(m.material == Material::Timber);
            assert!(m.vertices.len() < 250);
            m.vertices
                .into_iter()
                .map(|v| {
                    let pt = Vec3::from_array(v.position);
                    assert!(pt.is_finite() && pt.distance(p.center()) < 4. && pt.y >= 0.);
                    v.position
                })
                .collect()
        }
        for pitch in [-1., 0., 0.9] {
            let p = Pose {
                bank: 0.62,
                pitch,
                ..Pose::default()
            };
            assert!(trace(p, 0., None).is_empty());
            assert!(!trace(p, 1., None).is_empty());
            let arcs = [Impulse::Carry, Impulse::Launch(0.82), Impulse::Beat].map(|i| {
                assert!(trace(p, 0., Some((i, 0.))).is_empty());
                assert!(trace(p, 0., Some((i, 0.6))).is_empty());
                let a = trace(p, 0., Some((i, 0.09)));
                assert!(!a.is_empty());
                assert_eq!(a, trace(p, 0., Some((i, 0.09))));
                a
            });
            assert!(arcs[0] != arcs[1] && arcs[1] != arcs[2] && arcs[0] != arcs[2]);
        }
    }
}

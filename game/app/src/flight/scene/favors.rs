//! The swallow is tethered to the thread spool. The lotus answers from
//! either side of the bridge. Elapsed time drives release, district time
//! keeps the cloth and lights moving on later visits.
mod fleet;
pub(super) mod salute;
use crate::flight::{ink::Material, mesh::Mesh};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: u32 = 0x131731;
const TEAL: u32 = 0x008680;
const JADE: u32 = 0x76fede;
const IVORY: u32 = 0xffefca;
const LACQUER: u32 = 0x911334;
const RED: u32 = 0xff3928;
const GOLD: u32 = 0xffbc45;

fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn lotus(m: &mut Mesh, at: Vec3, time: f32, released: Option<f32>, quiet: bool) {
    let material = m.material;
    m.guardian(|m| fleet::draw(m, at, time, released.unwrap_or(0.), quiet));
    m.material = material;
}

pub(super) fn kite(m: &mut Mesh, at: Vec3, time: f32, released: Option<f32>, quiet: bool) {
    let material = m.material;
    let age = released.unwrap_or(0.);
    let bird = Swallow::pose(at, time, age);
    m.guardian(|m| {
        m.material = Material::Feather;
        bird.thread(m, time, age);
        for side in [-1., 1.] {
            bird.wing(m, side, time);
            bird.tail(m, side, time);
        }
        bird.body(m);
        if !quiet {
            bird.flutters(m, age);
        }
    });
    m.material = material;
}

struct Swallow {
    center: Vec3,
    rot: Quat,
    sailing: f32,
}

impl Swallow {
    fn pose(at: Vec3, t: f32, age: f32) -> Self {
        let sailing = ease((age - 0.02) / 1.65);
        // A slanted oval brings the swallow back above its old snag once
        // a circuit, then carries it over the western silk gallery.
        let phase = 0.52 * t;
        let air = vec3(
            -5.85 + 6.05 * phase.sin(),
            11.45 + 1.13 * (2. * phase).cos(),
            2.1 - 5. * phase.sin() + 6.6 * phase.cos(),
        );
        let caught = at
            + vec3(
                0.06 * (t * 1.7).sin(),
                0.081 * (t * 2.16).sin(),
                0.046 * (t * 1.3).cos(),
            );
        let surge = (PI * sailing).sin();
        // Rise clear of the crossbar before pulling across either gallery.
        let drift = ease((age - 0.62) / 3.28);
        // Run ahead of the chase lens before sailing back over the spool.
        let wind = (1. - (-3.4 * age).exp()) * (1. - drift);
        let center = caught
            .lerp(air, drift)
            .with_y(caught.y + (air.y - caught.y) * sailing + surge * 1.29)
            + vec3(-3.25, 0.86, -6.62) * wind;
        let roll = 0.078 * (t * 2.34).sin() - 0.28 * surge
            + sailing * (0.48 * phase.cos() + 0.17 * (t * 2.2).cos());
        let rot =
            Quat::from_rotation_y(-0.1 + 0.19 * (t * 1.5).sin() - 0.44 * sailing * phase.sin())
                * Quat::from_rotation_x(0.10 + 0.42 * sailing + 0.08 * (t * 1.8).cos())
                * Quat::from_rotation_z(roll);
        Self {
            center,
            rot,
            sailing,
        }
    }

    fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.center + self.rot * vec3(x, y, z)
    }

    fn thread(&self, m: &mut Mesh, time: f32, age: f32) {
        let pin = vec3(-4.2, 4.27, -2.);
        let pull = ease(age / 0.58);
        if pull >= 1. {
            return;
        }
        let strand = |u: f32| {
            pin.lerp(self.point(0., 0., 0.18), u * (1. - pull))
                + vec3(
                    0.13 * (time * 2.5 - 2. * u).sin() + pull * 0.48,
                    -0.41 - pull,
                    0.,
                ) * (PI * u).sin()
                    * (1. - pull)
        };
        for j in 0..12 {
            let a = strand(j as f32 / 12.);
            let b = strand((j + 1) as f32 / 12.);
            m.tube(
                a,
                b,
                0.013,
                0.013,
                3,
                if j % 2 == 0 { RED } else { GOLD },
                0.98,
            );
        }
    }

    // The scalloped lower hem and the long leading spar meet at each
    // pointed wingtip. The paper belly bows out between the ribs.
    fn wing(&self, m: &mut Mesh, side: f32, t: f32) {
        let ribs = [
            (0.07, 0.22, -0.43),
            (0.28, 0.38, -0.54),
            (0.49, 0.51, -0.24),
            (0.66, 0.62, -0.36),
            (0.86, 0.69, 0.02),
            (1.02, 0.75, -0.11),
            (1.25, 0.82, 0.39),
            (1.35, 0.85, 0.28),
            (1.61, 0.91, 0.91),
        ];
        let fold = |(x, lead, hem): (f32, f32, f32), y: f32| {
            let wave = (t * 3.8 - x * 1.42 + side * 0.34).sin();
            let arch = 0.13 * (PI * y).sin() * (lead - hem);
            let flex = x * x * (0.061 * wave - 0.07 - 0.045 * self.sailing);
            self.point(side * x, lead + y * (hem - lead), arch + flex)
        };
        for (i, w) in ribs.windows(2).enumerate() {
            let patch = |a, b| [fold(w[0], a), fold(w[1], a), fold(w[1], b), fold(w[0], b)];
            let accent = if i % 2 == 0 { RED } else { 0xf65221 };
            for (low, high, ink, lamp) in [
                (0., 0.045, INK, 0.19),
                (0.045, 0.105, GOLD, 1.24),
                (0.105, 0.244, TEAL, 0.67),
                (0.244, 0.29, IVORY, 1.04),
                (0.29, 0.55, accent, 0.83),
                (0.55, 0.64, LACQUER, 0.61),
                (0.64, 0.72, GOLD, 1.02),
                (0.72, 0.92, INK, 0.24),
                (0.92, 1., JADE, 0.83),
            ] {
                let [a, b, c, d] = patch(low, high);
                if low == 0.105 {
                    m.letter(
                        [a, b, c, d],
                        ink,
                        lamp,
                        if i % 2 == 0 { b'^' } else { b'v' },
                        [0, 255],
                    );
                } else {
                    m.quad(a, b, c, d, ink, lamp);
                }
            }
            let crest = fold(w[0], 0.29);
            let inset = self.rot * Vec3::Z * 0.009;
            m.tri(
                crest + inset,
                crest.lerp(fold(w[1], 0.29), 0.64) + inset,
                fold(w[0], 0.55).lerp(fold(w[1], 0.55), 0.78) + inset,
                IVORY,
                0.94,
            );
            let [a, b, c, d] = patch(0.73, 0.91);
            m.tri(a + inset, b + inset, c.lerp(d, 0.5) + inset, TEAL, 0.8);
        }
    }

    fn tail(&self, m: &mut Mesh, side: f32, t: f32) {
        // The paired paper forks trail the kite with a travelling twist.
        // Leave the tips unjoined so wind can open a narrow swallowtail.
        let strip = |j: u32, across: f32| {
            let v = j as f32 / 20.;
            let swish = 3.7 * t - 6.3 * v + 0.19 * side;
            let tide = 1.34 * t - 2.35 * v;
            let x = side * (0.076 + 0.71 * v) + v * (0.22 * swish.sin() + 0.32 * tide.cos());
            let y = -0.20 - 1.83 * v - 0.12 * v * swish.sin();
            let z = 0.09 + v * (0.31 * (swish - 0.67).cos() + 0.27 * self.sailing);
            let twist = side * (0.29 + 0.68 * swish.sin() + tide.sin() * 0.22);
            let width = (1. - v.powi(4)) * (0.136 + 0.033 * (v * 10.).sin());
            self.point(
                x + across * twist.cos() * width,
                y,
                z + width * (across * twist.sin() + 0.39 * (1. - across.abs())),
            )
        };
        m.material = Material::Silk;
        for i in 0..20 {
            let accent = if i % 5 == 4 { IVORY } else { RED };
            for (lo, hi, ink, glow) in [
                (-1., -0.81, GOLD, 1.3),
                (-0.81, 0., accent, 0.87),
                (0., 0.81, accent, 0.71),
                (0.81, 1., TEAL, 0.72),
            ] {
                let panel = [
                    strip(i, lo),
                    strip(i, hi),
                    strip(i + 1, hi),
                    strip(i + 1, lo),
                ];
                if i % 5 == 1 && (lo == 0. || hi == 0.) {
                    let span = if lo == 0. { [128, 255] } else { [0, 128] };
                    m.letter(panel, ink, glow, b'x', span);
                } else {
                    let [a, b, c, d] = panel;
                    m.quad(a, b, c, d, ink, glow);
                }
            }
        }
        m.material = Material::Feather;
    }

    fn body(&self, m: &mut Mesh) {
        let crown = self.point(0., 0.62, 0.12);
        let beak = self.point(0., 0.83, 0.045);
        let keel = self.point(0., -0.48, 0.17);
        let bib = self.point(0., 0.11, 0.29);
        let spine = self.point(0., 0.07, -0.17);
        for side in [-1., 1.] {
            let temple = self.point(side * 0.153, 0.435, 0.159);
            let cheek = self.point(side * 0.19, 0.31, 0.15);
            let edge = self.point(side * 0.21, -0.07, 0.107);
            let bill = self.point(side * 0.095, 0.545, 0.169);
            m.tri(crown, bill, beak, GOLD, 1.42);
            m.quad(crown, bill, temple, bib, INK, 0.3);
            m.tri(temple, cheek, bib, RED, 0.91);
            m.tri(cheek, edge, bib, TEAL, 0.82);
            let sash = edge.lerp(keel, 0.65);
            m.tri(edge, sash, bib, IVORY, 1.12);
            m.tri(bib, sash, keel, RED, 0.73);
            m.tri(spine, crown, cheek, TEAL, 0.82);
            m.quad(spine, cheek, edge, keel, INK, 0.39);
            m.tube(keel, edge, 0.012, 0.022, 4, GOLD, 1.16);
            m.tube(edge, cheek, 0.022, 0.017, 4, INK, 0.51);
            // Each eye is inked across the brow fold, under an ivory slash.
            let eye = self.point(side * 0.086, 0.432, 0.212);
            let h = self.rot * vec3(side * 0.062, 0.026, -0.026);
            let v = self.rot * Vec3::Y * 0.029;
            m.quad(eye - h, eye + v, eye + h, eye - v, IVORY, 1.23);
            m.oval(
                eye + self.rot * Vec3::Z * 0.006,
                Vec3::splat(0.021),
                6,
                4,
                INK,
                0.2,
            );
        }
        let front = bib + self.rot * Vec3::Z * 0.026;
        let h = self.rot * Vec3::Y * 0.18;
        let w = self.rot * Vec3::X * 0.087;
        m.quad(front + h, front + w, front - h, front - w, GOLD, 1.25);
    }

    fn flutters(&self, m: &mut Mesh, age: f32) {
        if !(0.02..1.12).contains(&age) {
            return;
        }
        let life = (age - 0.02) / 1.1;
        for i in 0..18 {
            let a = TAU * i as f32 / 18.;
            let across = vec3(a.cos(), 0., a.sin());
            let d = across * (0.7 + 0.26 * (5. * a).cos()) + Vec3::Y * (a * 3.).sin();
            let p = self.center + d * life * 2.2 - Vec3::Y * life * life * 1.9;
            let v = Vec3::Y * (PI * life).sin() * 0.094;
            let w = across.cross(Vec3::Y) * (PI * life).sin() * 0.037;
            m.quad(
                p - v,
                p + w,
                p + v,
                p - w,
                if i % 3 == 0 { JADE } else { GOLD },
                1.49,
            );
        }
    }
}

#[cfg(test)]
mod tests;

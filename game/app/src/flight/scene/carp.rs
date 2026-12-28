//! A living counterpart to the square's paper kites. All animation is sampled
//! from the fixed-step animal and the same interpolated clock as the Saint.
mod reed;
use super::{Material, Mesh, Pose, World};
use crate::flight::{guidance::Waymark, wake::Wake, wayfinding};
use cf_gameplay::flight::{
    Flight,
    journey::{CarpPhase, Journey, WindCarp},
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: u32 = 0x101636;
const DEEP: u32 = 0x083f64;
const FIN: u32 = 0x079595;
const JADE: u32 = 0x64ffde;
const SHELL: u32 = 0xfff0d8;
const GOLD: u32 = 0xffbb46;
const RED: u32 = 0xed382a;

/// What the carp's drawing reads from the scene besides the journey.
#[derive(Clone, Copy)]
pub(super) struct Look {
    /// How far the frame lies between the last two fixed steps.
    pub fraction: f32,
    pub steady: bool,
    pub particles: bool,
    pub mark: Waymark,
}

pub(super) fn draw(m: &mut Mesh, world: World<'_>, p: Pose) {
    let Some(night) = world.night else { return };
    let look = Look {
        fraction: world.fraction(p.time),
        steady: world.steady,
        particles: world.effects.particles,
        mark: world.waymark(p.time),
    };
    swim(m, night, world.game, p, world.wake, look);
}

/// The carp, its lamp gates and, once it trusts the player, the reed.
pub(super) fn swim(m: &mut Mesh, night: &Journey, game: &Flight, p: Pose, wake: &Wake, look: Look) {
    let carp = &night.carp;
    let old = m.material;
    let quiet = look.steady || !look.particles;
    let (at, forward, bank) = carp.sample(look.fraction);
    let right = Vec3::Y.cross(forward).normalize_or_zero();
    let (s, c) = bank.sin_cos();
    let side = right * c + forward.cross(right) * s;
    let rising = matches!(carp.phase(), CarpPhase::Follow | CarpPhase::Trusted);
    let flash = if rising {
        (1. - carp.phase_age() * 1.6).max(0.)
    } else {
        0.
    };
    let fish = Fish {
        at,
        forward,
        side,
        up: forward.cross(side),
        beat: p.time * 6.4,
        flare: if quiet { 0. } else { flash },
        light: match carp.phase() {
            CarpPhase::Circle => 0.15,
            CarpPhase::Dive => 0.65,
            CarpPhase::Follow => 0.46,
            CarpPhase::Trusted => 0.78,
        },
        gleam: if carp.phase() == CarpPhase::Trusted {
            GOLD
        } else {
            JADE
        },
    };
    m.guardian(|m| {
        fish.scales(m);
        fish.fins(m);
        for hand in [-1., 1.] {
            fish.cheek(m, hand);
        }
        if !quiet {
            fish.wake(m);
        }
    });
    let gates = carp.gates();
    let ahead = Vec3::Z * (gates[1].z - gates[0].z).signum();
    let t = if look.steady { 0. } else { p.time };
    let mark = look.mark;
    m.hoop(|m| {
        for (i, gate) in gates.into_iter().enumerate() {
            let active = carp.phase() == CarpPhase::Follow && carp.passed() == i;
            let passed = i < carp.passed();
            let pulse = if passed && i + 1 == carp.passed() {
                flash
            } else {
                0.
            };
            for hand in [-1., 1.] {
                let point = gate + Vec3::X * hand * (WindCarp::HALF_WIDTH + 0.44);
                let shove = if quiet { 0. } else { wake.pressure(point, 4.) };
                let wave = (t * 2.35 + point.x + point.z).sin();
                let lift = if look.steady { 0. } else { pulse };
                let center = point
                    + vec3(
                        hand * (0.14 * lift + 0.34 * shove),
                        0.09 * wave + 0.33 * lift,
                        0.,
                    );
                let gleam = if look.steady && pulse > 0. {
                    0.5
                } else {
                    pulse
                };
                lantern(m, center, hand, wave, active, passed, gleam);
            }
            // The frame picks out the live pair, like a lit opening. With
            // guidance off the lanterns and their passed state remain.
            if active {
                frame(m, gate, ahead, mark);
                if !carp.waiting_for_carp() && carp.retry_lamps().is_none() {
                    let from = if i == 0 {
                        gate.with_x(0.) - ahead * 5.6
                    } else {
                        gates[0]
                    };
                    wayfinding::trail(m, from, gate, ahead, mark);
                }
            }
            if pulse > 0. && !quiet {
                sparks(m, gate, 1. - pulse, JADE);
            }
        }
    });
    if !quiet && carp.inviting() && carp.phase() == CarpPhase::Dive {
        let time = (carp.phase_age() * 0.82).min(1.);
        ripple(m, carp.target().with_y(0.058), time);
    }
    if carp.phase() == CarpPhase::Trusted {
        m.scenery(|m| reed::draw(m, night, game, p, at, quiet, mark));
    }
    m.material = old;
}

/// The trusted carp swimming free of its lamps, without a wake of its own.
pub(in crate::flight) fn glide(m: &mut Mesh, at: Vec3, forward: Vec3, bank: f32, t: f32) {
    let old = m.material;
    let right = Vec3::Y.cross(forward).normalize_or(Vec3::X);
    let (s, c) = bank.sin_cos();
    let side = right * c + forward.cross(right) * s;
    let fish = Fish {
        at,
        forward,
        side,
        up: forward.cross(side),
        beat: t * 4.6,
        flare: 0.,
        light: 0.78,
        gleam: GOLD,
    };
    m.guardian(|m| {
        fish.scales(m);
        fish.fins(m);
        for hand in [-1., 1.] {
            fish.cheek(m, hand);
        }
    });
    m.material = old;
}

struct Fish {
    at: Vec3,
    forward: Vec3,
    side: Vec3,
    up: Vec3,
    beat: f32,
    flare: f32,
    light: f32,
    gleam: u32,
}

impl Fish {
    // Travel a muscular wave from the gills to the trailing tips. Every rib,
    // inlaid scale and fin root samples the same curve, keeping the seams closed.
    fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let u = (1.36 - z) * 0.27;
        let bend = (0.034 + 0.735 * u * u) * (self.beat - u * 5.9).sin();
        let heave = 0.091 * u * (self.beat * 0.68 - u * 3.5).cos();
        self.at + self.side * (x + bend) + self.up * (y + heave) + self.forward * z
    }

    fn scales(&self, m: &mut Mesh) {
        // Nose to peduncle. A broad forehead, high shoulder and tight tail
        // root keep the silhouette intact at the canal's normal chase distance.
        let sections = [
            (1.37, 0.145, 0.105),
            (1.25, 0.295, 0.27),
            (0.98, 0.456, 0.455),
            (0.66, 0.538, 0.555),
            (0.53, 0.55, 0.581),
            (0.22, 0.545, 0.61),
            (-0.13, 0.506, 0.568),
            (-0.46, 0.427, 0.48),
            (-0.74, 0.307, 0.346),
            (-1.04, 0.182, 0.235),
            (-1.32, 0.115, 0.152),
        ];
        let rib = |(z, w, h): (f32, f32, f32), i: usize| {
            let (s, c) = (TAU * (i % 12) as f32 / 12.).sin_cos();
            self.point(w * c, h * s, z)
        };
        m.material = Material::Feather;
        for (j, pair) in sections.windows(2).enumerate() {
            for i in 0..12 {
                let (color, glow) = match (j, i) {
                    (0, _) => (RED, 0.41),
                    (3, _) | (9, _) => (GOLD, 0.68),
                    (1..=2, 1..=4) | (6, 1..=3) => (RED, 0.37),
                    (1..=2, _) | (_, 7..=10) => (SHELL, 0.19),
                    (_, 2..=3) => (DEEP, 0.08),
                    (_, 6 | 11) => (self.gleam, self.light),
                    _ if (j + i) % 2 == 0 => (FIN, 0.35),
                    _ => (0x116482, 0.26),
                };
                let corners = [
                    rib(pair[0], i),
                    rib(pair[1], i),
                    rib(pair[1], i + 1),
                    rib(pair[0], i + 1),
                ];
                // The little crescents are on the fish itself, so the printed
                // grain travels with it even when the viewer orbits a pause.
                let glyph = if j == 3 || j == 9 {
                    b'|'
                } else if j < 3 {
                    b':'
                } else {
                    b')'
                };
                m.letter(corners, color, glow + 0.13 * self.flare, glyph, [0, 255]);
            }
        }
        for i in 0..12 {
            m.tri(
                self.point(0., 0., 1.34),
                rib(sections[0], i),
                rib(sections[0], i + 1),
                INK,
                0.05,
            );
            m.tri(
                self.point(0., 0., -1.36),
                rib(sections[10], i + 1),
                rib(sections[10], i),
                FIN,
                0.35,
            );
        }
    }

    fn cheek(&self, m: &mut Mesh, hand: f32) {
        let out = (self.side * hand * 0.94 + self.forward * 0.31 + self.up * 0.14).normalize();
        let along = out.cross(self.up).normalize() * hand;
        let eye = self.point(0.45 * hand, 0.112, 0.978);
        let blink = ((self.beat.rem_euclid(19.) - 5.).abs() * 2.75).clamp(0.1, 1.);
        m.material = Material::Bronze;
        for (j, (r, paint, glow)) in [
            (0.187, INK, 0.12),
            (0.154, GOLD, 0.94),
            (0.101, INK, 0.06),
            (0.04, SHELL, 1.22),
        ]
        .into_iter()
        .enumerate()
        {
            let center = eye
                + out * (0.018 * j as f32 + 0.037)
                + if j == 3 {
                    (self.up * blink + along) * 0.041
                } else {
                    Vec3::ZERO
                };
            let edge = |i: usize| {
                let (s, c) = (TAU * (i % 12) as f32 / 12.).sin_cos();
                center + (along * c + self.up * s * blink) * r
            };
            for i in 0..12 {
                m.tri(center + out * 0.008, edge(i), edge(i + 1), paint, glow);
            }
        }
        // Two tapered barbels stream outward and curl toward the shoulder.
        let curl = |u: f32| {
            self.point(
                hand * (0.135 + 0.8 * u + 0.115 * (PI * u).sin()),
                -0.046 - 0.27 * (PI * u).sin() + 0.115 * u * (self.beat - 3.4 * u).sin(),
                1.32 + 0.105 * (u * TAU).sin() - 0.86 * u * u,
            )
        };
        for i in 0..8 {
            let u = i as f32 / 8.;
            m.tube(
                curl(u),
                curl(u + 0.125),
                0.033 - 0.021 * u,
                0.03 - 0.021 * u,
                3,
                GOLD,
                0.86,
            );
        }
        m.tube(
            curl(1.),
            curl(1.) - self.up * 0.105,
            0.048,
            0.012,
            4,
            RED,
            0.52,
        );
    }

    // A pleated fin with a dark root, alternating shades, a bright silk seam
    // and a narrow ivory edge. Ribs have independent lengths and tip motion.
    fn web(&self, m: &mut Mesh, root: Vec3, ribs: &[Vec3]) {
        let at = |p: Vec3, u: f32| {
            let q = root.lerp(p, u);
            self.point(q.x, q.y, q.z)
        };
        for (j, r) in ribs.windows(2).enumerate() {
            let patch = |a, b| [at(r[0], a), at(r[1], a), at(r[1], b), at(r[0], b)];
            m.tri(at(root, 0.), at(r[0], 0.35), at(r[1], 0.35), DEEP, 0.29);
            let fill = if j % 2 == 0 { FIN } else { 0x39c7c5 };
            m.letter(patch(0.35, 0.78), fill, 0.37, b'/', [0, 255]);
            for (a, b, paint) in [
                (0.78, 0.86, INK),
                (0.86, 0.95, self.gleam),
                (0.95, 1., SHELL),
            ] {
                let [a, b, c, d] = patch(a, b);
                m.quad(a, b, c, d, paint, 0.4 + 0.48 * self.light);
            }
        }
    }

    fn fins(&self, m: &mut Mesh) {
        m.material = Material::Silk;
        for hand in [-1., 1.] {
            let wing = |x: f32, z: f32| {
                let lift = (self.beat - x * 1.88 + hand * 0.39).sin();
                vec3(
                    hand * x,
                    -0.12 + (x - 0.44) * (lift * 0.36 + 0.38 * self.flare),
                    z,
                )
            };
            self.web(
                m,
                vec3(hand * 0.40, -0.08, 0.43),
                &[
                    wing(0.56, 0.48),
                    wing(0.99, 0.14),
                    wing(1.47, -0.51),
                    wing(1.18, -0.48),
                    wing(1.23, -0.71),
                    wing(0.91, -0.55),
                    wing(0.84, -0.72),
                    wing(0.5, -0.38),
                ],
            );
            // A split caudal fin. The longer upper lobe lags the ventral fan.
            let tail = |y: f32, z| {
                let spread = if hand > 0. { 1. } else { 0.84 };
                vec3(
                    y * (self.beat - 5.9 + hand * 0.32).sin() * 0.19,
                    y * hand * spread,
                    z,
                )
            };
            self.web(
                m,
                vec3(0., 0., -1.17),
                &[
                    tail(0.19, -1.33),
                    tail(0.65, -1.76),
                    tail(0.89, -2.36),
                    tail(0.57, -2.14),
                    tail(0.49, -2.28),
                    tail(0.28, -1.97),
                    tail(0., -1.8),
                ],
            );
        }
        self.web(
            m,
            vec3(0., 0.29, 0.24),
            &[
                vec3(0., 0.59, 0.32),
                vec3(0., 0.94, -0.17),
                vec3(0., 0.85, -0.24),
                vec3(0., 0.89, -0.53),
                vec3(0., 0.69, -0.63),
                vec3(0., 0.61, -0.91),
                vec3(0., 0.26, -1.09),
            ],
        );
    }

    fn wake(&self, m: &mut Mesh) {
        m.material = Material::Chime;
        for i in 0..12 {
            let u = (self.beat * 0.18 + i as f32 * 0.37).fract();
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let at = self.point(
                sign * (0.71 + 0.5 * u),
                0.29 * (i as f32 * 4.).sin() + u * 0.45,
                -0.34 - u * 2.05,
            );
            let w = (0.026 + 0.06 * self.flare) * (1. - u);
            m.tri(
                at - self.up * w,
                at + self.up * w,
                at - self.forward * w * 5.,
                self.gleam,
                0.55 + self.light,
            );
        }
        if self.flare > 0. {
            sparks(m, self.at, 1. - self.flare, self.gleam);
        }
    }
}

fn lantern(
    m: &mut Mesh,
    center: Vec3,
    hand: f32,
    wave: f32,
    active: bool,
    passed: bool,
    pulse: f32,
) {
    let (paper, ink, light) = if active {
        (GOLD, RED, 1.46 + 0.15 * wave)
    } else if passed {
        (
            if pulse > 0. { JADE } else { DEEP },
            FIN,
            0.32 + 0.85 * pulse,
        )
    } else {
        (0xa12734, 0x43183a, 0.23)
    };
    let y = Vec3::Y;
    m.material = Material::Silk;
    for direction in [-1., 1.] {
        let a = center + y * direction * 0.34;
        let b = center + y * direction * 0.56;
        m.band(a, b, 0.32, 0.18, 8, ink, light * 0.62, b"VY");
        m.tube(b, b + y * direction * 0.081, 0.22, 0.2, 8, GOLD, 0.62);
    }
    m.band(
        center - y * 0.34,
        center + y * 0.34,
        0.322,
        0.322,
        8,
        paper,
        light,
        b"o|",
    );
    let drop = center - y * 0.63;
    let tip = drop + vec3(0.09 * wave, -0.58, 0.08 * hand);
    m.tube(drop, tip, 0.035, 0.1, 4, RED, 0.45);
    m.tube(tip, tip - y * 0.044, 0.1, 0.1, 4, GOLD, 0.66);
}

// Unlike the aerial hoops the fish scores a rectangle on a fixed Z plane.
// Stretch the gilt cords just outside its four edges. Leave the full width
// clear even as a lamp swings. The entry face reverses on the upstream visit.
fn frame(m: &mut Mesh, gate: Vec3, ahead: Vec3, mark: Waymark) {
    if !mark.shown() {
        return;
    }
    m.material = Material::Chime;
    let corners = |border: f32, depth: f32| {
        let x = Vec3::X * (WindCarp::HALF_WIDTH + border);
        let y = Vec3::Y * (1.55 + border);
        let p = gate + ahead * depth;
        [p - x - y, p + x - y, p + x + y, p - x + y]
    };
    let inner = corners(0., 0.);
    let gold = corners(0.096, -0.07);
    let outer = corners(0.17, -0.044);
    let back = corners(0.17, 0.054);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(inner[i], inner[j], gold[j], gold[i], GOLD, 1.62);
        m.quad(gold[i], gold[j], outer[j], outer[i], INK, 0.37);
        m.quad(outer[i], outer[j], back[j], back[i], DEEP, 0.3);
        m.quad(back[i], back[j], inner[j], inner[i], 0x703342, 0.42);
    }
}

fn sparks(m: &mut Mesh, center: Vec3, u: f32, color: u32) {
    m.material = Material::Chime;
    for i in 0..16 {
        let (s, c) = (i as f32 * TAU / 16. + u * 0.49).sin_cos();
        let out = vec3(c, 0., s);
        let p =
            center + out * (0.5 + 1.35 * u) + Vec3::Y * (u * (0.92 + 0.62 * s * s) - 0.52 * u * u);
        let a = Vec3::Y * (1. - u) * 0.122;
        let b = out.cross(Vec3::Y) * (1. - u) * 0.065;
        m.quad(p + a, p + b, p - a, p - b, color, 1.35);
    }
}

fn ripple(m: &mut Mesh, center: Vec3, age: f32) {
    if age >= 1. {
        return;
    }
    m.material = Material::Chime;
    let point = |index: usize, extra: f32| {
        let (s, c) = (TAU * index as f32 / 36. + age * 0.91).sin_cos();
        center + vec3(c, 0., s) * (1.98 - 1.43 * age + extra)
    };
    for i in 0..36 {
        if i % 6 < 4 {
            m.quad(
                point(i, 0.),
                point(i + 1, 0.),
                point(i + 1, 0.065),
                point(i, 0.065),
                JADE,
                0.75,
            );
        }
    }
}

#[test]
fn both_approaches_leave_the_full_rectangular_carp_lane_open() {
    for ahead in [Vec3::Z, Vec3::NEG_Z] {
        let mut m = Mesh::default();
        frame(&mut m, Vec3::ZERO, ahead, Waymark::default());
        assert!(!m.vertices.is_empty());
        for face in m.vertices.chunks_exact(3) {
            // Each triangle must be entirely beyond a single edge. Testing
            // isolated vertices would miss a cord strung across a corner.
            assert!([-1., 1.].into_iter().any(|s| {
                face.iter()
                    .all(|v| v.position[0] * s >= WindCarp::HALF_WIDTH)
                    || face.iter().all(|v| v.position[1] * s >= 1.55)
            }));
        }
    }
}

#[cfg(test)]
mod tests;

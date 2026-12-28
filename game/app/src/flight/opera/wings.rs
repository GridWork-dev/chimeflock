//! Two diversions in the side aisles. Only the live shoal pushes water.
//! The three wind vanes turn individually, in the scout's actual order.
use super::*;

const SILVER: u32 = 0xd6f4ff;
const SEA: u32 = 0x3bbbd3;
const GLASS: u32 = 0x397da7;
const PAPER: u32 = 0xffebbb;

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    // The prompter's glass is open at the front and both sides. Gilt
    // mullions carry narrow reflections of the silvered paper blades.
    m.material = Material::Bronze;
    // The posts stand on the rules' case posts, either side of the case.
    let posts = cf_gameplay::flight::layout::OPERA.case_posts;
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        for (k, z) in posts.z.into_iter().enumerate() {
            fit.part(m, piece::case_post(i, k), |m| {
                let post = vec3(posts.x[i], 0., z);
                for (h, wide, c, g) in [
                    (0.21, 0.29, BRASS, 0.43),
                    (4.22, 0.29, BRASS, 0.66),
                    (4.39, 0.32, SEA, 0.71),
                ] {
                    m.block(post + Vec3::Y * h, vec3(wide, 0.14, wide), c, g);
                }
                for end in [-1., 1.] {
                    let root = post + Vec3::Z * 0.103 * end;
                    m.tube(root, root + Vec3::Y * 4.48, 0.024, 0.024, 4, SILVER, 0.61);
                }
            });
        }
        // The glass hangs under the case lid.
        fit.part(m, piece::CASE_LID, |m| {
            let [lid_x, _, lid_z] = cf_gameplay::flight::layout::OPERA.solid.case_lid.center;
            for x in [8.2, 9.7, 11.2, 12.7, 14.2] {
                let p = vec3(x, 4.466, lid_z + s * 1.92);
                let a = p + Vec3::Z * (s * 1.87);
                let b = p - Vec3::Z * (s * 1.87);
                stripe(m, a, b, Vec3::X * 0.61, GLASS, 0.43);
                m.tube(a, b, 0.063, 0.063, 4, BRASS, 0.65);
            }
            let edge = vec3(lid_x + s * 3.31, 4.43, lid_z);
            m.block(edge, vec3(0.24, 0.151, 8.09), GLASS, 0.71);
            let arch = |u: f32| vec3(lid_x + 3.26 * s * u, 4.42 - 0.93 * u.powi(7), 13.24);
            for j in 0..16 {
                let a = arch(j as f32 / 16.);
                let b = arch((j + 1) as f32 / 16.);
                m.quad(a, b, b.with_y(4.51), a.with_y(4.51), 0x225071, 0.45);
                m.tube(a, b, 0.044, 0.044, 4, BRASS, 0.84);
            }
        });
    }
    fit.part(m, piece::CASE_LID, |m| {
        for j in 0..8 {
            let core = vec3(7.95 + j as f32 * 0.87, 4.57, 13.517);
            let w = Vec3::X * 0.34;
            let h = Vec3::Y * 0.164;
            m.quad(core - w, core + h, core + w, core - h, SEA, 0.67);
        }
    });
    // A music rest sits on the west box, just above the lower rail. It
    // stands at the music stand's place, not on a court solid.
    let shelf = Hall::STAND;
    m.material = Material::Timber;
    for j in 0..6 {
        m.block(
            shelf + vec3(-0.019, 0., j as f32 * 0.26 - 0.65),
            vec3(0.022, 1.07, 0.22),
            WOOD,
            0.39,
        );
    }

    for s in [-1., 1.] {
        m.block(
            shelf + Vec3::Y * (s * 0.54),
            vec3(0.21, 0.081, 1.7),
            BRASS,
            0.74,
        );
    }
}

fn fish(m: &mut Mesh, p: Vec3, dir: Vec3, scale: f32, phase: f32, echo: bool, flash: f32) {
    let forward = dir * scale;
    let across = dir.cross(Vec3::Y) * scale;
    let high = Vec3::Y * scale * if echo { 0.052 } else { 1. };
    let belly = if echo { 0x246682 } else { SILVER };
    let light = if echo { 0.68 } else { 1.14 + flash * 1.36 };
    let head = p + forward * 0.43;
    let tail = p - forward * 0.39 + across * (0.12 * phase.sin());
    let spine = p + high * 0.132;
    let eyes = p + forward * 0.191;
    m.material = Material::Porcelain;
    for side in [-1., 1.] {
        let flank = p + across * side * 0.095;
        m.tri(head, flank, spine, belly, light);
        m.tri(
            flank,
            spine,
            tail,
            if echo { GLASS } else { SEA },
            light * 0.83,
        );
        m.tri(
            tail - across * side * 0.025,
            tail + across * side * 0.025,
            tail - forward * 0.19 + across * side * 0.175 + high * 0.055,
            belly,
            light,
        );
        m.tri(
            flank,
            flank + forward * 0.088,
            flank - forward * 0.16 + across * side * 0.124,
            SEA,
            light * 0.84,
        );
        if !echo {
            let eye = eyes + across * side * 0.059 + high * 0.047;
            m.oval(eye, Vec3::splat(0.018 * scale), 4, 3, INK, 0.16);
            let wake = flank.with_y(WATER + 0.027);
            let crest = wake + across * side * 0.217 - forward * 0.47;
            m.tri(wake, crest, crest + forward * 0.13, SILVER, 1.12);
        }
    }
    m.tri(
        spine,
        tail,
        spine - forward * 0.19 + high * 0.123,
        belly,
        light,
    );
}

fn school(m: &mut Mesh, h: &Hall, t: f32) {
    for echo in [true, false] {
        let now = if echo { t - 0.63 } else { t };
        let spread = h.parting(now);
        let center = h.crescent(t, echo);
        let mut blink = 0.;
        if let Some(split) = h.split {
            blink = 1. - ease((now - split) / 0.67);
        }
        for i in 0..15 {
            let a = i as f32;
            let u = a / 14.;
            let phase = now * 7.47 + a * 4.13;
            let theta = now * 0.82 + (u - 0.5) * 4.1 - 0.43;
            let split = if i % 2 == 0 { 1. } else { -1. };
            let radial = vec3(theta.cos(), 0., theta.sin());
            let orbit = center + radial * (1.3 + 0.26 * (a * 2.79).cos());
            let separated = center
                + vec3(
                    (1.38 + 0.43 * (a * 3.27).sin()) * split,
                    0.,
                    (u - 0.5) * 2.94,
                );
            let point = orbit.lerp(separated, spread);
            let height = if echo {
                WATER + 0.044
            } else {
                0.108 + 0.049 * phase.cos()
            };
            let heading = radial
                .cross(Vec3::Y)
                .lerp(Vec3::NEG_Z, spread)
                .normalize_or(Vec3::NEG_Z);
            let outer = i == 0 || i == 14;
            let size = if outer {
                1.29
            } else {
                0.73 + 0.21 * (5.16 * a).sin()
            };
            fish(
                m,
                point.with_y(height),
                heading,
                size,
                phase,
                echo,
                if outer { blink } else { 0. },
            );
        }
        if !echo {
            for i in 0..3 {
                let age = (now * 0.63 + i as f32 / 3.).fract();
                ripple(m, center, 0.63 + 1.49 * age, 0.036 * (1. - age), SEA);
            }
            for side in [-1., 1.] {
                if spread > 0.07 {
                    let root = center + Vec3::X * side * 1.41 * spread;
                    ripple(m, root, 0.46 + spread * 0.73, 0.047 * spread, SILVER);
                }
            }
        }
    }
}

fn score(m: &mut Mesh, h: &Hall, t: f32, saved: bool) {
    let page = h.page(t, saved);
    let rise = ease((page.y - 0.19) / 2.47);
    let settle = h
        .recovered
        .map_or(f32::from(saved), |start| ease((t - start) / 1.08));
    let turn = Quat::from_rotation_y((PI * 0.5) * settle + 0.22 * (t * 2.3).sin() * (1. - settle))
        * Quat::from_rotation_x(-1.29 * (1. - rise));
    let x = turn * Vec3::X;
    let up = turn * Vec3::Y;
    let z = turn * Vec3::Z;
    let paper = |u: f32, v: f32| {
        let fold = 0.045 * (u.abs() - 0.7) + 0.035 * (t * 2.9 + u * 2.71).sin() * (1. - settle);
        page + x * (u * 0.767) + up * (v * 0.509) + z * fold
    };
    m.material = Material::Silk;
    for side in [-1., 1.] {
        m.quad(
            paper(0., 1.),
            paper(0., -1.),
            paper(side, -1.),
            paper(side, 1.),
            PAPER,
            1.11,
        );
        for i in -2..=2 {
            for stave in [-1., 1.] {
                let y = 0.47 * stave + i as f32 * 0.092;
                let pen = z * 0.031;
                stripe(
                    m,
                    paper(side * 0.086, y) + pen,
                    paper(side * 0.91, y) + pen,
                    up * 0.009,
                    WOOD,
                    0.22,
                );
                let p = paper(
                    side * (0.494 + 0.183 * i as f32),
                    y * (i as f32 * 1.73).sin() * 0.27 + 0.47 * stave,
                ) + pen;
                m.oval(p, Vec3::splat(0.028), 4, 3, INK, 0.27);
                stripe(m, p, p + up * 0.106, x * 0.009, INK, 0.21);
            }
        }
    }
    if !saved {
        let f = (t * 0.86).fract();
        ripple(m, page, 0.62 + 0.48 * f, 0.06 * (1. - f), HONEY);
    }
}

/// The prompter kept the same mask on the seating chart three times.
fn chart(m: &mut Mesh, open: f32) {
    let p = vec3(12.5, 1.79, 5.475);
    m.material = Material::Silk;
    if open > 0. {
        m.block(p, vec3(3.1, 2.18, 0.04), PAPER, 0.86);
        let heading = p + vec3(0., 0.78, 0.026);
        for i in 0..14 {
            let a = i as f32 * PI / 14.;
            let b = (i + 1) as f32 * PI / 14.;
            let arc = |a: f32| vec3(0.684 * a.cos(), 0.213 * a.sin(), 0.);
            m.tri(heading, heading + arc(a), heading + arc(b), MULBERRY, 0.41);
        }
        for row in 0..4 {
            for seat in -4..=4 {
                if seat == 0 {
                    continue;
                }
                let x = seat as f32 * 0.328;
                let y = 0.337 - 0.379 * row as f32 + 0.104 * x * x;
                let sign = p + vec3(x, y, 0.051);
                if matches!((row, seat), (0, 2) | (1, -4) | (3, -1)) {
                    m.oval(sign, vec3(0.132, 0.151, 0.031), 7, 5, INK, 0.24);
                    for s in [-1., 1.] {
                        let eye = sign + vec3(0.054 * s, 0.015, 0.03);
                        m.oval(eye, vec3(0.026, 0.053, 0.018), 5, 3, PAPER, 1.2);
                        m.tri(
                            sign,
                            sign + vec3(0.098 * s, 0.032, 0.),
                            sign + vec3(0.151 * s, 0.213, 0.),
                            INK,
                            0.2,
                        );
                    }
                } else {
                    let w = Vec3::X * 0.116;
                    let h = Vec3::Y * 0.067;
                    m.quad(
                        sign - w - h,
                        sign + w - h,
                        sign + w + h,
                        sign - w + h,
                        BRASS,
                        0.41,
                    );
                }
            }
        }
    }
    for side in [-1., 1.] {
        let edge = p + vec3(side * 1.58, 0., 0.12);
        m.block(edge, vec3(0.096, 2.49, 0.14), BRASS, 0.52);
        m.block(
            p + Vec3::Y * side * 1.14,
            vec3(3.45, 0.106, 0.21),
            BRASS,
            0.77,
        );
        for i in 0..10 {
            let w = 0.159 * (1. - 0.86 * open);
            let pos = edge - Vec3::X * side * w * (i as f32 + 0.5) + Vec3::Z * 0.101;
            m.block(
                pos,
                vec3(w, 2.2, 0.066),
                if i % 2 == 0 { 0x135471 } else { 0x144360 },
                0.54,
            );
            let cord = pos + Vec3::Z * 0.049;
            m.tube(
                cord - Vec3::Y * 1.1,
                cord + Vec3::Y * 1.1,
                0.013,
                0.013,
                4,
                BRASS,
                0.7,
            );
        }
    }
}

fn glass(m: &mut Mesh, n: &Journey, t: f32) {
    let h = &n.hall;
    let saved = n.progress.outing.secret;
    let glance = h.turns[2].map_or(f32::from(saved), |start| ease((t - start) / 1.32));
    chart(m, glance);
    m.material = Material::Silk;
    let lesson = n.progress.outing.curve;
    for (i, at) in Hall::VANES.into_iter().enumerate() {
        let complete = h.turned() > i || saved;
        let at = at.lerp(at.with_y(4.), glance);
        let age = h.turns[i].map_or(99., |stamp| (t - stamp).max(0.));
        let spin = t * 0.42 + i as f32 * 0.76 + TAU * 3. * (1. - (-3.7 * age).exp());
        let color = if complete {
            MINT
        } else if i < 2 || lesson {
            HONEY
        } else {
            SILVER
        };
        let power = if complete { 1.72 - glance * 0.89 } else { 0.81 };
        let top = at.with_y(4.51);
        m.tube(at, top, 0.026, 0.026, 4, BRASS, 0.71);
        m.tube(
            at - Vec3::Z * 0.079,
            at + Vec3::Z * 0.089,
            0.096,
            0.096,
            6,
            BRASS,
            0.79,
        );
        m.oval(at + Vec3::Z * 0.097, Vec3::splat(0.077), 7, 4, color, power);
        for j in 0..4 {
            let angle = spin + j as f32 * PI * 0.5;
            let radial = vec3(angle.sin(), angle.cos(), 0.);
            let side = radial.cross(Vec3::Z);
            let length = 0.74 * (1. - glance * 0.52);
            let tip = at + radial * length;
            let fold = tip - side * (0.31 - 0.18 * glance) + Vec3::Z * 0.068;
            let ridge = at + radial * 0.18 + side * 0.131 + Vec3::Z * 0.097;
            m.tri(at, fold, tip, color, power);
            m.tri(
                at,
                tip,
                ridge,
                if complete { GLASS } else { MULBERRY },
                0.64,
            );
            m.tri(ridge, tip, tip + side * 0.13 - Vec3::Z * 0.046, SEA, 0.87);
        }
    }
    // A straight send stirs two vanes and raises a dotted trail around
    // the missing corner. The case remains open and the scout can return.
    let clue = h.turns[1].is_some_and(|at| t - at < 4.);
    if !saved {
        for i in 0..24 {
            let u = i as f32 / 24.;
            let point =
                Hall::VANES[1].lerp(Hall::VANES[2], u * u) - Vec3::Z * (3.68 * u * (1. - u));
            let pulse = 0.5 + 0.5 * (t * 4.2 - u * 6.1).cos();
            let p = point.with_y(if clue { 0.16 + 1.53 * u } else { 0.085 });
            let w = Vec3::X * (0.048 + pulse * 0.036);
            let h = Vec3::Z * 0.142 + Vec3::Y * 0.084;
            m.quad(
                p - w,
                p + h,
                p + w,
                p - h,
                if lesson { HONEY } else { SILVER },
                0.61 + pulse * 1.21,
            );
        }
        let foot = Hall::WING.with_y(0.);
        // The scout flies in from the left. Point the mask straight down
        // the case, not directly at the first off-centre vane.
        for j in 0..3 {
            let tip = foot + vec3(0., 0.076, -0.33 - j as f32 * 0.28);
            for s in [-1., 1.] {
                let side = tip + vec3(0.26 * s, 0., 0.194);
                stripe(m, tip, side, Vec3::Z * 0.054, SILVER, 1.21);
            }
        }
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let d = vec3(a.cos(), 0., a.sin());
            let across = d.cross(Vec3::Y) * 0.096;
            let p = foot + d * 1.21 + Vec3::Y * 0.075;
            m.tri(p - across, p + across, p + d * 0.127, SEA, 1.19);
        }
    }
}

pub(super) fn draw(m: &mut Mesh, n: &Journey, t: f32) {
    let h = &n.hall;
    school(m, h, t);
    score(m, h, t, n.progress.outing.score);
    glass(m, n, t);
}

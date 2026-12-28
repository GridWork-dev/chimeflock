//! Stage machinery. Two real catches lower the same silk half-moon over
//! the mirror. Its straight edge meets the water on the second pull.
use super::*;

const DAWN: u32 = 0xffdda0;
const RADIUS: f32 = 8.45;
const FOLD: [u32; 6] = [0x481333, 0x771334, 0xae2542, 0x8c1936, 0x591638, 0x311631];

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    // The sky cloth hangs against the back wall.
    fit.part(m, piece::BACK_WALL, |m| {
        // Star pricks in the indigo sky cloth and three painted ridges.
        m.material = Material::Silk;
        for i in 0..98 {
            let j = i as f32;
            let p = vec3(
                18. * (j * 9.67).cos(),
                2. + (j * 1.76).rem_euclid(17.),
                -24.96,
            );
            let w = Vec3::X * if i % 7 == 0 { 0.07 } else { 0.029 };
            let h = Vec3::Y * w.x * 2.;
            m.quad(p - w, p + h, p + w, p - h, 0xffcf98, 0.86);
        }
        for layer in 0..3 {
            let l = layer as f32;
            let ridge = |i: i32| {
                let x = (i as f32 - 48.) * 0.427;
                vec3(
                    x,
                    1.04 + (0.22 + 0.57 * (l * 1.3 + 0.093 * x).cos().abs())
                        * x.abs()
                        * (0.57 - 0.115 * l)
                        + 0.61 * (x * 1.11 + l * 3.46).sin().abs()
                        + 0.13 * (x * 4.43).sin(),
                    -24.91 + l * 0.048,
                )
            };
            for i in 0..96 {
                let a = ridge(i);
                let b = ridge(i + 1);
                m.quad(
                    a,
                    b,
                    b.with_y(0.),
                    a.with_y(0.),
                    [0x52426e, 0x254463, 0x142b4b][layer],
                    0.48,
                );
                let lip = Vec3::Z * 0.014;
                m.quad(
                    a + lip,
                    b + lip,
                    b + lip - Vec3::Y * 0.08,
                    a + lip - Vec3::Y * 0.08,
                    [0xbc8566, 0x86abba, 0x3999ae][layer],
                    0.64,
                );
            }
        }
    });
    for s in [-1., 1.] {
        fit.part(m, piece::proscenium(s), |m| drape(m, s));
        // The fly rails run back to the back wall.
        fit.part(m, piece::BACK_WALL, |m| {
            for x in [9., 14.5] {
                let start = vec3(x * s, 19.8, -13.);
                let stop = vec3(x * s, 19.8, -24.96);
                m.block((start + stop) * 0.5, vec3(0.48, 0.51, 12.), WOOD, 0.21);
                for sign in [-1., 1.] {
                    let eye = start + Vec3::X * sign * 0.21;
                    m.tube(
                        eye,
                        stop + Vec3::X * sign * 0.21,
                        0.06,
                        0.055,
                        5,
                        BRASS,
                        0.69,
                    );
                }
            }
        });
        // The rod of lanterns stands just before the proscenium.
        fit.part(m, piece::proscenium(s), |m| {
            let rod = vec3(14.5 * s, 0., -16.04);
            for i in 0..14 {
                let p = rod + Vec3::Y * (1.22 * i as f32 + 0.86);
                let w = Vec3::X * 0.43;
                let h = Vec3::Y * 0.57;
                m.quad(p - w, p + h, p + w, p - h, BRASS, 0.65);
                let p = p + Vec3::Z * 0.02;
                m.quad(
                    p - w * 0.71,
                    p + h * 0.71,
                    p + w * 0.71,
                    p - h * 0.71,
                    MULBERRY,
                    0.41,
                );
            }
        });
        // The pendants hang from the flies.
        fit.part(m, piece::FLIES, |m| {
            for z in [-15.86, -18.11] {
                for i in 0..4 {
                    let x = s * (12.06 + i as f32 * 1.6);
                    let start = vec3(x, 17.96, z);
                    let p = vec3(x, 12.5 - 2.75 * (i as f32 * 2.39 + z).sin(), z);
                    m.tube(start, p, 0.036, 0.036, 4, BRASS, 0.66);
                    pendant(
                        m,
                        p,
                        if i % 2 == 0 { 0.69 } else { 0.52 },
                        if i % 2 == 0 { 0xe55b41 } else { HONEY },
                    );
                }
            }
        });
    }

    // Scalloped valance. Gold cords pick out the nested sags. It hangs
    // before the flies.
    fit.part(m, piece::FLIES, |m| {
        for j in 0..4 {
            let edge = |u: f32, v: f32| {
                let x = -17. + (j as f32 + u) * 8.5;
                let sag = (u * PI).sin().powf(0.69);
                vec3(
                    x,
                    20.2 - v * (2.52 + 2.37 * sag),
                    -15.61 + 0.45 * v + 0.21 * (u * TAU * 7. + v * 2.3).cos(),
                )
            };
            for i in 0..42 {
                let a = i as f32 / 42.;
                let b = (i + 1) as f32 / 42.;
                for (v, w, color, g) in [
                    (0., 0.69, FOLD[i % 6], 0.32),
                    (0.69, 0.713, BRASS, 0.97),
                    (0.713, 0.932, FOLD[(i + 2) % 6], 0.44),
                    (0.932, 0.958, BRASS, 0.72),
                    (0.958, 1., 0x6b1a3b, 0.31),
                ] {
                    m.quad(edge(a, v), edge(b, v), edge(b, w), edge(a, w), color, g);
                }
                let lo = edge((a + b) * 0.5, 1.);
                m.tri(
                    edge(a, 1.),
                    edge(b, 1.),
                    lo - Vec3::Y * if i % 7 == 0 { 0.58 } else { 0.18 },
                    BRASS,
                    0.93,
                );
            }
        }
    });
}

fn drape(m: &mut Mesh, side: f32) {
    let pleat = |u: f32, v: f32| {
        let tie = (v - 0.64).abs();
        let fall = tie.powf(1.72) * 2.16;
        let gather = (1. - tie * 2.6).clamp(0., 1.);
        let fold = (u * 8. * TAU).sin();
        let x = 14.78 + (u - 0.5) * (3.92 - 2.94 * gather) - fall * (8.28 - 6.1 * u);
        vec3(
            side * x,
            19.1 - 18.85 * v + 0.19 * fold * v,
            -16.11 + fall + 0.35 * fold * (1. - 0.76 * gather) + 0.82 * (v * PI).sin(),
        )
    };
    m.material = Material::Silk;
    for i in 0..48 {
        let u = i as f32 / 48.;
        let end = (i + 1) as f32 / 48.;
        for j in 0..12 {
            let a = j as f32 / 12.;
            let b = (j + 1) as f32 / 12.;
            let border = i == 0 || i == 3 || i == 46;
            m.quad(
                pleat(u, a),
                pleat(end, a),
                pleat(end, b),
                pleat(u, b),
                if border { BRASS } else { FOLD[i % 6] },
                if border { 0.78 } else { 0.39 },
            );
        }
        m.tri(
            pleat(u, 1.),
            pleat(end, 1.),
            pleat((u + end) * 0.5, 1.) - Vec3::Y * 0.19,
            BRASS,
            0.64,
        );
    }
    let p = vec3(side * 14.73, 7.026, -15.38);
    m.tube(
        p - Vec3::Y * 0.36,
        p + Vec3::Y * 0.36,
        0.78,
        0.99,
        12,
        BRASS,
        0.62,
    );
    m.tube(
        p - Vec3::Y * 0.21,
        p + Vec3::Y * 0.21,
        0.94,
        1.01,
        12,
        0x642033,
        0.37,
    );
    for sign in [-1., 1.] {
        let knot = p + vec3(sign * 0.37, -0.31, 0.83);
        m.tube(knot, knot - Vec3::Y * 0.88, 0.101, 0.063, 6, BRASS, 0.77);
        m.tube(
            knot - Vec3::Y * 0.88,
            knot - Vec3::Y * 2.16,
            0.16,
            0.24,
            8,
            0xcf722c,
            0.6,
        );
    }
}

/// The fan carries a single painted crane. Its reflection gives the singer
/// and the stagehand a pair when the lower edge touches the water.
fn moon(m: &mut Mesh, drop: f32) {
    let center = vec3(0., WATER + 5.16 * (1. - drop), -24.77);
    let point = |a: f32, r: f32| center + vec3(a.cos(), a.sin(), 0.) * r;
    m.material = Material::Silk;
    for i in 0..84 {
        let a = i as f32 * PI / 84.;
        let b = (i + 1) as f32 * PI / 84.;
        let crease = if i % 7 == 0 { 0.055 } else { 0. };
        m.tri(
            center,
            point(a, 4.85),
            point(b, 4.85),
            DAWN,
            1.28 + drop * 0.33 - crease,
        );
        let mid = (4.85 + 7.72) * 0.5;
        for (r, s, c, g) in [
            (4.85, mid, 0xffcf83, 1.16),
            (mid, 7.72, 0xffb76b, 1.09),
            (7.72, 7.82, 0xcb643f, 0.73),
            (7.82, 8.11, DAWN, 1.23),
            (8.11, 8.31, MULBERRY, 0.58),
            (8.31, RADIUS, HONEY, 1.81),
        ] {
            m.quad(
                point(a, r),
                point(b, r),
                point(b, s),
                point(a, s),
                c,
                g + drop * 0.16 - crease,
            );
        }
        if i % 2 == 0 {
            let p = (a + b) * 0.5;
            let lip = Vec3::Z * 0.013;
            m.tri(
                point(p, 8.129) + lip,
                point(a, 8.29) + lip,
                point(b, 8.29) + lip,
                HONEY,
                1.31,
            );
        }
        if i % 7 == 0 && i != 0 {
            let top = point(a, 8.53);
            m.tri(
                point(a - 0.012, 8.45),
                point(a + 0.012, 8.45),
                top + Vec3::Y * 0.63,
                BRASS,
                0.69,
            );
            m.tube(top, top.with_y(20.32), 0.034, 0.034, 4, BRASS, 0.42);
        }
    }
    for s in [-1., 1.] {
        let p = point(0., RADIUS * s);
        m.tube(p, p.with_y(20.07), 0.092, 0.092, 6, BRASS, 0.64);
        m.block(
            p + Vec3::Y * 0.013,
            vec3(0.49, 0.266, 0.154),
            MULBERRY,
            0.48,
        );
        // A row of fine cloud ribbons up to the edge of the frame.
        for i in 0..10 {
            let row = i as f32;
            let tip = |u: f32| {
                center
                    + vec3(
                        s * (1.16 + 3.63 * (row * 0.62).sin().abs() + u * 2.17),
                        0.53 + 0.498 * row + 0.11 * (u * PI).sin(),
                        0.014,
                    )
            };
            let p = tip(0.);
            let end = tip(1.);
            if end.distance(center) < 7.51 {
                let crest = tip(0.63);
                m.tri(p, crest, end, 0xe29e60, 1.02);
            }
        }
    }
    let crane = |x, y| center + vec3(x, y, 0.038);
    let plum = 0x501e38;
    // Swept quills, then a single fine neck in front of the far wing.
    for (root, tip, dy) in [
        (crane(-0.3, 3.07), crane(-3.53, 5.74), 1.03),
        (crane(0.27, 3.07), crane(1.91, 4.31), -0.57),
    ] {
        let joint = tip + vec3(0.98, dy, 0.);
        m.tri(root, joint, tip, plum, 0.45);
        for j in 0..9 {
            let v = j as f32 / 9.;
            let feather = |u: f32| tip.lerp(root, u) + Vec3::Y * (0.37 * (PI * u).sin());
            let point = feather(v) + vec3(-1.55 + 1.35 * v, 0.75 - 1.84 * v, 0.);
            m.tri(feather(v), feather(v + 0.145), point, plum, 0.41);
            m.tri(feather(v), feather(v + 0.145), joint, plum, 0.44);
        }
    }
    m.tri(
        crane(-2.74, 2.54),
        crane(0.28, 3.44),
        crane(1.06, 2.97),
        plum,
        0.36,
    );
    m.tri(
        crane(-1.26, 2.91),
        crane(-4.17, 2.41),
        crane(-1.28, 2.79),
        plum,
        0.51,
    );
    let neck = |u: f32| crane(0.74 + 2.35 * u, 2.97 + u * 0.95 - 0.23 * (u * TAU).sin());
    for i in 0..15 {
        stripe(
            m,
            neck(i as f32 / 15.),
            neck((i + 1) as f32 / 15.),
            Vec3::Y * 0.107,
            plum,
            0.36,
        );
    }
    let beak = neck(1.);
    m.tri(
        beak + Vec3::Y * 0.12,
        beak - Vec3::Y * 0.12,
        crane(4.64, 3.73),
        plum,
        0.36,
    );
    m.tri(
        crane(2.74, 3.93),
        crane(3.52, 4.01),
        crane(3.13, 4.17),
        0xbb352b,
        0.53,
    );
}

/// The clear aperture never changes width during a live pull. The cords
/// collapse only after the returning wing has already released the catch.
/// What the loop says about Recall. Decided here, from the mark; `silk`
/// only draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Recall {
    /// An aligned return: jade cord and fully spread tails.
    ready: bool,
    /// A setup in progress: half-spread tails that coach the alignment.
    setup: bool,
    /// The breathing glow of the active loop.
    breathe: f32,
}

// A loop is the course, so it stays lit at every level. Jade on an aligned
// return, the spread tails and the half-spread setup coaching time Recall,
// and the breathing glow calls for it, so they are guidance. Jade after a
// catch is state.
fn recall(hall: Option<&Hall>, mark: Waymark) -> Recall {
    let shown = mark.shown();
    Recall {
        ready: shown && hall.is_some_and(|h| h.aligned),
        setup: shown && hall.is_some_and(|h| h.setup.is_some()),
        breathe: if mark.still() {
            0.
        } else {
            (mark.clock() * 4.21).sin() * 0.14
        },
    }
}

#[test]
fn the_recall_cue_on_a_loop_obeys_the_level() {
    use crate::flight::guidance::Level;
    let mut hall = Hall::default();
    hall.aligned = true;
    hall.setup = Some(cf_gameplay::flight::journey::opera::Adjustment::Low);
    let at = |level, steady| recall(Some(&hall), Waymark::new(level, steady, 0.3));
    let light = at(Level::Light, false);
    assert!(light.ready && light.setup && light.breathe != 0.);
    assert_eq!(at(Level::Light, true).breathe, 0.);
    // Off keeps the loop but drops every Recall cue, including the
    // half-spread tails that coach a setup.
    let off = Recall {
        ready: false,
        setup: false,
        breathe: 0.,
    };
    assert_eq!(at(Level::Off, false), off);
}

// A loop of the course. It stays lit at every level; its Recall cue is
// guidance and comes from `recall`.
fn silk(m: &mut Mesh, at: Vec3, t: f32, hall: Option<&Hall>, age: f32, quiet: bool, mark: Waymark) {
    let Recall {
        ready,
        setup: setting_up,
        breathe,
    } = recall(hall, mark);
    let active = hall.is_some();
    let taut = ease(age / 0.26);
    let slack = ease((age - 0.32) / 0.55);
    let caught = age >= 0.;
    let glow = if active {
        if ready { 2.76 } else { 2.06 + breathe }
    } else if caught {
        0.52
    } else {
        0.64
    };
    let cord = if ready || caught {
        MINT
    } else if active {
        HONEY
    } else {
        0xb68a77
    };
    let rest = at + Vec3::Y * (-0.14 * taut + slack * 0.37);
    let neck = rest + Vec3::Y * (Hall::LIP + 0.17);
    let p = |theta: f32, r: f32, d: f32| {
        let x = theta.cos() * r * (1. - slack * 0.9);
        rest + vec3(x, theta.sin() * r, d)
    };
    m.material = Material::Chime;
    for i in 0..56 {
        let a = TAU * i as f32 / 56.;
        let b = TAU * (i + 1) as f32 / 56.;
        let r = Hall::LIP;
        for side in [-1., 1.] {
            let depth = side * 0.078;
            for (ra, rb, c, g) in [
                (r, r + 0.112, cord, glow),
                (
                    r + 0.112,
                    r + 0.219,
                    if i % 7 == 0 { HONEY } else { MULBERRY },
                    0.59,
                ),
                (r + 0.219, r + 0.28, cord, glow * 0.69),
            ] {
                m.quad(
                    p(a, ra, depth),
                    p(b, ra, depth),
                    p(b, rb, depth),
                    p(a, rb, depth),
                    c,
                    g,
                );
            }
            let x = if side > 0. { r } else { r + 0.28 };
            m.quad(
                p(a, x, -0.078),
                p(a, x, 0.078),
                p(b, x, 0.078),
                p(b, x, -0.078),
                cord,
                glow * 0.87,
            );
        }
        if caught && age < 0.71 && !quiet {
            let radius = r + age * 3.64;
            let a = vec3(a.cos(), a.sin(), 0.);
            let b = vec3(b.cos(), b.sin(), 0.);
            let w = (0.71 - age) * 0.16;
            m.quad(
                at + a * radius,
                at + b * radius,
                at + b * (radius + w),
                at + a * (radius + w),
                MINT,
                2.04,
            );
        }
    }
    for side in [-1., 1.] {
        let end = neck.with_y(19.74) + Vec3::X * side * 0.21;
        let knot = neck + Vec3::X * side * 0.17;
        m.tube(knot, end, 0.072, 0.049, 5, BRASS, 0.82);
        let top = neck + Vec3::Y * (0.35 + 0.21 * taut);
        m.tube(
            knot,
            top + Vec3::X * side * 0.53,
            0.144,
            0.188,
            7,
            MULBERRY,
            0.57,
        );
        // Spread both silk tails out of the opening on a viable return.
        // A half-open knot asks for a correction without giving the signal.
        let spread = if ready {
            1.
        } else if setting_up {
            0.43
        } else {
            0.
        };
        let loose = |u: f32| {
            let sway = if quiet {
                0.
            } else {
                0.074 * (t * 2.41 + u * 3.).sin()
            };
            neck + vec3(
                side * (0.12 + u * (0.42 + 1.09 * spread) + sway),
                -(1.47 - 1.19 * spread) * u,
                0.19 + (u * 2.44).sin() * 0.13,
            )
        };
        for j in 0..7 {
            let a = loose(j as f32 / 7.);
            let b = loose((j + 1) as f32 / 7.);
            stripe(
                m,
                a,
                b,
                Vec3::X * 0.093,
                if j == 5 { cord } else { 0xbc4142 },
                0.86,
            );
        }
    }
    m.oval(neck, vec3(0.31, 0.26, 0.25), 8, 5, cord, glow);
    if let Some(hall) = hall {
        // The lower fringe is shorter on the low rope, just above the
        // water. It reacts to the wing crossing, never to the preview.
        let age = hall.low_pass(at).map_or(1., |when| t - when);
        let wake = if (0. ..0.8).contains(&age) {
            if quiet {
                0.32
            } else {
                (age * 15.).sin() * (1. - ease(age / 0.8))
            }
        } else {
            0.
        };
        let root = at - Vec3::Y * (Hall::LIP + 0.22);
        let length = (root.y - WATER - 0.06).min(0.89);
        for side in [-1., 1.] {
            let point = |u: f32| {
                root + vec3(
                    u * length * (side * 0.18 + 0.58 * wake),
                    -u * length * (1. - wake.abs() * 0.35),
                    0.08 + u * u * 0.16,
                )
            };
            for j in 0..5 {
                let a = point(j as f32 / 5.);
                let b = point((j + 1) as f32 / 5.);
                stripe(
                    m,
                    a,
                    b,
                    Vec3::X * 0.068,
                    if j == 3 || wake != 0. {
                        HONEY
                    } else {
                        MULBERRY
                    },
                    1.23,
                );
            }
        }
    }
}

pub(super) fn perform(m: &mut Mesh, n: &Journey, t: f32, quiet: bool, mark: Waymark) {
    let chapter = n.progress.outing.chapter;
    let repeat = n.hall.reprise(chapter);
    let pull = |i: usize, condition: Chapter| {
        n.hall.pulls[i].map_or(
            if !repeat && chapter >= condition {
                99.
            } else {
                -1.
            },
            |start| (t - start).max(0.),
        )
    };
    let east = pull(0, Chapter::East);
    let west = pull(1, Chapter::Moon);
    let (first, last) = if repeat { (west, east) } else { (east, west) };
    let lift = if repeat {
        n.hall.invitation.map_or(1., |when| ease((t - when) / 1.25))
    } else {
        1.
    };
    let lowered =
        1. - lift + lift * (ease((first - 0.08) / 1.03) + ease((last - 0.08) / 1.03)) * 0.5;
    moon(m, lowered);
    if repeat && first >= 0. {
        let wing = ease(first / 0.68) * (1. - ease((last - 0.02) / 1.08));
        if wing > 0.002 {
            reprise::shadow(m, lowered, wing, if quiet { 0. } else { first });
        }
    }
    for (at, age) in [(Hall::EAST, east), (Hall::WEST, west)] {
        let active = n
            .hall
            .active_loop(chapter)
            .is_some_and(|(target, _)| target == at);
        let hall = active.then_some(&n.hall);
        silk(m, at, t, hall, age, quiet, mark);
    }
    if let Some((when, point)) = n.hall.miss {
        let age = t - when;
        if (0.0..1.22).contains(&age) {
            ripple(
                m,
                point,
                age * 1.9 + 0.26,
                0.088 * (1. - age * 0.81),
                0xf39a61,
            );
        }
    }
    if (0.84..2.8).contains(&last) {
        for i in 0..3 {
            let age = last - 0.84 - i as f32 * 0.39;
            if (0.0..1.4).contains(&age) {
                ripple(
                    m,
                    vec3(0., 0., -24.5),
                    3.6 + age * 3.52,
                    0.122 * (1. - age * 0.7),
                    HONEY,
                );
            }
        }
    }
}

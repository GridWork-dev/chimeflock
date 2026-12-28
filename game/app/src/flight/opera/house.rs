//! Looking north, the warm stage fills the opening between two cool,
//! receding rows of boxes. The only dry seats are the pair at the end
//! of a narrow gangway. All slab dimensions come from the flight court.
use super::*;
use cf_gameplay::flight::Kind;

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    m.material = Material::Timber;
    for (i, slab) in Place::Opera.court().solids.into_iter().enumerate() {
        fit.part(m, i, |m| self::slab(m, slab));
    }
    boards(m, fit);
    galleries(m, fit);
    fly_loft(m, fit);
    south_door(m, fit);
}

fn slab(m: &mut Mesh, slab: cf_gameplay::flight::Solid) {
    let p = slab.center();
    let size = slab.size();
    let lacquer = match slab.kind {
        Kind::Pier => {
            if p.z < 0. {
                0x591932
            } else {
                0x351b39
            }
        }
        Kind::Deck => 0x311a34,
        Kind::Terrace => 0x734438,
        _ if p.z < -26. => 0x0f1028,
        _ => 0x18132c,
    };
    m.block(p, size, lacquer, 0.08);
    if slab.kind == Kind::Deck {
        let d = vec3(0.08, 0., 0.08);
        for (y, h, c, g) in [
            (slab.min.y + 0.06, 0.12, WOOD, 0.21),
            (slab.max.y - 0.095, 0.13, MULBERRY, 0.31),
            (slab.max.y - 0.027, 0.04, BRASS, 0.83),
        ] {
            m.block(p.with_y(y), size.with_y(h) + d, c, g);
        }
    }
    if slab.kind == Kind::Pier && size.y > 15. {
        for y in [0.4, 3.94, 5.27, 10.9, 12.3, 17.2] {
            let h = if y < 0.5 { 0.72 } else { 0.29 };
            let size = size.with_y(h) + vec3(0.14, 0., 0.14);
            m.block(p.with_y(y), size, INK, 0.18);
            m.block(p.with_y(y + h * 0.48), size.with_y(0.061), BRASS, 0.63);
        }
    }
}

/// Slats lie just proud of the mirror. Gaps reveal the current beneath them.
fn boards(m: &mut Mesh, fit: &mut Fitter) {
    m.material = Material::Water;
    m.quad(
        vec3(-20., WATER, 29.),
        vec3(20., WATER, 29.),
        vec3(20., WATER, -25.),
        vec3(-20., WATER, -25.),
        0x123e51,
        0.,
    );
    m.material = Material::Timber;
    for i in 0..70 {
        let p = vec3(0., 0.014, 25.8 - i as f32 * 0.456);
        let half = if p.z < -3.3 || p.z > 22. { 3.1 } else { 1.32 };
        let ink = [0x59333a, 0x4a2f37, 0x58353c][i % 3];
        m.block(p, vec3(2. * half, 0.067, 0.438), ink, 0.12);
        for side in [-1., 1.] {
            let lip = p + vec3(side * (half - 0.11), 0.039, 0.);
            m.block(lip, vec3(0.064, 0.014, 0.422), BRASS, 0.45);
            if i % 3 == 0 {
                let nail = lip - Vec3::X * side * 0.12;
                m.tube(nail, nail + Vec3::Y * 0.019, 0.041, 0.032, 6, HONEY, 0.62);
            }
        }
    }
    // A simple double weave breaks to reveal two marked seats.
    for side in [-1., 1.] {
        for i in 0..158 {
            let p = |k: i32| {
                let u = k as f32 / 158.;
                vec3(
                    side * (0.25 + 0.092 * (u * TAU * 13.).sin() + 1.6 * u.powi(11)),
                    0.052,
                    21. - 26.4 * u,
                )
            };
            stripe(m, p(i), p(i + 1), Vec3::X * 0.022, 0xd9945e, 0.53);
        }
        for z in [-3.72, 1.7, 9.4, 17.1, 22.54] {
            let p = vec3(
                side * if !(-3.6..=22.).contains(&z) {
                    2.98
                } else {
                    1.51
                },
                0.,
                z,
            );
            let stem = Vec3::Y * 0.16;
            m.tube(p, p + stem, 0.21, 0.185, 8, INK, 0.23);
            m.tube(p + stem, p + stem * 1.15, 0.18, 0.21, 8, BRASS, 0.55);
            m.tube(p + stem * 1.15, p + stem * 1.53, 0.15, 0.08, 8, HONEY, 1.84);
        }
        for row in 0..11 {
            for seat in 0..6 {
                // The two missing aisles are the shoal's eddy and the
                // east boat channel. No seat protrudes through the hull.
                if (side < 0. && (7..=9).contains(&row) && seat >= 2) || (side > 0. && seat == 2) {
                    continue;
                }
                let x = seat as f32 * 1.12 + 2.48;
                let z = -1.97 + 2.12 * row as f32 - 0.022 * x * x;
                let base = vec3(x * side, 0., z);
                let tide = 0.16 + 0.066 * ((seat + row * 5) as f32 * 2.81).sin();
                let q = Quat::from_rotation_y(side * x * 0.041);
                let wood = if row % 2 == 0 { 0x572537 } else { 0x392132 };
                m.oriented(
                    base + Vec3::Y * (tide - 0.14),
                    vec3(0.93, 0.25, 0.13),
                    q,
                    wood,
                    0.25,
                );
                m.oriented(
                    base + Vec3::Y * tide,
                    vec3(0.99, 0.054, 0.16),
                    q,
                    0x986044,
                    0.41,
                );
                for s in [-1., 1.] {
                    let post = base + q * Vec3::X * s * 0.446;
                    m.oriented(
                        post + Vec3::Y * tide * 0.55,
                        vec3(0.083, tide + 0.073, 0.18),
                        q,
                        wood,
                        0.22,
                    );
                }
                let tag = base + Vec3::Y * (tide - 0.09) + q * Vec3::Z * 0.073;
                let w = q * Vec3::X * 0.062;
                let h = Vec3::Y * 0.077;
                m.letter(
                    [tag - w + h, tag + w + h, tag + w - h, tag - w - h],
                    INK,
                    0.15,
                    b'1' + seat as u8,
                    [0, 255],
                );
            }
        }
        // The sister's seat, a court solid.
        fit.part(m, piece::seat(side), |m| {
            let seat = vec3(1.86 * side, 0.52, Hall::SISTERS.z);
            for (dy, w, h, d, c) in [
                (-0.44, 1.72, 0.1, 0.84, INK),
                (-0.081, 1.74, 0.087, 0.84, BRASS),
                (-0.017, 1.7, 0.046, 0.82, MULBERRY),
            ] {
                m.block(seat + Vec3::Y * dy, vec3(w, h, d), c, 0.45);
            }
            for j in -3..=3 {
                let p = seat + vec3(0.19 * j as f32, -0.26, 0.398);
                let h = Vec3::Y * 0.136;
                let w = Vec3::X * 0.078;
                m.letter(
                    [p - w + h, p + w + h, p + w - h, p - w - h],
                    MULBERRY,
                    0.29,
                    if j == 0 {
                        if side > 0. { b'2' } else { b'1' }
                    } else {
                        b'+'
                    },
                    [0, 255],
                );
            }
        });
    }
}

/// A half-open folding screen in each dark bay. Its pattern is visible
/// behind the smaller round lamps even when the light effects are off.
fn bay(m: &mut Mesh, origin: Vec3, normal: Vec3, index: i32) {
    let tangent = normal.cross(Vec3::Y);
    let at = |x, y, z| origin + tangent * x + Vec3::Y * y + normal * z;
    m.material = Material::Timber;
    for i in 0..14 {
        let x = i as f32 * 0.46 - 3.22;
        let top = |x: f32| 2.0 + 1.52 * (1. - (x / 3.4).powi(2)).sqrt();
        let lum = if (index + i) % 6 < 2 {
            0x753046
        } else {
            0x381b3a
        };
        m.quad(
            at(x, 0., 0.),
            at(x, top(x), 0.),
            at(x + 0.46, top(x + 0.46), 0.),
            at(x + 0.46, 0., 0.),
            lum,
            0.55,
        );
        stripe(
            m,
            at(x, 0., 0.04),
            at(x, top(x), 0.04),
            tangent * 0.029,
            INK,
            0.16,
        );
        stripe(
            m,
            at(x, top(x), 0.035),
            at(x + 0.46, top(x + 0.46), 0.035),
            Vec3::Y * 0.081,
            BRASS,
            0.43,
        );
    }
    for y in [0., 0.39, 1.89, 2.08] {
        stripe(
            m,
            at(-3.22, y, 0.07),
            at(3.22, y, 0.07),
            Vec3::Y * 0.045,
            WOOD,
            0.23,
        );
    }
    let pivot = at(0., 0.39, 0.112);
    m.material = Material::Silk;
    for i in 0..19 {
        let edge = |i: i32| {
            let a = (i as f32 / 19. - 0.5) * 2.4;
            tangent * (a.sin() * 2.91)
                + Vec3::Y * (a.cos() * 2.61)
                + normal * if i % 2 == 0 { 0.18 } else { 0. }
        };
        let a = edge(i);
        let b = edge(i + 1);
        let color = if i % 2 == 0 { 0x932243 } else { 0x642043 };
        m.tri(pivot, pivot + a, pivot + b, color, 0.56);
        m.quad(
            pivot + a * 0.936,
            pivot + a,
            pivot + b,
            pivot + b * 0.936,
            if i % 2 == 0 { 0xea804b } else { 0xac5638 },
            0.81,
        );
        let line = normal * 0.023;
        m.quad(
            pivot + a * 0.46 + line,
            pivot + a * 0.49 + line,
            pivot + b * 0.49 + line,
            pivot + b * 0.46 + line,
            HONEY,
            0.86,
        );
        if i % 3 == 0 {
            stripe(
                m,
                pivot + line,
                pivot + a + line,
                tangent * 0.028,
                BRASS,
                0.72,
            );
        }
    }
    for s in [-1., 1.] {
        let top = at(s * 3., 3.43, 0.75);
        let lamp = top - Vec3::Y * (1.5 + 0.35 * s * (index as f32 * 1.81).sin());
        m.tube(top, lamp, 0.03, 0.03, 4, BRASS, 0.53);
        pendant(
            m,
            lamp,
            0.42,
            if index % 3 == 1 { 0xec624b } else { 0xf19061 },
        );
    }
}

fn galleries(m: &mut Mesh, fit: &mut Fitter) {
    for s in [-1., 1.] {
        let side = Vec3::X * s;
        // The bays line the side wall's inner face.
        fit.part(m, piece::side_wall(s), |m| {
            for i in 0..6 {
                let z = i as f32 * 8. - 16.;
                bay(m, vec3(19.89 * s, 0.39, z), -side, i);
                bay(m, vec3(19.89 * s, 6., z), -side, i + 1);
                bay(m, vec3(19.89 * s, 12.81, z), -side, i + 2);
            }
        });
        // And the front wall's.
        fit.part(m, piece::FRONT_WALL, |m| {
            for x in [-16., -8., 0., 8., 16.] {
                bay(
                    m,
                    vec3(x, if s > 0. { 12.9 } else { 6.24 }, 28.91),
                    Vec3::NEG_Z,
                    2,
                );
            }
        });
        // Overlapping scale motifs along the *underside* of the rail
        // leave the entire landing surface free.
        // Along each gallery's inner edge, its full length.
        let opera = cf_gameplay::flight::layout::OPERA;
        let rails = [
            (opera.mirrored.low_gallery, 4.41),
            (opera.mirrored.high_gallery, 11.35),
        ];
        for (k, (gallery, height)) in rails.into_iter().enumerate() {
            let solid = if k == 0 {
                piece::low_gallery(s)
            } else {
                piece::high_gallery(s)
            };
            fit.part(m, solid, |m| {
                let x = gallery.center[0] - gallery.size[0] * 0.5 - 0.03;
                let (depth, z) = (gallery.size[2], gallery.center[2]);
                let root = vec3(s * x, height, z - 0.5 * depth);
                for j in 0..depth as usize {
                    let p = root + Vec3::Z * (j as f32 + 0.5);
                    let point = p - Vec3::Y * if j % 4 == 0 { 0.72 } else { 0.41 };
                    let tip = Vec3::Z * 0.49;
                    let crown = p + Vec3::Y * 0.43;
                    m.tri(crown - tip, point, crown + tip, MULBERRY, 0.46);
                    for end in [-1., 1.] {
                        stripe(
                            m,
                            crown + tip * end - side * 0.036,
                            point - side * 0.036,
                            Vec3::Y * 0.05,
                            BRASS,
                            0.61,
                        );
                    }
                    let pos = p - side * 0.049 + Vec3::Y * 0.164;
                    m.quad(
                        pos - Vec3::Y * 0.219,
                        pos + tip * 0.32,
                        pos + Vec3::Y * 0.219,
                        pos - tip * 0.32,
                        if j % 4 == 0 { HONEY } else { 0xce6d51 },
                        0.85,
                    );
                }
            });
        }
    }
}

fn fly_loft(m: &mut Mesh, fit: &mut Fitter) {
    m.material = Material::Timber;
    for s in [-1., 1.] {
        // The loft springs from the side wall.
        fit.part(m, piece::side_wall(s), |m| {
            for i in 0..14 {
                let z = -24. + 4. * i as f32;
                let long = i % 3 == 0;
                let x = if long {
                    0.
                } else {
                    7.5 + 2.4 * (i as f32 * 1.53).sin()
                };
                let end = vec3(s * x, 22.7 - 0.13 * x, z);
                let start = vec3(s * 20., 20.1, z);
                m.beam(start, end, 0.31, WOOD, 0.18);
                m.beam(
                    start - Vec3::Y * 0.19,
                    end - Vec3::Y * 0.19,
                    0.19,
                    BRASS,
                    0.41,
                );
                if i < 13 && !long {
                    let down = Vec3::Y * 0.11;
                    m.quad(
                        start + Vec3::Z * 4. + down,
                        start + down,
                        end + down,
                        end + down + Vec3::Z * 4.,
                        0x211b35,
                        0.11,
                    );
                }
            }
            for x in [8., 16., 19.] {
                m.block(
                    vec3(s * x, 22.8 - 0.13 * x, 2.),
                    vec3(0.24, 0.4, 54.),
                    INK,
                    0.17,
                );
            }
        });
    }
}

fn south_door(m: &mut Mesh, fit: &mut Fitter) {
    // The doors and their arch are set into the front wall.
    fit.part(m, piece::FRONT_WALL, |m| {
        m.material = Material::Timber;
        for s in [-1., 1.] {
            let x = 5.1 * s;
            m.block(vec3(x, 3.2, 28.85), vec3(0.49, 6.4, 0.51), MULBERRY, 0.46);
            for i in 0..9 {
                let center = vec3(s * (6.3 + 1.53 * i as f32), 2.72, 28.8);
                m.block(
                    center,
                    vec3(1.29, 4.4, 0.129),
                    if i % 3 == 0 { 0xa53538 } else { 0x882a3a },
                    0.83,
                );
                for j in 0..5 {
                    m.block(
                        center + vec3(0., (j as f32 - 2.) * 0.74, -0.094),
                        vec3(1.34, 0.064, 0.12),
                        INK,
                        0.22,
                    );
                }
            }
        }
        for i in 0..10 {
            m.block(
                vec3(0., i as f32 * 0.54 + 0.21, 28.91),
                vec3(9.9, 0.49, 0.12),
                WOOD,
                0.26,
            );
        }
        // The half-circle punched out of each ferry ticket reappears over the
        // flood doors. On the return trip the gold cut points to the landing.
        let p = vec3(0., 4.18, 28.65);
        let arc = |theta: f32, r: f32| p + vec3(theta.cos(), 0.75 * theta.sin(), 0.) * r;
        for i in 0..46 {
            let a = PI * i as f32 / 46.;
            let b = PI * (i + 1) as f32 / 46.;
            m.tri(
                p,
                arc(a, 2.18),
                arc(b, 2.18),
                if i % 2 == 0 { 0xbd5141 } else { 0x873043 },
                0.74,
            );
            for (from, to, c, g) in [
                (2.18, 2.27, HONEY, 1.08),
                (2.27, 2.51, INK, 0.29),
                (2.51, 2.6, BRASS, 0.81),
            ] {
                m.quad(arc(a, from), arc(b, from), arc(b, to), arc(a, to), c, g);
            }
            let d = Vec3::Z * 0.031;
            let f = (a + b) * 0.5;
            m.tri(
                arc(a, 2.27) - d,
                arc(b, 2.27) - d,
                arc(f, 2.48) - d,
                HONEY,
                0.81,
            );
        }
    });
    for s in [-1., 1.] {
        fit.part(m, piece::FRONT_WALL, |m| {
            for x in [3.18, 4.76] {
                m.block(vec3(s * x, 2.67, 28.73), vec3(0.153, 5.39, 0.18), INK, 0.61);
                for j in 0..7 {
                    let nail = vec3(s * x, 0.42 + 0.75 * j as f32, 28.604);
                    m.oval(nail, Vec3::splat(0.075), 5, 3, BRASS, 0.82);
                }
            }
        });
        // The boat on the door step is the step's piece.
        fit.part(m, piece::DOOR_STEP, |m| {
            // Tapered ribs and a raised gunwale wrap the collision deck.
            for j in 0..12 {
                let rail = |k: i32| {
                    let u = k as f32 / 12.;
                    vec3(
                        s * (1.44 + 0.52 * (u * PI * 0.74).sin()),
                        0.91 + 0.4 * (u * PI - 1.6).cos().powi(4),
                        26.4 + 2.41 * u,
                    )
                };
                let a = rail(j);
                let b = rail(j + 1);
                m.quad(a, b, b.with_y(0.), a.with_y(0.), WOOD, 0.36);
                m.tube(a, b, 0.064, 0.064, 5, BRASS, 0.72);
                stripe(
                    m,
                    a - Vec3::Y * 0.24,
                    b - Vec3::Y * 0.24,
                    Vec3::Y * 0.059,
                    MULBERRY,
                    0.71,
                );
                if j % 3 == 0 {
                    let outside = Vec3::X * (s * 0.022);
                    m.tube(
                        a + outside,
                        a.with_y(0.) + outside,
                        0.074,
                        0.052,
                        4,
                        INK,
                        0.28,
                    );
                }
            }
            let prow = vec3(s * 1.476, 0.83, 26.43);
            m.tube(
                prow - Vec3::Y * 0.784,
                prow + Vec3::Y * 0.18,
                0.095,
                0.13,
                6,
                MULBERRY,
                0.46,
            );
            m.oval(prow + Vec3::Y * 0.21, Vec3::splat(0.129), 6, 4, BRASS, 0.91);
            for j in 0..3 {
                let p = vec3(
                    s * (1.36 - 0.093 * j as f32),
                    0.56,
                    26.373 - j as f32 * 0.009,
                );
                m.tri(
                    p,
                    p + Vec3::X * (-s * 0.49),
                    p - Vec3::Y * (0.39 - 0.051 * j as f32),
                    if j == 1 { MULBERRY } else { BRASS },
                    0.58,
                );
            }
            m.block(
                vec3(s * 0.63, 0.711, 27.6),
                vec3(1.15, 0.039, 0.49),
                MULBERRY,
                0.49,
            );
            m.oriented(
                vec3(s * 0.63, 0.746, 27.62),
                vec3(0.32, 0.021, 0.147),
                Quat::from_rotation_y(s * 0.31),
                0xffdf95,
                0.89,
            );
        });
    }
    fit.part(m, piece::FRONT_WALL, |m| {
        for (y, color) in [(5.57, BRASS), (5.71, INK)] {
            m.block(vec3(0., y, 28.77), vec3(10.83, 0.13, 0.42), color, 0.49);
        }
    });
    fit.part(m, piece::DOOR_STEP, |m| {
        // The boat's square lamp is unique. Round paper lamps light the boxes.
        let p = vec3(1.04, 2.76, 27.11);
        m.tube(
            p + vec3(0.36, -2.06, 0.),
            p + vec3(0.36, 0.84, 0.),
            0.055,
            0.045,
            6,
            WOOD,
            0.35,
        );
        m.block(p, Vec3::splat(0.76), HONEY, 2.08);
        for s in [-1., 1.] {
            m.block(p + Vec3::Y * 0.408 * s, vec3(0.88, 0.082, 0.88), WOOD, 0.24);
            for j in [-1., 1.] {
                m.block(
                    p + vec3(s * 0.371, 0., j * 0.371),
                    vec3(0.046, 0.79, 0.046),
                    BRASS,
                    0.44,
                );
            }
        }
    });
}

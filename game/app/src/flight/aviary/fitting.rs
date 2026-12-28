//! Motion inside the Aviary. The journey owns the timing and the touch
//! points. The mesh follows those events, including a saved return home.
use super::*;

/// Three porcelain thimbles ride on brass pins inside the jade bowl.
/// The requested one tips toward its owner until the flock is gathered.
pub(super) fn cups(m: &mut Mesh, n: &Journey, p: Pose, arrivals: [f32; 3]) {
    m.material = Material::Porcelain;
    let to = (p.center() - BOWL).with_y(0.).normalize_or(Vec3::Z);
    for (slot, tip) in arrivals.into_iter().enumerate() {
        let waiting = n.pending_group() == Some(slot);
        let selected = n.pending_group().unwrap_or(n.group) == slot;
        let pin = BOWL + vec3((slot as f32 - 1.) * 0.235, 1.103, 0.14);
        let up = Vec3::Y;
        // A request leans toward the Saint. A returning group tips its cup
        // back on the pin. A queued swap keeps its invitation until fulfilled.
        let tip = if waiting { 0. } else { tip };
        let hinge = pin + up * (0.055 + 0.074 * f32::from(selected) + 0.056 * tip);
        let axis = (up + to * (0.98 * f32::from(waiting) - 1.13 * tip)).normalize();
        let rim = hinge + axis * 0.119;
        cord(m, pin, hinge, 0.022, GOLD);
        m.tube(hinge, rim, 0.05, 0.093, 7, PAPER, 0.32);
        let lip = rim + (rim - hinge) * 0.18;
        m.tube(
            rim,
            lip,
            0.098,
            0.098,
            7,
            if selected { LEMON } else { JADE },
            0.68,
        );
        m.tube(
            lip,
            lip + (rim - hinge) * 0.03,
            0.076,
            0.076,
            7,
            if waiting { GLASS } else { INDIGO },
            0.52,
        );
        let side = vec3(axis.y, -axis.x, 0.).normalize();
        let edge = lip + side.cross(axis) * 0.091;
        let stem = axis * 0.155;
        let light = 0.63 + 1.47 * tip;
        if n.progress.groups[slot] == Species::Spider {
            for s in [-1., 1.] {
                for h in [0.15, 0.85] {
                    let a = edge + stem * h;
                    let b = edge + side * s * 0.076 + stem * (1. - h);
                    m.tri(a - stem * 0.075, b, a + stem * 0.075, 0xff997f, light);
                }
            }
            diamond(m, edge + stem * 0.5, 0.034, 0xffedce, light);
        } else if n.progress.groups[slot] == Species::Beetle {
            // The paired wing cases separate along a dark central seam.
            for sign in [-1., 1.] {
                let w = side * sign;
                m.quad(
                    edge,
                    edge + w * 0.064 + stem * 0.44,
                    edge + w * 0.021 + stem,
                    edge + w * 0.009 + stem * 0.51,
                    GLASS,
                    light,
                );
            }
        } else {
            let quill = stem + side * 0.062;
            m.tri(
                edge,
                edge + quill * 0.47 - side * 0.045,
                edge + quill,
                PAPER,
                light,
            );
            m.tri(
                edge,
                edge + quill * 0.38 + side * 0.044,
                edge + quill * 0.78,
                LEMON,
                light,
            );
        }
    }
}

fn ribbon(m: &mut Mesh, t: f32, i: usize, flick: f32) {
    let center = STRIPS[i];
    let peg = center.with_y([4.33, 4.57][i]);
    let wave = flick.clamp(0., 1.);
    let ink = if i == 0 { GOLD } else { SEA };
    cord(m, peg, center + Vec3::Y * 0.88, 0.018, ink);
    let root = center + Vec3::Y * 0.88;
    let spread = Vec3::X * 0.33;
    cord(m, root - spread, root + spread, 0.05, ink);
    let side = if i == 0 { 1. } else { -1. };
    let bend = |j: i32| {
        let f = j as f32 / 8.;
        let x = 0.084 * (t * 2.3 - 2.8 * f + i as f32).cos();
        let pulse = wave * (1.03 + 0.48 * (wave * 16. - f * 5.).sin());
        let twist = 0.22 * (4. * f - t * 2.1).sin() + pulse * f;
        let width = 0.273 - 0.052 * f;
        let r = vec3(twist.cos(), 0., twist.sin()) * width;
        let at = root
            + vec3(
                f * (x + side * pulse * 0.57),
                -f * (1.79 - pulse * f * 0.54),
                f * (pulse + 0.09 * (f * 5. + t * 2.2).cos()),
            );
        (at - r, at + r)
    };
    m.material = Material::Silk;
    for k in 0..8 {
        let (a, b) = bend(k);
        let (d, c) = bend(k + 1);
        let col = if k == 0 || k == 6 || wave > 0.72 {
            PAPER
        } else {
            ink
        };
        let glow = 0.52 + wave * 1.4;
        if k == 3 {
            m.letter(
                [d, c, b, a],
                if i == 0 { MULBERRY } else { JADE },
                glow,
                b'*',
                [0, 255],
            );
        } else {
            m.quad(a, b, c, d, col, glow);
        }
        cord(m, a, d, 0.013, PAPER);
        cord(m, b, c, 0.013, PAPER);
    }
    let (a, b) = bend(8);
    m.tri(a, b, (a + b) * 0.5 - Vec3::Y * 0.17, ink, 0.83);
}

/// The sill is woven from a single loop of gold. It draws up to the tie
/// between the paired silks once its occupant steps off.
fn sill(m: &mut Mesh, t: f32, called: f32) {
    m.material = Material::Bronze;
    let u = (called * 1.22 - 0.05).clamp(0., 1.);
    let lift = u * u * (3. - 2. * u);
    let center = SILL + vec3(0., 0.327 + lift * 4.013, -0.04);
    let swing = Quat::from_rotation_y(0.106 * (1.74 * t).sin());
    let x = swing * Vec3::X;
    let y = Vec3::Y;
    let rim = |a: f32| center + x * a.sin() * 0.761 - y * a.cos() * 0.744;
    for j in -15..15 {
        let a = j as f32 * PI / 15.;
        let b = (j + 1) as f32 * PI / 15.;
        let low = rim(a);
        let high = rim(b);
        let width = 0.031 + 0.047 * (a * 0.5).cos().powi(4);
        m.quad(
            low,
            high,
            high.lerp(center, width),
            low.lerp(center, width),
            GOLD,
            0.82,
        );
        if j % 3 == 0 {
            cord(m, low, high, 0.023, PAPER);
        }
    }
    let branch = center - y * 0.543;
    m.tube(
        branch - x * 0.562,
        branch + x * 0.562,
        0.039,
        0.039,
        6,
        LEMON,
        0.83,
    );
    for s in [-1., 1.] {
        let end = rim(s * 2.36);
        let top = vec3(0., 7.13, 12.2) + x * s * 0.139;
        cord(m, end, top, 0.014, GOLD);
        let down = rim(s * 0.486);
        let tail = down
            + vec3(
                0.047 * (t * 3.).sin(),
                -0.378 + 0.023 * s,
                0.031 * (t * 5.).cos(),
            );
        cord(m, down, tail, 0.017, GOLD);
        diamond(m, tail, 0.089, if s < 0. { SEA } else { LEMON }, 0.94);
    }
}

fn starling(m: &mut Mesh, t: f32, called: f32, visitor: Visitor<'_>) {
    let mask = visitor.mask;
    let u = called.clamp(0., 1.);
    sill(m, t, u);
    if u >= 1. {
        return;
    }
    let sine = (u * PI).sin();
    let path = |a: f32| SILL.lerp(mask, a) + vec3(1.32, 1.85, -0.52) * (a * PI).sin();
    // A pair of loose threads follow the flight arc. Shrink both ends into
    // the incoming mask so a restored scene contains no detached remnants.
    if sine > 0.001 {
        m.material = Material::Bronze;
        for side in [-1., 1.] {
            let strand = |j: i32| {
                let k = j as f32 / 12.;
                let a = u - k * 0.313 * sine;
                let angle = t * 7.4 - k * 4.24;
                path(a)
                    + vec3(angle.sin(), angle.cos(), 0.26 * side)
                        * (sine * side * (k * PI).sin() * 0.23)
            };
            for j in 0..12 {
                let w = (1. - j as f32 / 12.) * 0.032 * sine;
                cord(
                    m,
                    strand(j),
                    strand(j + 1),
                    w,
                    if side < 0. { LEMON } else { SEA },
                );
            }
        }
    }
    let focus = path(u);
    let scale = (1. - u * u * u).max(0.);
    let top = Vec3::Y * scale;
    let pivot = focus + top * (0.025 * (t * 4.).sin() + 0.022);
    // Perched, the stray cocks its head toward the visitor and fluffs up
    // when a loose group brushes the rail. The call takes over in flight.
    let turn = (1. - u * 5.).max(0.);
    let gust = visitor.wake.pressure(SILL, 1.89) * turn;
    let to = mask - SILL;
    let interest = people::nearness(SILL, mask, 7.6) * turn;
    let twist = (0.22 * (3.32 * t).sin() + 0.304) * (1. - interest)
        + to.x.atan2(to.z.max(0.64)).clamp(-1.14, 1.14) * interest;
    let travel = path(u + 0.001) - path(u);
    let look = Quat::from_rotation_y(twist) * Vec3::Z;
    let z = travel
        .normalize_or(Vec3::Z)
        .lerp(look, turn)
        .normalize_or(look);
    let tilt = interest * to.y.clamp(-1., 1.) * 0.45;
    bird(m, t, pivot, z, tilt, gust, u);
}

/// Return the actual beak tip so the tailor's thread can follow the tug.
pub(super) fn bird(
    m: &mut Mesh,
    t: f32,
    pivot: Vec3,
    z: Vec3,
    tilt: f32,
    gust: f32,
    u: f32,
) -> Vec3 {
    let scale = (1. - u * u * u).max(0.);
    let sine = (u * PI).sin();
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X) * scale;
    let y = z.cross(x);
    let z = z * scale;
    m.material = Material::Feather;
    m.oval(
        pivot,
        vec3(0.189, 0.206, 0.172) * scale,
        9,
        6,
        0x244d76,
        0.34,
    );
    let (sin, cos) = tilt.sin_cos();
    let beak = z * cos + y * sin;
    let head = pivot + y * (0.177 + 0.022 * (7. * t).sin()) + beak * 0.096;
    m.oval(head, Vec3::splat(0.157 * scale), 9, 5, INDIGO, 0.38);
    let tip = head + beak * 0.294 - y * 0.053;
    m.tube(
        head + beak * 0.119,
        tip,
        0.052 * scale,
        0.003 * scale,
        5,
        LEMON,
        0.92,
    );
    let tail = pivot - z * 0.5 - y * 0.093;
    for s in [-1., 1.] {
        let side = x * s;
        let eye = head + beak * 0.13 + y * 0.019 + side * 0.093;
        m.oval(eye, Vec3::splat(0.026 * scale), 6, 3, LEMON, 1.9);
        m.tri(
            pivot - side * 0.069,
            pivot + side * 0.09,
            tail + side * 0.085,
            INDIGO,
            0.13,
        );
        let flap = (t * 25.).sin() * 0.54 * sine + (t * 4.21).sin() * 0.076 + 0.302 * gust;
        let flex = 0.693 + 0.083 * (t * 3.22).sin() + f32::min(1., u * 7.) * 0.257;
        let shoulder = pivot + side * 0.133 + y * 0.066;
        let fold = pivot + side * (0.365 * flex) + y * (0.213 + flap * 0.19);
        let tip = fold + side * flex * 0.39 + y * (flap + 0.37 * flex - 0.15) - z * 0.135;
        let joint = pivot - z * 0.109 - y * 0.095;
        m.tri(shoulder, fold, joint, JADE, 0.57);
        let bib = pivot + z * 0.185;
        m.tri(
            bib - y * 0.104,
            bib - y * 0.023,
            pivot + side * 0.161 + z * 0.11 + y * 0.062,
            PAPER,
            0.99,
        );
        m.tri(shoulder, fold, tip, 0x6ea79f, 0.67);
        cord(m, shoulder, fold, 0.027 * scale, GOLD);
        cord(m, fold, tip, 0.023 * scale, PAPER);
        m.tri(
            shoulder,
            pivot + z * 0.169 - y * 0.022,
            pivot + z * 0.119 - y * 0.134,
            LEMON,
            0.88,
        );
        for j in 0..5 {
            let f = j as f32 * 0.22;
            let barb = tip - side * (f * 0.265) - z * (f * 0.157) - y * (f * 0.529);
            let a = fold.lerp(joint, f);
            let b = fold.lerp(joint, f + 0.22);
            m.tri(a, b, barb, if j % 2 == 0 { 0x627cac } else { INDIGO }, 0.58);
            m.tri(
                a,
                a.lerp(b, 0.21) + z * 0.006,
                barb,
                if j == 0 { LEMON } else { SEA },
                0.89,
            );
        }
        let foot = pivot + side * 0.063 - y * 0.1;
        cord(m, foot, foot - y * 0.133, 0.012 * scale, GOLD);
    }
    tip
}

/// Paired silk curtains pull to the posts when a route becomes available.
/// Even closed, the curtain is soft enough for a scattered flock to pass.
fn curtains(m: &mut Mesh, gate: Vec3, t: f32, parted: f32, canal: bool) {
    m.material = Material::Silk;
    let (width, h, main, lining, thread) = if canal {
        (3.2, 4.85, 0x214358, JADE, SEA)
    } else {
        (4.8, 5.83, 0x4f274a, MULBERRY, GOLD)
    };
    for s in [-1., 1.] {
        let track = |u: f32, v: f32| {
            let folds = (u * TAU * 4.).sin();
            let edge = 0.014 + (width - 0.49) * parted;
            let x = s * (edge + (width - 0.06 - edge) * u);
            let hem = (1. - u) * 0.237 + v * 0.077 * (t * 2.82 - u * 4.12).sin();
            let y = h * (1. - v) + v * (0.212 + hem);
            let depth = 0.132 * folds + 0.083 * v * (t * 2.13 + u * 3.42).sin();
            gate.with_y(0.) + vec3(x, y, depth)
        };
        for i in 0..16 {
            let u = i as f32 / 16.;
            let next = (i + 1) as f32 / 16.;
            for (lo, hi, ink, glow) in [
                (0., 0.094, lining, 0.34),
                (0.094, 0.111, thread, 0.67),
                (0.111, 0.814, if i % 4 < 2 { main } else { lining }, 0.26),
                (0.814, 0.959, main, 0.45),
                (0.959, 0.982, thread, 0.67),
                (0.982, 1., main, 0.31),
            ] {
                m.quad(
                    track(u, lo),
                    track(next, lo),
                    track(next, hi),
                    track(u, hi),
                    ink,
                    glow,
                );
            }
            if i % 2 == 0 {
                let p = track(u, 0.816);
                let q = track(next, 0.816);
                m.tri(p, q, (p + q) * 0.5 + vec3(0., -0.291, 0.026), thread, 0.69);
            }
            if i == 0 || i == 14 {
                let a = track(u, 0.);
                let b = track(u, 1.);
                cord(m, a, b, 0.049, thread);
                let drop = b - Vec3::Y * 0.204;
                cord(m, b, drop, 0.024, thread);
                diamond(m, drop, 0.147, LEMON, 0.87);
            }
        }
        // Touching feathers become two matching pinions at the opened gate.
        let front = Vec3::Z * 0.311;
        let root = track(0.043, 0.666) + front;
        let tip = track(0.691, 0.227) + front;
        cord(m, root, tip, 0.032, thread);
        for j in 0..5 {
            let f = 0.122 * j as f32;
            let a = root.lerp(tip, f);
            let b = root.lerp(tip, f + 0.098);
            let c = track(0.512 + 0.094 * j as f32, 0.612 - 0.078 * j as f32) + front;
            m.tri(a, b, c, if j % 2 == 0 { thread } else { PAPER }, 0.71);
        }
    }
}

pub(super) fn draw(
    m: &mut Mesh,
    t: f32,
    called: f32,
    opened: bool,
    colony: Option<[Species; 3]>,
    flick: [f32; 2],
    visitor: Visitor<'_>,
) {
    starling(m, t, called, visitor);
    curtains(m, GATE, t, (called * 1.27 - 0.27).clamp(0., 1.), false);
    curtains(m, SIDE_GATE, t, f32::from(opened), true);
    for (i, charge) in flick.into_iter().enumerate() {
        ribbon(m, t, i, charge);
    }
    if opened {
        m.material = Material::Chime;
        let p = WATER_GATE + Vec3::Z * 0.425;
        for s in [-1., 1.] {
            let p = p + Vec3::X * s * 3.2;
            m.block(p + Vec3::Y * 2.36, vec3(0.104, 4.72, 0.067), GLASS, 1.32);
            for i in 0..4 {
                let f = (i as f32 * 0.25 + t * 0.17).fract();
                diamond(m, p + vec3(-0.18 * s, f * 4.7, 0.), 0.16, GLASS, 1. + f);
            }
        }
        loop_band(
            m,
            p + Vec3::Y * 5.05 + Vec3::Z * 0.733,
            Vec3::X * 1.02,
            Vec3::Y * 1.02,
            0.9,
            GLASS,
            1.64,
        );
    }
    if let Some(groups) = colony {
        m.material = Material::Porcelain;
        loop_band(
            m,
            BOWL + Vec3::Y * 1.12,
            Vec3::X * 0.719,
            Vec3::Z * 0.719,
            0.88,
            GLASS,
            1.54,
        );
        for j in 0..7 {
            let a = TAU * j as f32 / 7. + 0.84 * t;
            let p = BOWL
                + vec3(
                    a.sin() * 0.66,
                    1.221 + 0.021 * (a * 3. + 4. * t).sin(),
                    a.cos() * 0.66,
                );
            garden::beetle(m, p, vec3(a.cos(), 0., -a.sin()), 0.89, t + 0.13 * j as f32);
        }
        for (i, species) in groups.into_iter().enumerate() {
            let p = BOWL
                + vec3(
                    (i as f32 - 1.) * 0.235,
                    1.64 + 0.07 * (i as f32 + t * 2.).sin(),
                    0.,
                );
            if species == Species::Spider {
                crate::flight::silk::spider(m, p, Vec3::Z, 0.083, t, true);
            } else if species == Species::Beetle {
                garden::beetle(m, p, Vec3::Z, 0.75, t);
            } else {
                diamond(m, p, 0.11, LEMON, 1.1);
            }
        }
    }
}

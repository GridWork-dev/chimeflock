//! The people along the rail perform in pairs. Reuse the open edges of
//! the folded robes, cuffs and faces so all forty can animate at street level.
use super::*;
use crate::flight::pageant::Dance;
use cf_gameplay::flight::ceremony::STRIDE;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Role {
    Parasol,
    Pinwheel,
    Lantern,
    Fan,
}

struct Onlooker {
    feet: Vec3,
    facing: Vec3,
    partner: f32,
    seed: usize,
    role: Role,
    lift: f32,
    gust: f32,
    glance: f32,
    /// Everything the closing dance adds. Zero in the ordinary square.
    part: Part,
}

pub(in crate::flight::aviary) fn crowd(
    m: &mut Mesh,
    t: f32,
    opened: f32,
    visitor: Visitor<'_>,
    ring: Option<(Vec3, f32)>,
    parade: Option<Parade>,
    dance: Option<&Dance>,
) {
    m.material = Material::Silk;
    let pause = visitor
        .reply
        .mend
        .map(|(at, age)| (nearest_fans(at, opened), age));
    let mut place = 0..;
    places(opened, |spot, facing, seed, side| {
        let index = place.next();
        let invited = dance
            .zip(index)
            .map(|(d, i)| d.onlooker(i, spot, facing, visitor.mask));
        let (spot, facing) = invited.map_or((spot, facing), |i| (i.feet, i.facing));
        let near = nearness(spot + Vec3::Y, visitor.mask, 3.4);
        let feet = spot - facing * near * 1.12;
        let eye = feet + Vec3::Y * 1.46;
        let gust = visitor.wake.pressure(eye, 2.47);
        let gaze = visitor.mask - eye;
        let gaze = gaze / gaze.length().max(0.68);
        // The western row turns with the walking Ox, the eastern row with
        // the lantern houses. Lamps echo the shorter stride. A close pass
        // takes priority, with a glance upward for an overhead flight.
        let (face, lift) = if let Some(p) = parade {
            let to = if spot.x < 0. { p.ox } else { p.cart };
            let distance = spot.distance(to);
            let attention = opened * nearness(spot, to, 32.);
            let beat = TAU * p.metres / (STRIDE * 0.75) - distance * 0.43;
            let wave = (0.5 + beat.cos() * 0.5).powi(2);
            let turn = (to - feet).with_y(0.).normalize_or_zero();
            (
                facing.lerp(turn, 0.84 * attention * (1. - near)),
                opened * 0.18 + attention * (0.31 + 0.51 * wave),
            )
        } else {
            (facing, opened)
        };
        // Cheering spreads out from the answered bell. A second hand
        // answers its partner just after the first one goes up.
        let answering = seed % 2 == 1;
        let cheer = ring.map_or(0., |(at, age)| {
            let delay = if answering { 0.064 } else { 0. };
            let phase = ((age - at.distance(spot) * 0.011 - delay) / 0.59).clamp(0., 1.);
            4. * phase * (1. - phase)
        });
        let role = match seed % 4 {
            0 => Role::Parasol,
            1 => Role::Pinwheel,
            2 => Role::Lantern,
            _ => Role::Fan,
        };
        // Still the two nearest fans, then join the ring's travelling wave.
        // Choose them at the repair point so a moving Saint can't pass the
        // gesture along the whole row. Sidesteps remain live underneath it.
        let mut clock = t;
        let mut lift = lift.max(near).max(cheer);
        let mut glance = gaze.y * nearness(eye, visitor.mask, 5.5);
        let mut face = face;
        let mut part = Part::default();
        if let Some(i) = invited {
            // Turn from the procession to the ring, and lift with the flock.
            face = face.lerp(i.facing, i.turned);
            lift += (i.part.lift.max(near) - lift) * i.turned;
            glance += ((visitor.mask - eye).normalize_or_zero().y * 1.5 - glance) * i.turned;
            part = i.part;
        }
        if let Some((fans, age)) = pause
            && fans.contains(&spot)
        {
            let hold = (age / 0.09).min(1.) * ((0.75 - age) / 0.38).min(1.);
            let hold = hold * hold * (3. - 2. * hold);
            clock -= age * hold;
            lift += (1. - lift) * hold;
        }
        Onlooker {
            feet,
            facing: (face + gaze.with_y(0.) * (0.49 * near)).normalize_or(facing),
            partner: if answering { -side } else { side },
            seed,
            role,
            lift,
            gust,
            glance,
            part,
        }
        .draw(m, clock);
    });
}

/// How many of the row beside the north arch can come forward, on each side.
pub(in crate::flight) const ROW: usize = 8;

/// The spot by the north arch a guest came from, by its index in the row.
pub(in crate::flight) fn forward(index: usize) -> Option<(f32, usize)> {
    let (side, k) = (index / (12 + ROW), index % (12 + ROW));
    let s = if side == 0 { -1. } else { 1. };
    k.checked_sub(12).map(|j| (s, j))
}

fn nearest_fans(at: Vec3, opened: f32) -> [Vec3; 2] {
    let mut pair = [(f32::INFINITY, Vec3::ZERO); 2];
    places(opened, |spot, _, seed, _| {
        if seed % 4 == 3 {
            let d = spot.distance_squared(at);
            if d < pair[0].0 {
                pair[1] = pair[0];
                pair[0] = (d, spot);
            } else if d < pair[1].0 {
                pair[1] = (d, spot);
            }
        }
    });
    pair.map(|(_, spot)| spot)
}

fn places(opened: f32, mut watch: impl FnMut(Vec3, Vec3, usize, f32)) {
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        for k in 0..12 {
            let z = -22.8 + 4.14 * k as f32;
            let y = if (5.1..19.).contains(&z) { 1.68 } else { 0. };
            let p = vec3(s * (21.44 + 0.35 * (k % 3) as f32), y, z);
            watch(p, -Vec3::X * s, k + i * 6, s);
        }
        for j in 0..8 {
            let offset = opened * (6.71 + 0.27 * j as f32);
            let x = s * (0.62 + 1.27 * j as f32 + offset);
            let z = -28.6 + 0.15 * (j % 3) as f32 - 0.76 * opened;
            watch(vec3(x, 0., z), Vec3::Z, j + 12 + i * 10, s);
        }
    }
}

// Flat front panels keep the lapel, cheeks and ink eyes on the same plane.
fn edge(center: Vec3, x: Vec3, z: Vec3) -> [Vec3; 6] {
    let half = x * 0.5;
    [z + half, z - half, -x, -z - half, -z + half, x].map(|v| center + v)
}

fn fold<const N: usize>(m: &mut Mesh, a: &[Vec3; N], b: &[Vec3; N], ink: u32, light: f32) {
    for i in 0..N {
        let j = (i + 1) % N;
        m.quad(a[i], b[i], b[j], a[j], ink, light);
    }
}

fn crown(m: &mut Mesh, base: &[Vec3; 6], peak: Vec3, ink: u32) {
    for i in 0..6 {
        m.tri(base[i], peak, base[(i + 1) % 6], ink, 0.18);
    }
}

impl Onlooker {
    fn draw(&self, m: &mut Mesh, t: f32) {
        let Self {
            feet,
            facing,
            partner,
            seed,
            role,
            lift,
            gust,
            part,
            ..
        } = *self;
        let phase = t * 1.57 + (seed / 2) as f32 * 2.17;
        let small = role == Role::Pinwheel;
        let shortest = if small { 1.23 } else { 1.57 };
        let h = shortest + ((seed * 3) % 5) as f32 * 0.047;
        let answering = matches!(role, Role::Fan | Role::Pinwheel);
        let exchange = (0.5 + 0.5 * (phase - if answering { 0.7 } else { 0. }).cos()).powi(3);
        let turn = exchange * (1. - lift);
        let wave = (t * 2.8 + seed as f32 * 1.32).sin();
        let x = Vec3::Y.cross(facing) * partner;
        let y = Vec3::Y;
        let z = facing;
        let color = [MULBERRY, 0xb34b34, TEA, INDIGO, LILAC, 0xb57635][seed % 6];
        let trim = if (seed / 2).is_multiple_of(2) {
            GINGER
        } else {
            SEA
        };
        // Two steps in a long robe: the hem swings out over each sole and
        // the shoulders rock across it. The bow folds over a still hem.
        let [first, second] = part.soles;
        let rock = Vec3::Y.cross(facing) * ((first * PI).sin() - (second * PI).sin());
        let stride = z * (0.11 * (first + second)) - y * (0.07 * part.dip);
        let feet = feet + y * (0.1 * ((first * PI).sin() + (second * PI).sin()));
        let lean = x * (0.057 * turn + 0.029 * wave) - z * (0.079 * gust);
        let lean = lean + rock * 0.13 + stride + (z * 0.44 - y * 0.2) * part.bow;
        let shoulder = feet + y * (h * 0.737 + 0.016 * wave + 0.046 * lift) + lean;
        let hips = feet + y * (h * 0.49) + rock * 0.07 + stride * 0.6;
        let hem = edge(feet, x * 0.286, z * 0.221);
        let waist = edge(hips, x * 0.211, z * 0.16);
        let belt = edge(hips + y * 0.116, x * 0.205, z * 0.169);
        let chest = edge(shoulder, x * 0.244, z * 0.177);
        fold(m, &hem, &waist, color, 0.21);
        let emblem = if small { b'v' } else { b'+' };
        let crest = feet + y * 0.186 + z * 0.218;
        let l = x * 0.097;
        let r = y * 0.091 - z * 0.006;
        m.letter(
            [crest - l - r, crest + l - r, crest + l + r, crest - l + r],
            color,
            0.45,
            emblem,
            [0, 255],
        );
        fold(m, &waist, &belt, trim, 0.46);
        fold(m, &belt, &chest, color, 0.33);
        crown(m, &chest, shoulder + y * 0.112, color);
        let neck = shoulder + z * 0.181;
        let lapel = neck - y * 0.169 + z * (0.019 + gust * 0.048);
        m.tri(neck - x * 0.119, neck + x * 0.119, lapel, PAPER, 0.47);
        m.tri(
            neck - x * 0.088 + z * 0.005,
            neck + x * 0.077 + z * 0.005,
            neck - y * 0.112 + z * 0.058,
            trim,
            0.52,
        );
        self.face(m, shoulder, x, turn, trim);
        let reach = 0.072 * exchange + 0.29 * lift + 0.123 * gust;
        let hand = shoulder + x * (0.294 + 0.061 * wave) + y * (0.103 + reach) + z * 0.294;
        let other = shoulder - x * (0.248 + 0.062 * wave) + y * (-0.272 + reach * 1.47) + z * 0.27;
        for (s, end) in [(1., hand), (-1., other)] {
            let start = shoulder + x * s * 0.151;
            let elbow = start + x * s * 0.192 + z * 0.087 + y * (-0.197 + reach * 0.49);
            sleeve(m, [start, elbow, end], x * s, z * gust, color, trim);
        }
        match role {
            Role::Parasol => parasol(m, hand, x, z, turn, gust, wave),
            Role::Pinwheel => pinwheel(m, hand, x, z, t + seed as f32, gust, lift),
            Role::Lantern => lantern(m, hand, x, z, lift, gust, wave),
            Role::Fan => fan(m, hand, x, z, exchange, lift, gust),
        }
    }

    fn face(&self, m: &mut Mesh, shoulder: Vec3, x: Vec3, turn: f32, trim: u32) {
        let small = self.role == Role::Pinwheel;
        let y = Vec3::Y;
        let z = self.facing;
        let glance = self.glance;
        let gust = self.gust;
        // Paired glances in the quiet bars give way to the flight path.
        let (sin, cos) = (0.69 * turn).sin_cos();
        let u = x * cos - z * sin;
        let f = z * cos + x * sin;
        let (nod, level) =
            (glance * 0.52 + gust * 0.18 + if small { turn * 0.29 } else { -turn * 0.13 }
                - 0.62 * self.part.bow)
                .sin_cos();
        let v = y * level - f * nod;
        let f = f * level + y * nod;
        let face = shoulder + y * 0.208 + f * 0.045;
        let jaw = edge(face - v * 0.132, u * 0.117, f * 0.103);
        let brow = edge(face + v * 0.083, u * 0.182, f * 0.145);
        let hair = edge(face + v * 0.166, u * 0.186, f * 0.121);
        for i in 0..6 {
            let j = (i + 1) % 6;
            let (color, glow) = if (2..=4).contains(&i) {
                (HAIR, 0.11)
            } else {
                (SKIN, 0.38)
            };
            m.quad(jaw[i], brow[i], brow[j], jaw[j], color, glow);
        }
        fold(m, &brow, &hair, HAIR, 0.12);
        crown(m, &hair, face + v * 0.218, HAIR);
        for sign in [-1., 1.] {
            let eye = face + f * 0.14 + u * sign * 0.048;
            m.quad(
                eye + v * 0.035,
                eye + u * 0.022,
                eye - v * 0.023,
                eye - u * 0.022,
                INK,
                0.,
            );
            m.tri(
                eye + v * 0.019 + f * 0.004,
                eye + u * 0.012 + f * 0.004,
                eye - u * 0.006 + f * 0.004,
                PAPER,
                0.44,
            );
            let lock = face + v * 0.089 + f * 0.149;
            m.tri(
                lock,
                lock + u * sign * 0.089,
                lock + u * sign * 0.024 - v * 0.036,
                HAIR,
                0.18,
            );
            let blush = face + u * sign * 0.072 - v * 0.041 + f * 0.136;
            m.tri(
                blush - u * 0.031,
                blush + u * 0.021,
                blush - v * 0.029,
                CLAY,
                0.53,
            );
            let cheek = face + u * sign * 0.147;
            m.tri(
                cheek + v * 0.137 + f * 0.094,
                cheek + u * sign * 0.045 - f * 0.129,
                cheek - v * 0.122 + f * 0.014,
                HAIR,
                0.1,
            );
        }
        let smile = face - v * 0.069 + f * 0.122;
        m.tri(
            smile - u * 0.04,
            smile + u * 0.04,
            smile - v * 0.021,
            MULBERRY,
            0.1,
        );
        if small {
            for sign in [-1., 1.] {
                let tie = face + v * 0.162 + u * sign * 0.123;
                bead(m, tie, u * 0.092, v * 0.091, f * 0.133, HAIR);
                let tail =
                    tie + u * sign * (0.118 + 0.141 * gust) - v * 0.229 - f * (0.031 + 0.18 * gust);
                m.tri(tie, tie + u * sign * 0.075, tail, SEA, 0.69);
                m.tri(
                    tie + f * 0.087,
                    tie + u * sign * 0.126 + v * 0.14,
                    tie - v * 0.067 + u * sign * 0.118,
                    trim,
                    0.69,
                );
            }
        } else {
            let bun = face + v * 0.229 - f * 0.073;
            bead(m, bun, u * 0.121, v * 0.098, f * 0.117, HAIR);
            let pin = bun + u * 0.193 + v * 0.047;
            cord(m, bun - u * 0.116, pin, 0.013, GOLD);
            let bead = pin - y * 0.123 - z * gust * 0.117 + u * turn * 0.034;
            m.tri(pin, pin + u * 0.041, bead, GINGER, 0.64);
            m.tri(
                bead - u * 0.026,
                bead + u * 0.026,
                bead - y * 0.069,
                SEA,
                0.73,
            );
        }
    }
}

// A single sewn outline through the shoulder, hanging elbow and cuff.
// The elbow points down as the hand rises. A gust lifts its loose edge.
fn sleeve(m: &mut Mesh, joints: [Vec3; 3], out: Vec3, gust: Vec3, color: u32, trim: u32) {
    let [shoulder, elbow, wrist] = joints;
    let forearm = (wrist - elbow).normalize();
    let across = out.cross(forearm).normalize();
    let inside = across.cross(out);
    let thumb = across.cross(forearm);
    let bend = (inside + thumb).normalize();
    let profile = |point, axis: Vec3, r: f32| {
        [
            point + axis * r,
            point + across * r,
            point - axis * r,
            point - across * r,
        ]
    };
    let seam = profile(shoulder, inside, 0.138);
    let mut fold_at_elbow = profile(elbow, bend, 0.147);
    fold_at_elbow[2] -= Vec3::Y * 0.184 + gust * 0.126;
    let edge = profile(wrist - forearm * 0.081, thumb, 0.134);
    let cuff = profile(wrist, thumb, 0.109);
    fold(m, &seam, &fold_at_elbow, color, 0.29);
    fold(m, &fold_at_elbow, &edge, color, 0.32);
    fold(m, &edge, &cuff, trim, 0.52);
    for i in 0..4 {
        m.tri(
            cuff[i],
            cuff[(i + 1) % 4],
            wrist + forearm * 0.099,
            WARM,
            0.27,
        );
    }
}

fn parasol(m: &mut Mesh, hand: Vec3, x: Vec3, z: Vec3, turn: f32, gust: f32, wave: f32) {
    // The bearer tips the canopy toward the smaller partner. A passing
    // wing turns the rim up and tugs the two silk streamers out behind it.
    let pole = (Vec3::Y + x * (0.18 * turn + 0.063 * wave) - z * (0.21 + 0.26 * gust)).normalize();
    let peak = hand + pole * 0.914;
    let u = pole.cross(z).normalize();
    let v = pole.cross(u);
    cord(m, hand - pole * 0.139, peak + pole * 0.078, 0.024, OAK);
    let rim = |j: i32| {
        let (s, c) = (j as f32 * TAU / 12.).sin_cos();
        peak + (u * c + v * s) * 0.621 - pole * 0.243
    };
    for j in 0..12 {
        let a = rim(j);
        let b = rim(j + 1);
        let col = if j % 2 == 0 { CLAY } else { 0xe89361 };
        m.tri(peak, a, b, col, 0.48);
        m.quad(a, b, b - pole * 0.037, a - pole * 0.037, GOLD, 0.47);
        if j % 6 == 0 {
            let knot = a - pole * 0.062;
            m.tri(
                a,
                b.lerp(a, 0.78),
                knot - Vec3::Y * 0.17 - z * (0.199 * gust + 0.043 * wave),
                POPPY,
                0.58,
            );
        }
    }
}

fn pinwheel(m: &mut Mesh, hand: Vec3, x: Vec3, z: Vec3, t: f32, gust: f32, lift: f32) {
    let hub = hand + Vec3::Y * 0.35 + z * 0.079;
    cord(m, hand, hub, 0.017, OAK);
    let phase = 2.4 * t + 0.34 * lift + 1.58 * gust;
    for j in 0..4 {
        let (s, c) = (phase + j as f32 * PI * 0.5).sin_cos();
        let dir = x * c + Vec3::Y * s;
        let across = Vec3::Y * c - x * s;
        let point = hub + dir * 0.228;
        let fold = hub + dir * 0.123 + across * 0.083 + z * 0.057;
        m.tri(hub, point, fold, if j % 2 == 0 { POPPY } else { SEA }, 0.82);
        m.tri(
            point,
            point + across * 0.122 - dir * 0.087,
            fold,
            PAPER,
            0.67,
        );
    }
    m.tube(hub - z * 0.023, hub + z * 0.06, 0.031, 0.038, 4, GOLD, 0.81);
}

fn lantern(m: &mut Mesh, hand: Vec3, x: Vec3, z: Vec3, lift: f32, gust: f32, wave: f32) {
    let pole = hand + Vec3::Y * 0.55 + x * 0.139 + z * 0.114;
    let tip = pole + z * 0.217;
    cord(m, hand - Vec3::Y * 0.122, pole, 0.02, OAK);
    cord(m, pole, tip, 0.018, GOLD);
    let down = (-Vec3::Y + x * (0.259 * wave) - z * (gust * 0.657)).normalize();
    let start = tip + down * 0.105;
    let end = tip + down * 0.383;
    cord(m, tip, start, 0.013, GOLD);
    m.band(
        start,
        end,
        0.143,
        0.124,
        6,
        GINGER,
        1.35 + 1.01 * lift,
        b"*",
    );
    m.tri(
        end - x * 0.04,
        end + x * 0.04,
        end + down * 0.172,
        CLAY,
        0.48,
    );
}

fn fan(m: &mut Mesh, hand: Vec3, x: Vec3, z: Vec3, exchange: f32, lift: f32, gust: f32) {
    let spread = 0.351 + 0.613 * exchange + 0.557 * lift;
    let pleat = |i: i32| {
        let (s, c) = (spread * (i as f32 * 0.25 - 1.) + 0.253 - gust * 0.647).sin_cos();
        let fold = if i % 2 == 0 { 0.047 } else { 0.007 };
        (x * s + Vec3::Y * c) * 0.387 + z * fold
    };
    for j in 0..8 {
        let a = pleat(j);
        let b = pleat(j + 1);
        let ink = if j % 2 == 0 { LEMON } else { POPPY };
        m.tri(hand, hand + a, hand + b, ink, 0.52);
        m.quad(
            hand + a,
            hand + b,
            hand + b * 1.12,
            hand + a * 1.12,
            MULBERRY,
            0.35,
        );
    }
}

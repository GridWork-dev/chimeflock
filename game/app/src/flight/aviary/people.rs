//! Small performances on the approach to the square. Each gesture goes
//! through the same planted foot, shoulder and wrist as its hanging bell.
use super::*;
use crate::flight::pageant::{Cut, Guest, Part};

mod audience;
mod faces;
pub(super) use audience::crowd;
pub(in crate::flight) use audience::forward;
use faces::Hair;

const SKIN: u32 = 0xda9065;
const WARM: u32 = 0xffce8e;
const HAIR: u32 = 0x20192f;
const LILAC: u32 = 0x9967a9;
const TEA: u32 = 0x39665d;

// An eye glint or hair tie only spans a few pixels up close. Keep a single
// ring of facets here instead of allocating a sphere for every bead.
fn bead(m: &mut Mesh, center: Vec3, x: Vec3, y: Vec3, z: Vec3, ink: u32) {
    let ring = [center + x, center + z, center - x, center - z];
    for i in 0..4 {
        let a = ring[i];
        let b = ring[(i + 1) % 4];
        m.tri(a, center + y, b, ink, 0.28);
        m.tri(b, center - y, a, ink, 0.28);
    }
}

#[derive(Clone, Copy)]
struct Figure {
    feet: Vec3,
    yaw: f32,
    scale: f32,
    /// How far the head lifts towards the Saint in the air, in radians.
    tilt: f32,
    /// The pitch of this frame itself. Only a lifted head has one.
    pitch: f32,
    cut: Cut,
}

pub(super) fn nearness(center: Vec3, mask: Vec3, reach: f32) -> f32 {
    let d = ((reach - center.distance(mask)) / (reach - 0.64)).clamp(0., 1.);
    d * d * (3. - 2. * d)
}

impl Figure {
    const fn new(feet: Vec3, yaw: f32, scale: f32) -> Self {
        Self {
            feet,
            yaw,
            scale,
            tilt: 0.,
            pitch: 0.,
            cut: Cut::Fine,
        }
    }

    /// The same person in the gathered square, watching from further away.
    fn gathered(guest: &Guest, scale: f32) -> Self {
        Self {
            tilt: guest.tilt(1.57 * scale) - 0.55 * guest.part.bow,
            cut: Cut::Broad,
            ..Self::new(guest.feet, guest.yaw, scale)
        }
    }

    fn glance(self, mask: Vec3) -> f32 {
        let head = self.at(Vec3::Y * 1.57);
        let local = Quat::from_rotation_y(-self.yaw) * (mask - head);
        let reach = if self.cut.fine() { 8.2 } else { 60. };
        local.x.atan2(local.z.max(0.79)).clamp(-0.9, 0.9) * nearness(head, mask, reach)
    }

    /// Spread the leading and following footfalls around the moving hip.
    /// The feet come together again once the flock is clear.
    fn sidestep(mut self, mask: Vec3, delta: Vec3) -> (Self, Vec3) {
        let u = nearness(self.feet + Vec3::Y, mask, 4.);
        self.feet += delta * u;
        let local = Quat::from_rotation_y(-self.yaw) * delta / self.scale;
        let stance = 0.17 * (u * PI).sin() * local.x.clamp(-1., 1.);
        (self, local * stance)
    }

    fn at(self, p: Vec3) -> Vec3 {
        let turn = Quat::from_rotation_y(self.yaw);
        if self.pitch == 0. {
            return self.feet + turn * p * self.scale;
        }
        self.feet + turn * Quat::from_rotation_x(-self.pitch) * p * self.scale
    }

    fn stitch(self, m: &mut Mesh, a: Vec3, b: Vec3, width: f32, ink: u32) {
        cord(m, self.at(a), self.at(b), width * self.scale, ink);
    }

    // Return the grip so embroidery and paper bells stay in the closed hand.
    fn sleeve(self, m: &mut Mesh, joints: [Vec3; 3], cloth: u32, trim: u32) -> Vec3 {
        let [a, b, c] = joints.map(|p| self.at(p));
        let length = self.scale;
        self.cut
            .tube(m, a, b, 0.122 * length, 0.154 * length, 8, cloth, 0.11);
        self.cut
            .tube(m, b, c, 0.151 * length, 0.193 * length, 8, cloth, 0.27);
        m.band(
            b.lerp(c, 0.62),
            b.lerp(c, 0.79),
            0.185 * length,
            0.19 * length,
            if self.cut.fine() { 8 } else { 5 },
            trim,
            0.75,
            b"v",
        );
        let direction = (c - b).normalize_or(Vec3::Y);
        // Lift the lining clear of the cap so the two faces never flicker.
        self.cut.tube(
            m,
            c + direction * 0.012 * length,
            c.lerp(b, 0.112),
            0.18 * length,
            0.162 * length,
            8,
            NIGHT,
            0.26,
        );
        let palm = c + direction * 0.077 * length;
        if self.cut.fine() {
            m.tube(c, palm, 0.046 * length, 0.053 * length, 5, SKIN, 0.17);
        }
        self.cut.oval(
            m,
            palm,
            vec3(0.066, 0.069, 0.065) * length,
            7,
            4,
            SKIN,
            0.32,
        );
        let lower = b.lerp(c, 0.47) - Vec3::Y * 0.356 * length;
        let pose = Quat::from_rotation_y(self.yaw);
        let x = pose * Vec3::X * 0.084 * length;
        let z = pose * Vec3::Z * 0.098 * length;
        let inward = x * -joints[2].x.signum();
        let grip = palm + inward * 0.15 + z * 0.44;
        for i in (-1..=1).filter(|_| self.cut.fine()) {
            let knuckle = grip + Vec3::Y * (i as f32 * 0.033 * length);
            bead(
                m,
                knuckle,
                x * 0.73,
                Vec3::Y * 0.024 * length,
                z * 0.32,
                WARM,
            );
        }
        let thumb = palm + inward * 0.54 + Vec3::Y * 0.042 * length + z * 0.28;
        if self.cut.fine() {
            m.oval(thumb, vec3(0.03, 0.039, 0.032) * length, 5, 3, WARM, 0.26);
        }
        m.quad(b - x, lower - x, lower + x, b + x, cloth, 0.17);
        m.quad(c - x, lower - x, lower + x, c + x, cloth, 0.22);
        for side in [-1., 1.] {
            m.tri(
                b + x * side,
                lower + x * side - z * 0.13,
                c + x * side,
                cloth,
                0.22,
            );
        }
        grip
    }

    fn coat(self, m: &mut Mesh, waist: Vec3, chest: Vec3, cloth: u32, trim: u32) {
        let a = self.at(waist);
        let b = self.at(chest);
        self.cut.tube(
            m,
            a,
            b,
            0.205 * self.scale,
            0.239 * self.scale,
            9,
            cloth,
            0.18,
        );
        self.cut.tube(
            m,
            b,
            b + Vec3::Y * (0.14 * self.scale),
            0.144 * self.scale,
            0.104 * self.scale,
            8,
            SKIN,
            0.19,
        );
        for s in [-1., 1.] {
            let shoulder = chest + vec3(0.17 * s, 0.036, 0.163);
            let hem = waist + vec3(-0.09 * s, 0.086, 0.205);
            let center = chest.lerp(waist, 0.55) + vec3(0., 0., 0.243 + s * 0.016);
            self.stitch(m, shoulder, center, 0.033, trim);
            self.stitch(m, center, hem, 0.029, trim);
        }
        self.cut.tube(
            m,
            a - Vec3::Y * 0.066 * self.scale,
            a + Vec3::Y * 0.078 * self.scale,
            0.226 * self.scale,
            0.218 * self.scale,
            9,
            CLAY,
            0.28,
        );
        self.cut.tube(
            m,
            a,
            a + Vec3::Y * (0.025 * self.scale),
            0.228 * self.scale,
            0.222 * self.scale,
            9,
            GOLD,
            0.52,
        );
    }
}

pub(super) fn tailor(m: &mut Mesh, t: f32, called: f32, visitor: Visitor<'_>) {
    let home = Figure::new(vec3(-2.9, 0., 17.), 0.58, 1.023);
    sew(
        m,
        t,
        called,
        home,
        vec3(-0.49, 0., -1.07),
        Part::default(),
        visitor,
    );
}

/// The tailor has brought the sleeve along and stitches on in the square.
pub(super) fn seamstress(m: &mut Mesh, guest: &Guest, visitor: Visitor<'_>) {
    let maker = Figure::gathered(guest, 1.023);
    let aside = Quat::from_rotation_y(guest.yaw) * vec3(0., 0., -1.18);
    sew(m, guest.t, 1., maker, aside, guest.part, visitor);
}

fn sew(
    m: &mut Mesh,
    t: f32,
    called: f32,
    maker: Figure,
    aside: Vec3,
    part: Part,
    visitor: Visitor<'_>,
) {
    let mask = visitor.mask;
    m.material = Material::Silk;
    let cut = maker.cut;
    let (maker, step) = maker.sidestep(mask, aside);
    let at = |x, y, z| maker.at(vec3(x, y, z));
    let gust = visitor.wake.pressure(at(0., 1.21, 0.47), 2.4);
    let wave = (t * 3.4).sin();
    let breath = 0.017 * (1.74 * t).sin();
    let point = 1. - called;
    let hip = vec3(0., 0.95, -0.045);
    let chest = vec3(0.021 * point, 1.375 + breath, 0.047 - gust * 0.045);
    let upright = chest;
    let chest = part.carry(hip, upright);
    maker.coat(m, hip, chest, TEA, PAPER);
    let collar = maker.at(chest);
    cut.tube(
        m,
        collar,
        collar + Vec3::Y * 0.08,
        0.192,
        0.162,
        10,
        INDIGO,
        0.25,
    );
    m.band(
        collar + Vec3::Y * 0.061,
        collar + Vec3::Y * 0.092,
        0.179,
        0.157,
        10,
        LILAC,
        0.53,
        b"v",
    );
    let brooch = maker.at(chest + vec3(0., 0.042, 0.195));
    bead(
        m,
        brooch,
        Vec3::X * 0.058,
        Vec3::Y * 0.083,
        Vec3::Z * 0.053,
        SEA,
    );
    for s in [-1., 1.] {
        let sole = part.sole(s);
        cut.oval(
            m,
            maker.at(vec3(s * 0.13, 0.073, 0.053) + step * s + sole * vec3(0., 0.55, 0.9)),
            vec3(0.1, 0.073, 0.19),
            8,
            5,
            HAIR,
            0.,
        );
    }
    // Split bell skirt with a front fold. The hem arcs away from the stool.
    let step = if cut.fine() { 1 } else { 2 };
    for i in (0..18).step_by(step) {
        let next = i + step as i32;
        let seam = |i: i32, v: f32| {
            let angle = i as f32 * TAU / 18.;
            let r = 0.211 + (0.182 + 0.021 * (angle * 5.).cos()) * v;
            at(r * angle.sin(), 0.959 - v * 0.821, r * angle.cos() - 0.045)
        };
        let a = seam(i, 0.);
        let b = seam(next, 0.);
        let c = seam(next, 0.89);
        let d = seam(i, 0.89);
        let col = if i % 3 == 0 { INDIGO } else { TEA };
        m.quad(a, b, c, d, col, 0.14);
        m.letter(
            [seam(i, 1.), seam(next, 1.), c, d],
            LILAC,
            0.32,
            b'v',
            [0, 255],
        );
        cord(m, c, d, 0.011, GOLD);
    }

    let head = chest + part.bend(vec3(0., 0.239, 0.016));
    maker.head(
        m,
        head,
        0.2 * (t * 1.4).cos() - 0.07 + maker.glance(mask),
        Hair::Pins,
        t,
        gust,
    );
    // Hold an open sleeve in the left hand and draw a thread with the right.
    let up = 0.56 + 0.08 * wave + point * 0.11 + 0.11 * gust + 0.3 * part.lift;
    let bowed = chest - upright;
    let reach = bowed + vec3(0., 0.38 * part.lift, 0.);
    let left = vec3(-0.269, 1.14 + breath + 0.071 * gust, 0.436) + reach;
    let right = vec3(0.29 + up * 0.486, 0.876 + up, 0.32) + reach;
    let [grasp, needle] = [
        (-1., vec3(-0.377, 1.098, 0.074), left),
        (1., vec3(0.409, 1.132 + up * 0.159, 0.18), right),
    ]
    .map(|(side, elbow, end)| {
        let elbow = elbow + bowed;
        maker.sleeve(m, [chest + Vec3::X * 0.182 * side, elbow, end], TEA, LEMON)
    });
    let pose = Quat::from_rotation_y(maker.yaw);
    // A pinned edge, a fluttering loose edge and one embroidered bird.
    // Both the thread and the motif stay registered to the moving silk.
    let cloth = |u: f32, v: f32| {
        let ripple = (t * 3.3 - u * 5.3 - v * 2.6).sin();
        let lift = v * v * gust;
        grasp
            + pose
                * vec3(
                    0.412 * u + v * (0.048 + 0.046 * ripple),
                    0.017 * (u * PI).sin() - v * (0.53 - u * 0.129) + 0.157 * lift,
                    -0.032 * u + v * (0.052 + 0.048 * ripple) - 0.263 * lift,
                )
                * maker.scale
    };
    for i in 0..8 {
        let u = i as f32 / 8.;
        let end = u + 0.125;
        for v in [0., 0.5] {
            let ink = if i % 2 == 0 { LILAC } else { MULBERRY };
            m.quad(
                cloth(u, v),
                cloth(u, v + 0.5),
                cloth(end, v + 0.5),
                cloth(end, v),
                ink,
                0.29,
            );
        }
        cord(m, cloth(u, 1.), cloth(end, 1.), 0.013, GOLD);
    }
    let front = pose * Vec3::Z;
    let stitch = |u, v| cloth(u, v) + front * 0.023;
    let knot = stitch(0.54, 0.39);
    for (x, y) in [(0.135, 0.254), (0.87, 0.145)] {
        let ridge = stitch(x * 0.53 + 0.25, y + 0.045);
        m.tri(knot, ridge, stitch(x, y), PAPER, 0.73);
        m.tri(knot, ridge, stitch(x, y + 0.165), GOLD, 0.65);
    }
    m.tri(knot, stitch(0.352, 0.652), stitch(0.545, 0.54), PAPER, 0.65);
    let tip = needle + pose * vec3(0.071, 0.166, 0.043);
    cord(m, needle, tip, 0.012, PAPER);
    let thread = |k: i32| {
        let a = k as f32 / 10.;
        let bow = Vec3::Y * (0.176 - 0.065 * wave) + front * (0.12 * gust - 0.055);
        knot.lerp(tip, a) - bow * (a * PI).sin()
    };
    for j in (0..10).step_by(step) {
        cord(m, thread(j), thread(j + step as i32), 0.008, LEMON);
    }
}

/// What the sleeves say besides the two steps themselves.
#[derive(Clone, Copy)]
struct Sleeves {
    /// The side that dips and opens.
    lead: f32,
    /// Both sleeves open together for the closing dance.
    both: bool,
    /// Wings from a return visit.
    winged: bool,
    /// A glance across to the other sleeve for the count-in.
    cue: f32,
    /// The bells shaking in the low point of the step.
    shake: f32,
}

/// The two landings at 0.39 and 0.75 seconds of a quiet bar. Each foot comes
/// back separately so the planted sole never slides.
pub(in crate::flight) fn count_in(t: f32) -> (Part, f32, f32) {
    let phase = t.rem_euclid(3.6);
    let step = |start: f32| {
        let u = ((phase - start) / 0.32).clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let part = Part {
        soles: [step(0.07) - step(2.48), step(0.43) - step(2.86)],
        dip: step(0.69) * (1. - step(2.01)),
        lift: step(1.06) * (1. - step(1.91)),
        recoil: step(2.1) * (1. - step(2.85)),
        bow: 0.,
    };
    // Look across to the other sleeve for the count-in, then face the lane.
    (part, step(2.37) - step(3.04), (phase * 21.).sin())
}

fn child(
    m: &mut Mesh,
    figure: Figure,
    visitor: Visitor<'_>,
    t: f32,
    wins: u16,
    cloth: u32,
    hair: Hair,
) {
    let (part, cue, shake) = count_in(t);
    let sleeves = Sleeves {
        // On a return visit, the children's sleeves predict the rematch lead.
        lead: if wins.is_multiple_of(2) { 1. } else { -1. },
        both: false,
        winged: wins > 0,
        cue,
        shake,
    };
    dancer(m, figure, visitor, t, part, sleeves, (cloth, hair));
}

fn dancer(
    m: &mut Mesh,
    figure: Figure,
    visitor: Visitor<'_>,
    t: f32,
    part: Part,
    sleeves: Sleeves,
    (cloth, hair): (u32, Hair),
) {
    let mask = visitor.mask;
    let Sleeves { lead, cue, .. } = sleeves;
    let changed = sleeves.winged;
    let cut = figure.cut;
    // Step towards the stalls unless approached from that side.
    let side = figure.feet.x.signum();
    let turn = ((mask.x - figure.feet.x) * side * 0.34 + 0.035).clamp(0., 1.) * PI;
    let (figure, spread_feet) =
        figure.sidestep(mask, vec3(side * turn.cos(), 0., -turn.sin()) * 1.39);
    let gust = visitor.wake.pressure(figure.at(Vec3::Y * 1.45), 2.29);
    let Part {
        soles: [first, second],
        dip: lower,
        lift: release,
        recoil,
        ..
    } = part;
    let stride = (first + second) * 0.135;
    let rocks = (first * PI).sin() - (second * PI).sin();
    let hips = vec3(rocks * 0.091, 0.89 - 0.09 * lower, stride);
    let chest = hips
        + vec3(
            lead * 0.09 * lower,
            0.41 - 0.096 * lower,
            0.12 * lower - 0.083 * gust,
        );
    let chest = part.carry(hips, chest);
    let listen = 1. - nearness(figure.at(chest), mask, 5.);
    figure.coat(m, hips, chest, cloth, LEMON);
    figure.head(
        m,
        chest + part.bend(vec3(0., 0.268, 0.024 + 0.072 * lower)),
        -lead * 0.21 + 0.15 * rocks + figure.glance(mask) - side * 0.54 * cue * listen,
        hair,
        t,
        gust,
    );
    let p = |v| figure.at(v);
    let size = figure.scale;
    for side in [-1., 1.] {
        let k = if side < 0. { first } else { second };
        let foot =
            vec3(side * 0.198, (k * PI).sin() * 0.218 + 0.076, k * 0.27) + spread_feet * side;
        let knee = foot.lerp(hips, 0.48) + vec3(side * 0.129, 0., 0.07 + 0.11 * lower);
        cut.oval(
            m,
            p(foot + Vec3::Z * 0.048),
            vec3(0.12, 0.076, 0.158) * size,
            7,
            4,
            NIGHT,
            0.13,
        );
        cut.tube(
            m,
            p(foot),
            p(knee),
            0.102 * size,
            0.147 * size,
            6,
            INDIGO,
            0.21,
        );
        cut.tube(
            m,
            p(knee),
            p(hips + Vec3::X * 0.114 * side),
            0.168 * size,
            0.153 * size,
            6,
            INDIGO,
            0.2,
        );
        cut.tube(
            m,
            p(foot),
            p(foot.lerp(knee, 0.36)),
            0.119 * size,
            0.134 * size,
            6,
            PAPER,
            0.49,
        );

        // The child at the back catches up with the slower wing. Keep
        // both front sleeves on the lead side of the next encounter.
        let answer = if hair == Hair::Braids {
            visitor.reply.sleeve
        } else {
            0.
        };
        let raised = if side == lead || sleeves.both {
            release.max(answer)
        } else {
            0.
        };
        let spread = if changed { 0.25 + 0.42 * release } else { 0. };
        let lift = if changed {
            0.2 * release + 0.163 * sleeves.shake * lower + answer * 0.28
        } else {
            0.
        };
        let a = chest + vec3(side * 0.209, -0.149 * lower * side * lead, 0.);
        let b = chest
            + vec3(
                side * (0.422 + spread * 0.21),
                -0.259 + lift + raised * 0.332,
                0.08,
            );
        let c = chest
            + vec3(
                side * (0.52 + spread * 0.47 + raised * 0.217),
                -0.078 + lift + raised * 0.395 + 0.21 * recoil + 0.172 * gust,
                0.32,
            );
        let hand = figure.sleeve(m, [a, b, c], cloth, LEMON);
        // A folded paper bell hangs from each cuff, swinging wide on the
        // same side that dipped. On the second visit the sleeves grow wings.
        let toward = Quat::from_rotation_y(figure.yaw)
            * vec3(
                side * (raised * 0.52 - 0.066 + 0.277 * gust),
                -1.,
                0.239 * (t * 7.).sin() - gust * 0.91,
            )
            .normalize();
        let center = hand + toward * (0.234 * size);
        cord(m, hand, center, 0.016, TIMBER);
        cut.tube(
            m,
            center,
            center + toward * size * 0.201,
            0.067 * size,
            0.132 * size,
            7,
            GINGER,
            0.87,
        );
        cut.tube(
            m,
            center + toward * size * 0.179,
            center + toward * size * 0.214,
            0.147 * size,
            0.15 * size,
            7,
            LEMON,
            1.35,
        );
        let drop = center + toward * size * 0.263;
        let r = 0.046 * size;
        bead(m, drop, Vec3::X * r, Vec3::Y * r * 1.28, Vec3::Z * r, CLAY);
        if changed {
            for j in 0..4 {
                let f = j as f32 * 0.24;
                let edge = vec3(side * (0.141 + f * 0.22), -0.392 + f * 0.17 + lift, 0.);
                let fold = b.lerp(c, f);
                let tip = fold + edge;
                m.tri(
                    p(fold),
                    p(b.lerp(c, f + 0.24)),
                    p(tip),
                    if j % 2 == 0 { SEA } else { LEMON },
                    0.71,
                );
                let wing = vec3(
                    side * 0.162,
                    release * 0.24 - 0.098 + 0.164 * gust,
                    0.121 + 0.104 * gust,
                );
                m.tri(p(fold), p(tip), p(tip + wing), PAPER, 0.83);
                m.tri(
                    p(fold),
                    p(tip),
                    p(tip + wing * vec3(-1., 1., -1.)),
                    SEA,
                    0.62,
                );
            }
        }
    }
}

pub(super) fn children(m: &mut Mesh, t: f32, wins: u16, visitor: Visitor<'_>) {
    m.material = Material::Silk;
    for ((feet, yaw, offset), (scale, color, hair)) in [
        (super::CHILDREN[0], 0.28, 0.),
        (super::CHILDREN[1], -0.27, -0.11),
        (vec3(-4.56, 0., 15.64), 0.41, -0.18),
        (vec3(4.13, 0., 16.9), -0.43, -0.32),
    ]
    .into_iter()
    .zip(TROUPE)
    {
        let actor = Figure::new(feet, yaw, scale);
        child(m, actor, visitor, t + offset, wins, color, hair);
    }
}

/// Cloth, hair and size of the four children in [`super::CHILDREN`] order.
const TROUPE: [(f32, u32, Hair); 4] = [
    (0.741, 0xca5831, Hair::Knots),
    (0.68, JADE, Hair::Plumes),
    (0.593, LILAC, Hair::Horns),
    (0.568, 0xac7330, Hair::Braids),
];

/// One of the four, dancing wherever the square has put them. `rehearsal`
/// is how much of their own street practice is left, for the bells' shake.
pub(super) fn troupe(
    m: &mut Mesh,
    who: usize,
    guest: &Guest,
    rehearsal: f32,
    visitor: Visitor<'_>,
) {
    let (scale, cloth, hair) = TROUPE[who % TROUPE.len()];
    m.material = Material::Silk;
    let (_, cue, shake) = count_in(guest.t);
    let sleeves = Sleeves {
        lead: 1.,
        both: true,
        winged: true,
        cue: cue * rehearsal,
        shake,
    };
    let actor = Figure::gathered(guest, scale);
    dancer(
        m,
        actor,
        visitor,
        guest.t,
        guest.part,
        sleeves,
        (cloth, hair),
    );
}

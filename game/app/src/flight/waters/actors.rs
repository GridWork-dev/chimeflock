//! The child and the ferryman hold the things they are watching. The paper,
//! pole and ticket follow the same wrists through the reach and release.
use super::*;
use crate::flight::pageant::{Cut, Guest, Part};

const SKIN: u32 = 0xe49a68;
const CHEEK: u32 = 0xffb981;

struct Player {
    feet: Vec3,
    turn: Quat,
    scale: f32,
    stride: f32,
    reach: f32,
    look: f32,
    child: bool,
    /// What the closing dance adds. Zero on the water.
    part: Part,
    /// How far the head lifts towards the Saint, in radians.
    tilt: f32,
    cut: Cut,
}

impl Player {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.feet + self.turn * vec3(x, y, z) * self.scale
    }

    fn draw(&self, m: &mut Mesh) -> [Vec3; 2] {
        let body = if self.child { FLAME } else { DEEP };
        let lining = if self.child { NIGHT } else { TEAL };
        let belt = if self.child { TEAL } else { RED };
        let sc = self.scale;
        let up = Vec3::Y * sc;
        let side = self.turn * Vec3::X * sc;
        let fwd = self.turn * Vec3::Z * sc;
        let leap = 0.104 * self.stride.abs();
        let part = self.part;
        let [first, second] = part.soles;
        let rock = 0.09 * ((first * PI).sin() - (second * PI).sin());
        let sink = 0.09 * part.dip;
        let hip = vec3(rock, 0.91 + leap - sink, 0.1 * (first + second));
        let ribs = vec3(
            1.4 * rock,
            1.33 + leap - 1.4 * sink,
            0.065 * self.reach + hip.z,
        );
        let ribs = part.carry(hip, ribs);
        let chest = self.at(ribs.x, ribs.y, ribs.z);
        let waist = self.at(hip.x, hip.y, hip.z);
        let bottom = self.at(0., if self.child { 0.57 } else { 0.29 }, -0.054);
        let mut hands = [Vec3::ZERO; 2];
        m.material = Material::Silk;
        for (index, d) in [-1., 1.].into_iter().enumerate() {
            let ankle = self.at(
                0.16 * d,
                0.065 + 0.177 * (-d * self.stride).max(0.),
                0.31 * d * self.stride,
            ) + self.turn * part.sole(d) * sc;
            self.cut.tube(
                m,
                ankle,
                waist + side * (0.117 * d),
                0.082 * sc,
                0.137 * sc,
                5,
                NIGHT,
                0.18,
            );
            m.oriented(
                ankle + fwd * 0.062,
                vec3(0.181, 0.121, 0.32) * sc,
                self.turn,
                INK,
                0.23,
            );
            let shoulder = chest + side * d * 0.19;
            let lift = if !self.child && d < 0. {
                0.51
            } else {
                self.reach
            } + if self.child || d > 0. {
                0.75 * part.lift
            } else {
                0.
            };
            let elbow = shoulder + side * (d * 0.149) - up * (0.34 - 0.19 * lift)
                + fwd * (0.095 + 0.16 * lift);
            let offer = !self.child && d > 0.;
            let hand = elbow
                + side * (d * if offer { 0.201 } else { 0.042 })
                + up * (0.58 * lift - if offer { 0.381 } else { 0.254 })
                + fwd * (0.31 - 0.18 * d * self.stride);
            let wrist = elbow.lerp(hand, 0.8);
            self.cut
                .tube(m, shoulder, elbow, 0.127 * sc, 0.15 * sc, 5, body, 0.27);
            self.cut
                .tube(m, elbow, wrist, 0.147 * sc, 0.186 * sc, 6, body, 0.31);
            m.band(
                elbow.lerp(wrist, 0.76),
                wrist,
                0.198 * sc,
                0.193 * sc,
                6,
                HONEY,
                0.69,
                b"vy",
            );
            let point = elbow.lerp(wrist, 0.65) - up * 0.36;
            m.tri(
                wrist - side * 0.13,
                point,
                elbow + side * 0.12,
                lining,
                0.36,
            );
            m.tri(wrist + side * 0.13, point, elbow - side * 0.12, body, 0.37);
            self.cut
                .tube(m, wrist, hand, 0.061 * sc, 0.085 * sc, 5, SKIN, 0.41);
            hands[index] = hand;
        }
        // Split flared coat, a contrasting lining, two crossing lapels.
        let hem = |i: usize| {
            let (s, c) = (TAU * i as f32 / 10.).sin_cos();
            let ray = side * s + fwd * c;
            let pleat = 0.04 * (i % 2) as f32;
            let v = bottom + ray * (0.341 - pleat) + up * (pleat + 0.113 * s * self.stride);
            (v, waist + ray * 0.209)
        };
        for i in 0..10 {
            let (a, c) = hem(i);
            let (b, d) = hem(i + 1);
            let x = a.lerp(c, 0.17);
            let y = b.lerp(d, 0.17);
            m.quad(a, b, y, x, lining, 0.31);
            m.letter([x, y, d, c], body, 0.28, b'!', [0, 255]);
        }
        self.cut
            .tube(m, waist, chest, 0.214 * sc, 0.25 * sc, 8, body, 0.32);
        self.cut.tube(
            m,
            waist - up * 0.068,
            waist + up * 0.087,
            0.257 * sc,
            0.244 * sc,
            8,
            belt,
            0.48,
        );
        self.cut.tube(
            m,
            chest,
            chest + up * 0.19,
            0.139 * sc,
            0.106 * sc,
            6,
            SKIN,
            0.28,
        );
        for d in [-1., 1.] {
            let a = chest + side * (0.154 * d) + fwd * 0.197;
            let b = waist - side * (0.1 * d) + up * 0.1 + fwd * 0.23;
            let band = side * 0.042;
            m.quad(a - band, a + band, b + band, b - band, IVORY, 0.62);
        }
        let buckle = waist + fwd * 0.246;
        diamond(m, buckle, side * 0.075, up * 0.121, YELLOW, 0.91);
        let neck = if part.bow == 0. {
            up * 0.287
        } else {
            self.turn * part.bend(up * 0.287)
        };
        self.face(m, chest + neck);
        hands
    }

    fn face(&self, m: &mut Mesh, head: Vec3) {
        let sc = self.scale * if self.child { 1.19 } else { 1. };
        let gaze = self.turn * Quat::from_rotation_y(self.look);
        let (gaze, up) = if self.tilt == 0. {
            (gaze, Vec3::Y * sc)
        } else {
            let gaze = gaze * Quat::from_rotation_x(-self.tilt);
            (gaze, gaze * Vec3::Y * sc)
        };
        let side = gaze * Vec3::X * sc;
        let fwd = gaze * Vec3::Z * sc;
        m.material = Material::Porcelain;
        self.cut
            .oval(m, head, vec3(0.201, 0.239, 0.203) * sc, 8, 5, CHEEK, 0.36);
        self.cut.oval(
            m,
            head + up * 0.108 - fwd * 0.063,
            vec3(0.219, 0.194, 0.197) * sc,
            8,
            4,
            INK,
            0.1,
        );
        for s in [-1., 1.] {
            let a = head + side * s * 0.077 + fwd * 0.19;
            diamond(m, a, side * 0.026, up * 0.044, INK, 0.09);
            cord(
                m,
                a + up * 0.065 - side * 0.031,
                a + up * 0.069 + side * 0.035,
                0.013 * sc,
                INK,
                0.15,
            );
            diamond(
                m,
                a - up * 0.063 + side * (0.032 * s) - fwd * 0.016,
                side * 0.037,
                up * 0.016,
                RED,
                0.53,
            );
            if self.child {
                let bun = head + up * 0.205 + side * (s * 0.205) - fwd * 0.091;
                self.cut
                    .oval(m, bun, Vec3::splat(0.11 * sc), 6, 4, INK, 0.19);
                let bead = bun + fwd * 0.1;
                diamond(m, bead, side * 0.088, up * 0.079, YELLOW, 0.91);
                m.tri(
                    bead,
                    bead + side * (s * 0.047),
                    bead + side * (s * 0.057) - up * 0.277,
                    RED,
                    0.78,
                );
            }
        }
        if !self.child {
            // Wide straw brim, dyed edge, a loose red chin tie.
            let brim = head + up * 0.19;
            m.material = Material::Silk;
            self.cut.tube(
                m,
                brim - up * 0.045,
                brim,
                0.475 * sc,
                0.482 * sc,
                12,
                MULBERRY,
                0.47,
            );
            m.band(
                brim,
                brim + up * 0.285,
                0.484 * sc,
                0.075 * sc,
                12,
                YELLOW,
                0.41,
                b"/||",
            );
            for s in [-1., 1.] {
                cord(
                    m,
                    brim + side * (s * 0.239),
                    head - up * 0.237 + fwd * 0.172,
                    0.012 * sc,
                    RED,
                    0.82,
                );
            }
            m.tri(
                head - up * 0.211 + fwd * 0.201,
                head - up * 0.218 + fwd * 0.204 + side * 0.065,
                head - up * 0.568 + fwd * 0.314 + side * 0.159,
                RED,
                0.85,
            );
        }
    }
}

pub(super) fn ferryman(m: &mut Mesh, at: Vec3, p: Pose, ticket: bool) {
    let toward = FERRY - at;
    let turn = Quat::from_rotation_y(toward.x.atan2(-1.27));
    let guest = turn.conjugate() * (p.center() - at);
    let near = ease((10. - guest.length()) * 0.158);
    let breathe = 0.045 * (p.time * 2.7).sin();
    let actor = Player {
        feet: at,
        turn,
        scale: 1.14,
        stride: 0.,
        reach: if ticket {
            0.27 + near * 0.26
        } else {
            0.68 + near * 0.34
        } + breathe,
        look: guest.x.atan2(guest.z.max(0.5)).clamp(-0.89, 0.89) * near,
        child: false,
        part: Part::default(),
        tilt: 0.,
        cut: Cut::Fine,
    };
    let [left, right] = actor.draw(m);
    let oar = vec3(0.45 + 0.057 * (1.2 * p.time).cos(), 1., -0.31);
    let blade = left - oar * 1.56;
    m.material = Material::Timber;
    cord(m, blade, left + oar * 2.1, 0.042, OCHRE, 0.53);
    m.tube(blade, blade - oar * 0.58, 0.058, 0.155, 5, OAK, 0.27);
    cord(m, left + oar * 1.92, left + oar * 2.14, 0.068, YELLOW, 0.93);
    if !ticket {
        quay::ticket(
            m,
            right + Vec3::Y * 0.187 + turn * Vec3::X * 0.18,
            turn * Vec3::X * 0.316,
            Vec3::Y * 0.21 + turn * Vec3::Z * breathe,
        );
    }
}

pub(super) fn child(m: &mut Mesh, n: &Journey, p: Pose, quiet: bool, tug: f32) {
    quay::walk(m, FISH.z, -8.47);
    let chase = n.waters.chase;
    let patched = n.progress.outing.fish && chase.is_none();
    let t = p.time;
    let away = chase.map_or(0., |v| ease((v - 0.19) / 1.02));
    let near = ease((10. - p.center().distance(FISH)) * 0.15);
    let run = if patched { near } else { away };
    let toward = FISH.with_y(0.063) - Vec3::X * 0.78;
    let feet = toward + Vec3::X * (4.9 * run);
    let reach = if patched {
        0.84 - 0.36 * tug
    } else if let Some(v) = chase {
        0.61 + 0.39 * ease((v - BREACH + 0.11) * 5.) - 0.37 * (PI * away).sin()
    } else {
        0.52 + 0.43 * (t * 3.1).sin()
    };
    let actor = Player {
        feet,
        turn: Quat::from_rotation_y(FRAC_PI_2 + 0.23),
        scale: 0.804,
        stride: (run * TAU * 3.).sin() * ease(run * 7.) * ease((1. - run) * 7.),
        reach,
        look: -0.23 + near * 0.14,
        child: true,
        part: Part::default(),
        tilt: 0.,
        cut: Cut::Fine,
    };
    let [a, b] = actor.draw(m);
    let grip = (a + b) * 0.5 + vec3(0.17, 0.095, 0.);
    let (fish, roll) = if let Some(v) = chase {
        let leap = ease(v / 0.71);
        let rise = ease((v - BREACH + 0.044) * 3.8);
        let air = (PI * leap).sin();
        let throw = grip.lerp(FISH.with_y(-0.61) + Vec3::X * 2.1, leap) + Vec3::Y * 1.28 * air;
        if v < 0.71 {
            (throw, air * 0.79 - leap * 1.2)
        } else {
            if !quiet && v < BREACH + 1.14 {
                let source = if v < BREACH { throw } else { FAR_BANK };
                ripples(
                    m,
                    source,
                    0.37 + 1.04 * (v - 0.71).rem_euclid(1.04),
                    MINT,
                    0.98,
                );
            }
            if rise == 0. {
                return;
            }
            (
                FAR_BANK + Vec3::Y * (0.082 * (t * 4.).sin() - 1.21 * (1. - rise)),
                (1. - rise) * 1.41 - 0.09,
            )
        }
    } else {
        // The paper catches a little air as the wrists pull down.
        (
            grip + Vec3::Y * 0.38 * tug,
            0.22 + 0.21 * (t * 3.1).sin() + 0.47 * tug,
        )
    };
    if patched {
        mended_line(m, [a, b], Quat::IDENTITY, fish, tug);
    }
    paper_fish(m, fish, roll, patched, t);
}

/// The same crossed blue and red strands as the child's sash at home.
/// `turn` carries the knot from the bank to wherever the child faces.
fn mended_line(m: &mut Mesh, [a, b]: [Vec3; 2], turn: Quat, fish: Vec3, tug: f32) {
    let tie = (a + b) * 0.5 + turn * Vec3::X * 0.075;
    for (hand, side, dye) in [(a, -1., 0x3a659d), (b, 1., FLAME)] {
        let mid = hand.lerp(tie, 0.56) - Vec3::Y * (0.11 - 0.09 * tug);
        cord(m, hand, mid, 0.023, dye, 0.83);
        cord(m, mid, tie, 0.023, dye, 0.83);
        let loop_at = tie + turn * vec3(0.01, -0.076, side * 0.093);
        diamond(
            m,
            loop_at,
            turn * Vec3::Z * 0.068,
            Vec3::Y * 0.072,
            dye,
            0.98,
        );
        cord(m, tie, loop_at, 0.021, dye, 1.23);
    }
    cord(m, tie, fish, 0.017, HONEY, 0.84 + tug);
}

fn gathered(who: &Guest, scale: f32, child: bool) -> Player {
    let turn = Quat::from_rotation_y(who.yaw);
    let local = turn.conjugate() * (who.mask - who.feet);
    Player {
        feet: who.feet,
        turn,
        scale,
        stride: who.stride,
        reach: 0.42 + 0.045 * (who.t * 2.7).sin(),
        look: local.x.atan2(local.z.max(0.5)).clamp(-0.89, 0.89),
        child,
        part: who.part,
        tilt: who.tilt(1.62 * scale) - 0.5 * who.part.bow,
        cut: Cut::Broad,
    }
}

/// The child has brought the mended fish and lets it climb on its line.
pub(in crate::flight) fn fish_flyer(m: &mut Mesh, who: &Guest) {
    let material = m.material;
    m.scenery(|m| {
        let hands = gathered(who, 0.804, true).draw(m);
        let turn = Quat::from_rotation_y(who.yaw - FRAC_PI_2);
        let lift = who.part.lift;
        let air = vec3(
            0.28 + 0.13 * (who.t * 1.3).sin(),
            0.74 + 0.66 * lift + 0.09 * (who.t * 2.2).sin(),
            0.16 * (who.t * 0.9).cos(),
        );
        let fish = (hands[0] + hands[1]) * 0.5 + turn * air;
        mended_line(m, hands, turn, fish, 0.4 * lift);
        // Fly it broadside to the ring so the patch and the tail both read.
        let start = m.vertices.len();
        let roll = 0.2 + 0.17 * (who.t * 3.1).sin() + 0.2 * lift;
        paper_fish(m, fish, roll, true, who.t);
        about(m, start, fish, Quat::from_rotation_y(who.yaw), 1.18);
    });
    m.material = material;
}

/// The ferryman has unhooked the boat's square lamp and carries it on the oar.
pub(in crate::flight) fn boatman(m: &mut Mesh, who: &Guest) {
    let material = m.material;
    m.scenery(|m| {
        let [left, _] = gathered(who, 1.14, false).draw(m);
        let turn = Quat::from_rotation_y(who.yaw);
        let lift = who.part.lift;
        let lean = 0.11 + 0.03 * (1.2 * who.t).cos() - 0.05 * lift + 0.16 * who.part.bow;
        let oar = turn * vec3(-lean * 0.4, 1., lean).normalize();
        let foot = left - oar * (left.y - who.feet.y - 0.03 - 0.3 * lift);
        let top = left + oar * (1.72 + 0.34 * lift);
        m.material = Material::Timber;
        cord(m, foot, top, 0.042, OCHRE, 0.53);
        Cut::Broad.tube(m, foot + oar * 0.62, foot, 0.058, 0.155, 5, OAK, 0.27);
        cord(m, top - oar * 0.2, top, 0.068, YELLOW, 0.93);
        let hook = top + turn * vec3(0., -0.02, 0.38);
        cord(m, top, hook, 0.03, YELLOW, 0.8);
        let sway = 0.05 * (who.t * 1.9).sin();
        let lamp = hook + turn * vec3(sway, -0.62, 0.);
        cord(m, hook, lamp + Vec3::Y * 0.4, 0.016, HONEY, 0.8);
        let start = m.vertices.len();
        quay::lamp_box(m, lamp, true, 1., Cut::Broad);
        about(m, start, lamp, turn, 0.46);
    });
    m.material = material;
}

/// Turn and scale what was drawn since `start` around one point, so a piece
/// built square to the quay can hang from a hand.
fn about(m: &mut Mesh, start: usize, center: Vec3, turn: Quat, scale: f32) {
    for v in &mut m.vertices[start..] {
        let p = Vec3::from_array(v.position) - center;
        v.position = (center + turn * p * scale).to_array();
        v.normal = (turn * Vec3::from_array(v.normal)).to_array();
    }
}

fn paper_fish(m: &mut Mesh, fish: Vec3, roll: f32, patched: bool, t: f32) {
    m.material = Material::Silk;
    let frame = Quat::from_rotation_z(roll);
    let point = |x, y, z| fish + frame * vec3(x, y, z);
    let nose = point(0.53, 0., 0.);
    let back = point(-0.37, 0., 0.);
    let tip = point(0.05, 0.31, 0.);
    let bend = 0.139 * (t * 5.1).sin();
    for s in [-1., 1.] {
        let side = point(0.012, -0.018, 0.16 * s);
        let bottom = point(0., -0.223, 0.);
        m.tri(nose, side, tip, IVORY, 1.);
        m.tri(side, tip, back, FLAME, 0.83);
        m.tri(
            side,
            bottom,
            back,
            if patched { TEAL } else { YELLOW },
            0.79,
        );
        m.tri(side, bottom, nose, HONEY, 0.83);
        m.tri(
            side,
            point(-0.241, 0.03, 0.09 * s),
            point(-0.26, -0.19, s * 0.31),
            RED,
            0.91,
        );
        let tail = point(-0.78, 0.33 * s, bend);
        m.tri(tail, back, point(-0.75, 0., bend), IVORY, 1.15);
        m.tri(
            tail,
            back,
            point(-0.74, 0.18 * s, bend + s * 0.12),
            FLAME,
            1.1,
        );
        diamond(
            m,
            point(0.25, 0.045, 0.094 * s),
            Vec3::X * 0.042,
            Vec3::Y * 0.049,
            INK,
            0.17,
        );
        if patched {
            for i in 0..3 {
                let p = point(-0.085 - 0.042 * i as f32, -0.044, s * 0.131);
                cord(m, p, p + vec3(0.047, -0.071, 0.), 0.012, HONEY, 1.);
            }
        }
    }
}

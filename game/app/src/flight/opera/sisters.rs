//! The sisters share a silhouette around the eyes and a different tool
//! in each hand. The stagehand still counts the pulls once she sits down.
use super::*;
use crate::flight::pageant::{Cut, Guest, Part};

const PAPER: u32 = 0xffe7be;
const SKIN: u32 = 0xe39e75;
const MOSS: u32 = 0x277779;
const JADE: u32 = 0x7bcec2;
const ROSE: u32 = 0xcd3252;
const INDIGO: u32 = 0x2e315f;

struct Sister {
    pivot: Vec3,
    turn: Quat,
    singer: bool,
    t: f32,
    seat: f32,
    promise: f32,
    finale: f32,
    close: f32,
    tap: f32,
    /// What the closing dance adds. Zero in the opera house.
    part: Part,
    /// How far the head lifts towards the Saint, in radians.
    tilt: f32,
    /// How far away she still turns to watch.
    reach: f32,
    cut: Cut,
}

impl Sister {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.pivot + self.turn * vec3(x, y, z)
    }

    /// A point of the body above the sash, which folds forward in a bow.
    fn upper(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.pivot + self.turn * self.part.bend(vec3(x, y, z))
    }

    fn head(&self, m: &mut Mesh, center: Vec3, mask: Vec3) {
        let offset = self.turn.inverse() * (mask - center);
        let look = offset.x.atan2(offset.z.max(0.71)).clamp(-0.82, 0.82)
            * ease((self.reach - offset.length()) / 6.);
        let turn = self.turn
            * Quat::from_rotation_y(look + 0.115 * (self.t * 0.88).sin())
            * Quat::from_rotation_x(
                -0.092 * self.promise + 0.052 * (self.t * 1.61).cos() - self.tilt,
            );
        let q = |x, y, z| center + turn * vec3(x, y, z);
        let up = turn * Vec3::Y;
        let x = turn * Vec3::X;
        let hair = if self.singer { INK } else { 0x231931 };
        let face = if self.singer { PAPER } else { SKIN };
        m.material = Material::Silk;
        self.cut.oval(
            m,
            q(0., 0., 0.),
            vec3(0.175, 0.202, 0.17),
            11,
            7,
            face,
            0.37,
        );
        self.cut.oval(
            m,
            q(0., 0.065, -0.059),
            vec3(0.203, 0.217, 0.18),
            10,
            6,
            hair,
            0.11,
        );
        self.cut.oval(
            m,
            q(0., 0.157, -0.014),
            vec3(0.19, 0.12, 0.185),
            10,
            5,
            hair,
            0.16,
        );
        self.cut.oval(
            m,
            q(0., 0.19, -0.17),
            vec3(0.155, 0.17, 0.163),
            9,
            5,
            hair,
            0.23,
        );
        self.cut.tube(
            m,
            q(-0.243, 0.24, -0.182),
            q(0.314, 0.265, -0.16),
            0.011,
            0.011,
            5,
            HONEY,
            0.81,
        );
        self.cut.oval(
            m,
            q(0.293, 0.264, -0.16),
            Vec3::splat(0.032),
            6,
            4,
            JADE,
            0.81,
        );
        let blink = ((self.t.rem_euclid(4.2) - 3.7).abs() * 10.).clamp(0.1, 1.);
        for s in [-1., 1.] {
            let high = q(s * 0.12, 0.08, 0.118);
            let low = q(s * 0.03, 0.065, 0.176);
            m.tri(low, high, low - up * 0.021, hair, 0.12);
            let eye = q(0.063 * s, 0.008, 0.162);
            let corner = q(0.151 * s, 0.046, 0.105);
            m.tri(
                eye - up * 0.007,
                corner,
                eye + up * 0.035,
                if self.singer { ROSE } else { hair },
                0.43,
            );
            self.cut
                .oval(m, eye, vec3(0.023, 0.027 * blink, 0.017), 6, 4, INK, 0.04);
            if self.cut.fine() {
                m.oval(
                    eye + turn * vec3(0., 0.014 * blink, 0.016),
                    Vec3::splat(0.008 * blink),
                    5,
                    3,
                    PAPER,
                    0.81,
                );
                m.oval(
                    q(s * 0.111, -0.034, 0.128),
                    vec3(0.023, 0.013, 0.013),
                    6,
                    3,
                    0xdc6857,
                    0.5,
                );
            }
            let ear = q(s * 0.172, -0.028, 0.);
            self.cut
                .oval(m, ear, vec3(0.036, 0.047, 0.023), 6, 4, SKIN, 0.22);
            let tail = ear + turn * vec3(s * 0.045, -0.15, 0.032 * (self.t * 2.3).cos());
            self.cut.tube(m, ear, tail, 0.009, 0.007, 4, BRASS, 0.81);
            self.cut.oval(
                m,
                tail,
                vec3(0.021, 0.055, 0.021),
                5,
                3,
                if self.singer { MINT } else { HONEY },
                1.11,
            );
            m.tri(
                q(s * 0.009, 0.178, 0.145),
                q(s * 0.16, 0.14, 0.097),
                q(s * 0.143, 0.049, 0.119),
                hair,
                0.2,
            );
            let cheek = q(0., -0.093, 0.155);
            m.tri(
                cheek,
                q(s * 0.054, -0.073, 0.147),
                cheek - up * 0.018,
                MULBERRY,
                0.58,
            );
            if self.singer {
                let pin = q(s * 0.21, 0.226, 0.026);
                let petals = if self.cut.fine() { 6 } else { 4 };
                for j in 0..petals {
                    let angle = TAU * j as f32 / petals as f32;
                    let tip = pin + (x * angle.cos() + up * angle.sin()) * 0.067;
                    self.cut.oval(m, tip, Vec3::splat(0.044), 5, 3, ROSE, 0.83);
                }
                self.cut.oval(
                    m,
                    pin + turn * Vec3::Z * 0.035,
                    Vec3::splat(0.046),
                    7,
                    4,
                    HONEY,
                    1.28,
                );
                let root = q(s * 0.193, 0.21, -0.05);
                let quill = |u: f32| {
                    root + turn
                        * vec3(
                            s * u * 0.61,
                            0.94 * u - 1.11 * u * u + u * 0.082 * (self.t * 2.91).sin(),
                            -u * 0.57,
                        )
                };
                let barbs = if self.cut.fine() { 10 } else { 5 };
                for i in 0..barbs {
                    let a = quill(i as f32 / barbs as f32);
                    let b = quill((i + 1) as f32 / barbs as f32);
                    let color = if i % 2 == 0 { INK } else { MOSS };
                    stripe(m, a, b, up * 0.037, color, 0.41);
                    if self.cut.fine() {
                        m.tube(a, b, 0.009, 0.009, 4, HONEY, 0.59);
                    }
                }
            }
        }
        if self.singer {
            for i in (-3..=3).step_by(if self.cut.fine() { 1 } else { 2 }) {
                let u = i as f32 / 3.;
                let start = q(u * 0.16, 0.161 - u.abs() * 0.045, 0.163 - u * u * 0.043);
                let tip = q(u * 0.214, 0.428 - u.abs() * 0.116, 0.046);
                m.tri(start - x * 0.032, start + x * 0.032, tip, BRASS, 0.84);
                self.cut.oval(
                    m,
                    tip,
                    Vec3::splat(0.032),
                    6,
                    3,
                    if i % 2 == 0 { PAPER } else { JADE },
                    1.12,
                );
            }
        } else {
            // The working sister has a rolled teal scarf tied around her bun.
            self.cut.tube(
                m,
                q(0., 0.121, 0.),
                q(0., 0.19, 0.),
                0.204,
                0.187,
                12,
                MOSS,
                0.46,
            );
            m.tri(
                q(-0.133, 0.118, -0.177),
                q(-0.045, 0.179, -0.201),
                q(-0.22, -0.36, -0.29),
                JADE,
                0.71,
            );
            m.tri(
                q(-0.121, 0.103, -0.19),
                q(-0.207, 0.116, -0.101),
                q(-0.31, -0.21, -0.157),
                MOSS,
                0.51,
            );
        }
    }

    fn clothes(&self, m: &mut Mesh, mask: Vec3) {
        let silk = if self.singer { ROSE } else { MOSS };
        let dye = if self.singer { MULBERRY } else { INDIGO };
        let lining = if self.singer { PAPER } else { JADE };
        let up = Vec3::Y;
        let across = self.turn * Vec3::X;
        let forward = self.turn * Vec3::Z;
        let hip = self.pivot;
        let breath = 0.017 * (self.t * 2.4).sin();
        let ribs = self.upper(0., 0.429 + breath, 0.03 + 0.067 * self.seat);
        m.material = Material::Silk;
        // The front folds lie over the knees as the stagehand takes her seat.
        let fold = |i: i32, v: f32| {
            let a = i as f32 / 24. * TAU;
            let lace = v * (0.141 + 0.03 * (a * 7.).cos());
            let w = 0.204 + lace * (1. - self.seat * 0.49);
            let ahead = a.cos();
            let knee = self.seat * v * ahead.max(0.);
            let fall = v * (0.83 - 0.54 * self.seat) - 0.204 * knee;
            self.at(a.sin() * w, -fall, ahead * w + knee * 0.24)
        };
        let step = if self.cut.fine() { 1 } else { 2 };
        for i in (0..24).step_by(step) {
            let a = fold(i, 0.);
            let next = i + step as i32;
            let b = fold(next, 0.);
            let c = fold(next, 0.83);
            let d = fold(i, 0.83);
            m.quad(a, b, c, d, if i % 3 == 0 { silk } else { dye }, 0.28);
            m.letter(
                [d, c, fold(next, 1.), fold(i, 1.)],
                silk,
                0.57,
                if self.singer { b'v' } else { b'+' },
                [0, 255],
            );
        }
        self.cut.tube(m, hip, ribs, 0.206, 0.237, 12, silk, 0.37);
        self.cut
            .tube(m, ribs, ribs + up * 0.172, 0.12, 0.104, 10, SKIN, 0.29);
        self.cut
            .tube(m, ribs, ribs + up * 0.083, 0.192, 0.137, 10, dye, 0.35);
        for s in [-1., 1.] {
            let knee = self.at(
                0.13 * s,
                -0.47 * (1. - self.seat) - 0.075 * self.seat,
                0.035 + self.seat * 0.43,
            );
            let shoe = self.at(
                0.135 * s,
                -0.861 + 0.278 * self.seat,
                0.035 + self.seat * 0.57,
            ) + self.turn * self.part.sole(s);
            self.cut.tube(m, knee, shoe, 0.098, 0.073, 7, dye, 0.21);
            m.oriented(
                shoe + forward * 0.075,
                vec3(0.162, 0.115, 0.33),
                self.turn,
                INK,
                0.24,
            );
            let seam = ribs + forward * 0.225 - up * 0.125;
            self.cut.tube(
                m,
                ribs + across * s * 0.156 + forward * 0.171,
                seam,
                0.036,
                0.029,
                6,
                lining,
                0.62,
            );
            self.cut.tube(
                m,
                seam,
                hip + forward * 0.183 - across * s * 0.105,
                0.029,
                0.022,
                6,
                lining,
                0.58,
            );
            let reach = 0.5 + 0.5 * (self.t * 3.57 + s * 1.59).cos();
            let pull = if self.singer {
                0.
            } else {
                (1. - self.promise) * 0.72 + self.finale
            };
            let elbow = self.upper(
                s * (0.406 + 0.086 * pull),
                0.19 + pull * 0.156 + breath,
                0.204,
            );
            let raised = 0.52 * self.part.lift;
            let target = if self.singer {
                self.upper(
                    s * (0.49 + 0.114 * reach),
                    if s > 0. {
                        0.33 + 0.103 * reach - 0.18 * self.close + raised
                    } else {
                        0.144 + 0.42 * (1. - self.promise) + breath + raised
                    },
                    0.46,
                )
            } else {
                self.upper(
                    s * (0.164 + 0.19 * pull - 0.193 * self.tap),
                    0.131 + pull * (0.21 + reach * 0.304) - 0.245 * self.tap + raised,
                    0.423,
                )
            };
            let dir = (target - elbow).normalize_or(up);
            let palm = target + dir * 0.067;
            let shoulder = ribs + across * s * 0.18;
            self.cut
                .tube(m, shoulder, elbow, 0.119, 0.152, 8, silk, 0.31);
            self.cut.tube(m, elbow, target, 0.153, 0.18, 8, dye, 0.34);
            self.cut.tube(
                m,
                target - dir * 0.092,
                target - dir * 0.023,
                0.186,
                0.182,
                8,
                lining,
                0.72,
            );
            let hem = elbow.lerp(target, 0.47) - up * if self.singer { 0.481 } else { 0.274 };
            for sign in [-1., 1.] {
                let offset = across * 0.097 * sign;
                m.tri(elbow + offset, target + offset, hem + offset, silk, 0.4);
            }
            self.cut
                .oval(m, palm, vec3(0.072, 0.078, 0.072), 7, 4, SKIN, 0.41);
            self.cut.oval(
                m,
                palm + up * 0.044 - across * s * 0.055,
                Vec3::splat(0.039),
                5,
                3,
                SKIN,
                0.47,
            );
            if self.singer && s > 0. {
                self.fan(m, palm, reach);
            } else if !self.singer && s < 0. {
                // A patch and three diagonal stitches on the worn elbow.
                let edge = elbow - across * 0.158;
                let tip = edge + forward * 0.129;
                m.quad(
                    edge - forward * 0.086,
                    edge + up * 0.089,
                    tip,
                    edge - up * 0.093,
                    BRASS,
                    0.73,
                );
                for i in -1..=1 {
                    let p = edge - across * 0.008 + forward * i as f32 * 0.045;
                    stripe(
                        m,
                        p - up * 0.034,
                        p + up * 0.034 + forward * 0.022,
                        forward * 0.009,
                        PAPER,
                        0.69,
                    );
                }
            }
        }
        self.cut.tube(
            m,
            hip - up * 0.06,
            hip + up * 0.076,
            0.23,
            0.229,
            10,
            dye,
            0.29,
        );
        self.cut
            .tube(m, hip, hip + up * 0.032, 0.241, 0.238, 10, BRASS, 0.85);
        self.cut.oval(
            m,
            hip + forward * 0.235,
            vec3(0.078, 0.061, 0.043),
            7,
            4,
            HONEY,
            0.86,
        );
        self.head(m, ribs + up * 0.267 + forward * 0.024, mask);
    }

    fn fan(&self, m: &mut Mesh, root: Vec3, reach: f32) {
        let turn = self.turn
            * Quat::from_rotation_z(-0.48 + reach * 0.28 + 0.56 * self.close)
            * Quat::from_rotation_x(-0.13);
        let rib = |i: i32| {
            let a = (i as f32 / 16. - 0.5) * (1.42 + reach * 0.64) * (1. - self.close * 0.89);
            turn * vec3(
                a.sin() * 0.561,
                a.cos() * 0.561,
                if i % 2 == 0 { 0.024 } else { 0. },
            )
        };
        let step = if self.cut.fine() { 1 } else { 2 };
        for i in (0..16).step_by(step) {
            let a = rib(i);
            let b = rib(i + step as i32);
            m.tri(
                root,
                root + a,
                root + b,
                if i / step as i32 % 2 == 0 {
                    PAPER
                } else {
                    0xe18e68
                },
                0.79,
            );
            m.quad(
                root + a,
                root + b,
                root + b * 1.074,
                root + a * 1.074,
                BRASS,
                1.21,
            );
            let offset = turn * Vec3::Z * 0.005;
            stripe(
                m,
                root + offset,
                root + a + offset,
                turn * Vec3::X * 0.005,
                WOOD,
                0.34,
            );
        }
    }
}

pub(super) fn draw(m: &mut Mesh, n: &Journey, t: f32, mask: Vec3, steady: bool) {
    use crate::flight::sound::{SCORE_TAPS, score_age};
    let age = score_age(n, t);
    // Close on the moon, hold for the reply, then open into the ordinary
    // bow. Both wrists play on the same two beats as the recovered score.
    let close = age.map_or(0., |a| {
        let close = ease((a - 0.83) / 0.27) * (1. - ease((a - 1.81) / 0.55));
        if steady { close * 0.65 } else { close }
    });
    let tap = age.filter(|_| !steady).map_or(0., |a| {
        SCORE_TAPS
            .into_iter()
            .map(|beat| ease((a - beat + 0.10) / 0.10) * (1. - ease((a - beat) / 0.24)))
            .sum::<f32>()
    });
    let chapter = n.progress.outing.chapter;
    let progress = n
        .hall
        .invitation
        .map_or(f32::from(chapter >= Chapter::Audience), |when| {
            ease((t - when) / 1.42)
        });
    let repeat = n.hall.reprise(chapter);
    let promise = if repeat { 1. } else { progress };
    let finale = n
        .hall
        .last_pull(chapter)
        .map_or(f32::from(chapter >= Chapter::Moon && !repeat), |when| {
            ease((t - when - 0.61) / 0.71)
        });
    // The second invitation starts on the side where the last song
    // ended. Keep the moon bow until the women begin to walk.
    let finale = if repeat {
        1. - progress * (1. - finale)
    } else {
        finale
    };
    let seat = promise * (1. - finale);
    for singer in [false, true] {
        let side = if singer { -1. } else { 1. };
        let yaw = if singer {
            0.56 + 1.21 * promise
        } else {
            -0.56 - promise * 2.66
        };
        let pos = if singer {
            vec3(-1.86, 1.46, Hall::SISTERS.z)
        } else {
            vec3(
                1.86,
                0.94 - 0.284 * seat,
                Hall::SISTERS.z - 0.82 + 0.64 * seat,
            )
        };
        // Pass on opposite sides of the footlights. The stagehand
        // takes the left seat as the singer reaches the right one.
        let (pos, yaw) = if repeat {
            let crossing = if n.hall.swapped {
                progress
            } else {
                1. - progress
            };
            let arc = (crossing * PI).sin();
            let rise = if singer { -0.5 } else { 0.5 };
            let travel = vec3(
                2. * side * -1.86 * crossing,
                rise * arc.abs(),
                -side * arc * 1.15,
            );
            let bow = if steady {
                0.
            } else {
                0.04 * (crossing * PI * 6.).sin() * arc
            };
            (pos + travel + Vec3::Y * bow, yaw + side * arc * 0.72)
        } else {
            (pos, yaw)
        };
        let sister = Sister {
            pivot: pos,
            turn: Quat::from_rotation_y(yaw),
            singer,
            t: t + side * 1.5,
            seat: if singer { 0. } else { seat },
            close,
            tap,
            promise,
            finale,
            part: Part::default(),
            tilt: 0.,
            reach: 9.,
            cut: Cut::Fine,
        };
        sister.clothes(m, mask);
    }
}

/// One of the two on the paving of Festival Square, singing with her hands
/// free. `t` is her own clock.
pub(in crate::flight) fn guest(m: &mut Mesh, who: &Guest, singer: bool) {
    let part = who.part;
    let [first, second] = part.soles;
    // Both lean into the same slow phrase while they sing.
    let phrase = (who.t * 1.47 + if singer { 0. } else { PI }).sin();
    let rock = 0.08 * ((first * PI).sin() - (second * PI).sin()) + 0.05 * phrase;
    let turn = Quat::from_rotation_y(who.yaw);
    let hop = 0.045 * ((first * PI).sin() + (second * PI).sin()) - 0.05 * part.dip;
    let material = m.material;
    let sister = Sister {
        pivot: who.feet + turn * vec3(rock, 0.93 + hop, 0.07 * (first + second)),
        turn,
        singer,
        t: who.t,
        seat: 0.,
        promise: 0.6,
        finale: 0.35,
        close: 0.6 * part.bow,
        tap: 0.,
        part,
        tilt: 0.1 + who.tilt(1.62) - 0.5 * part.bow,
        reach: 60.,
        cut: Cut::Broad,
    };
    m.scenery(|m| sister.clothes(m, who.mask));
    m.material = material;
}

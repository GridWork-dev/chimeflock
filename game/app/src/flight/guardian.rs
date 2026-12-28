//! The same rig serves the resting Ox, the practice exchange, the moving
//! ceremony and the procession after the Saint earns its respect.
//!
//! Everything is built from the shared mesh primitives and a few local
//! helpers. The body, head and drapery are lofted from elliptical slices so
//! that cloth, paint and fur tufts can sit on the same surface. The animated
//! bronze waist shares its moving target with the flight simulation until
//! the instant it rings. Only the answered bell can leave its line.

mod recoil;
use super::mesh::Mesh;
use cf_gameplay::flight::{
    OX,
    ceremony::{
        Ceremony, Lesson, PIVOT_RADIUS, PLANT_AT, Phase as Move, RESCUE as RESCUE_TIME, STRIDE,
    },
    drill::{Answer, Drill, Phase, RECOVER, RESCUE, WINDUP},
};
use cf_runtime::scatter::scatter;
use glam::{EulerRot, Quat, Vec2, Vec3};
use recoil::Recoil;
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------------------
// Palette. Second field is the glow: 0 lit, 1 unlit. Small values keep the
// light colors readable against the dark ground.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Ink {
    c: u32,
    g: f32,
}

impl Ink {
    const fn new(c: u32, g: f32) -> Self {
        Self { c, g }
    }

    const fn glow(self, g: f32) -> Self {
        Self { c: self.c, g }
    }
}

const NIGHT: Ink = Ink::new(0x0d1328, 0.02);
const INDIGO: Ink = Ink::new(0x182656, 0.04);
const COBALT: Ink = Ink::new(0x2b4590, 0.08);
const FROST: Ink = Ink::new(0x6a97d6, 0.28);
const IVORY: Ink = Ink::new(0xf4eacb, 0.22);
const BONE: Ink = Ink::new(0xd6c8a0, 0.14);
const GOLD: Ink = Ink::new(0xe6ae2c, 0.24);
const GOLD_HI: Ink = Ink::new(0xffdc66, 0.5);
const GOLD_LO: Ink = Ink::new(0xa8721a, 0.12);
const VERM: Ink = Ink::new(0xd63b22, 0.18);
const VERM_DK: Ink = Ink::new(0x9d2218, 0.1);
const VERM_HI: Ink = Ink::new(0xf2573a, 0.24);
const BRONZE: Ink = Ink::new(0xa65a20, 0.05);
const BRONZE_HI: Ink = Ink::new(0xdc8c38, 0.16);
const BRONZE_LO: Ink = Ink::new(0x5c3314, 0.03);
const MOON: Ink = Ink::new(0xd4e8ff, 1.4);
const EYE: Ink = Ink::new(0xffc83a, 1.6);

// ---------------------------------------------------------------------------
// Transform stack and pen.
// ---------------------------------------------------------------------------

/// Rigid transform `p -> q * p + t`.
#[derive(Clone, Copy, Default)]
struct Xf {
    q: Quat,
    t: Vec3,
}

impl Xf {
    fn root(origin: Vec3) -> Self {
        Self {
            q: Quat::IDENTITY,
            t: origin,
        }
    }

    /// Rotate about `pivot` (in rest coordinates) before applying `self`.
    fn pivot(self, pivot: Vec3, rot: Quat) -> Self {
        Self {
            q: self.q * rot,
            t: self.q * (pivot - rot * pivot) + self.t,
        }
    }

    fn corner(&self, local: Vec3) -> Corner {
        Corner {
            local,
            world: self.apply(local),
        }
    }

    fn apply(&self, p: Vec3) -> Vec3 {
        self.q * p + self.t
    }
}

/// Keep winding tests in local space and transform shared corners once.
#[derive(Clone, Copy)]
struct Corner {
    local: Vec3,
    world: Vec3,
}

struct Pen<'a> {
    m: &'a mut Mesh,
    x: Xf,
}

impl Pen<'_> {
    fn sub(&mut self, pivot: Vec3, rot: Quat) -> Pen<'_> {
        Pen {
            m: &mut *self.m,
            x: self.x.pivot(pivot, rot),
        }
    }

    fn with(&mut self, x: Xf) -> Pen<'_> {
        Pen { m: &mut *self.m, x }
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, ink: Ink) {
        let x = self.x;
        self.m.tri(x.apply(a), x.apply(b), x.apply(c), ink.c, ink.g);
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, ink: Ink) {
        let x = self.x;
        self.m
            .quad(x.apply(a), x.apply(b), x.apply(c), x.apply(d), ink.c, ink.g);
    }

    fn block(&mut self, c: Vec3, size: Vec3, ink: Ink) {
        let x = self.x;
        self.m.oriented(x.apply(c), size, x.q, ink.c, ink.g);
    }

    fn orient(&mut self, c: Vec3, size: Vec3, rot: Quat, ink: Ink) {
        let x = self.x;
        self.m.oriented(x.apply(c), size, x.q * rot, ink.c, ink.g);
    }

    fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, ink: Ink) {
        let x = self.x;
        self.m
            .tube(x.apply(a), x.apply(b), ra, rb, sides, ink.c, ink.g);
    }

    /// Triangle wound so that its normal points away from `inside`.
    fn tri_out(&mut self, a: Corner, b: Corner, c: Corner, inside: Vec3, ink: Ink) {
        let n = (b.local - a.local).cross(c.local - a.local);
        let cen = (a.local + b.local + c.local) / 3.0;
        if n.dot(cen - inside) < 0.0 {
            self.m.tri(a.world, c.world, b.world, ink.c, ink.g);
        } else {
            self.m.tri(a.world, b.world, c.world, ink.c, ink.g);
        }
    }

    /// Triangle wound so that its normal agrees with `n_ref`.
    fn tri_n(&mut self, a: Vec3, b: Vec3, c: Vec3, n_ref: Vec3, ink: Ink) {
        if (b - a).cross(c - a).dot(n_ref) < 0.0 {
            self.tri(a, c, b, ink);
        } else {
            self.tri(a, b, c, ink);
        }
    }

    /// Flat quad wound towards `n_ref`.
    fn quad_n(&mut self, p: [Vec3; 4], n_ref: Vec3, ink: Ink) {
        let [a, b, c, d] = p;
        self.tri_n(a, b, c, n_ref, ink);
        self.tri_n(a, c, d, n_ref, ink);
    }

    /// Three-sided spike: cheap angular tuft.
    fn spike(&mut self, base: Vec3, tip: Vec3, side: Vec3, w: f32, ink: Ink) {
        let d = (tip - base).normalize_or_zero();
        let s = (side - d * side.dot(d)).normalize_or_zero() * w;
        let t = d.cross(s).normalize_or_zero() * (w * 0.5);
        let b0 = base + s;
        let b1 = base - s * 0.5 + t;
        let b2 = base - s * 0.5 - t;
        let inside = (b0 + b1 + b2 + tip) * 0.25;
        let [b0, b1, b2, tip] = [b0, b1, b2, tip].map(|p| self.x.corner(p));
        self.tri_out(b0, b1, tip, inside, ink);
        self.tri_out(b1, b2, tip, inside, ink);
        self.tri_out(b2, b0, tip, inside, ink);
    }

    /// Two-stage flat blade with a bent middle: layered angular tuft.
    fn blade(&mut self, base: Vec3, tip: Vec3, bend: Vec3, w: f32, ink: Ink) {
        let d = (tip - base).normalize_or_zero();
        let mut side = d.cross(Vec3::Y);
        if side.length_squared() < 1e-4 {
            side = d.cross(Vec3::X);
        }
        self.leaf(base, tip, side, bend, w, ink);
    }

    /// Blade whose broad face is spanned by the tip direction and `side`.
    fn leaf(&mut self, base: Vec3, tip: Vec3, side: Vec3, bend: Vec3, w: f32, ink: Ink) {
        let d = (tip - base).normalize_or_zero();
        let s = (side - d * side.dot(d)).normalize_or_zero() * w;
        let t = d.cross(s).normalize_or_zero() * (w * 0.55);
        let mid = base.lerp(tip, 0.45) + bend;
        let ring = |c: Vec3, k: f32| {
            [
                c + s * k,
                c - s * (0.5 * k) + t * k,
                c - s * (0.5 * k) - t * k,
            ]
        };
        let b = ring(base, 1.0).map(|p| self.x.corner(p));
        let m = ring(mid, 0.62).map(|p| self.x.corner(p));
        let tip = self.x.corner(tip);
        let inside = base.lerp(mid, 0.5);
        for (i, (&b0, &m0)) in b.iter().zip(m.iter()).enumerate() {
            let (b1, m1) = (
                b.get((i + 1) % 3).copied().unwrap_or(b0),
                m.get((i + 1) % 3).copied().unwrap_or(m0),
            );
            self.tri_out(b0, b1, m1, inside, ink);
            self.tri_out(b0, m1, m0, inside, ink);
            self.tri_out(m0, m1, tip, inside, ink);
        }
    }

    /// A chain-of-quads grid over a loft surface.
    #[allow(clippy::too_many_arguments)]
    fn shell(
        &mut self,
        s: &Surf,
        zs: &[f32],
        th: (f32, f32),
        nth: usize,
        off: f32,
        color: &dyn Fn(usize, usize) -> Ink,
    ) {
        // Keep two world-space corners per column. Each angle is shared
        // down the shell and each interpolated slice across its whole row.
        let mut columns: Vec<_> = (0..=nth)
            .map(|k| {
                let theta = th.0 + (th.1 - th.0) * k as f32 / nth as f32;
                ((theta.sin(), theta.cos()), Vec3::ZERO, Vec3::ZERO)
            })
            .collect();
        for (i, &z) in zs.iter().enumerate() {
            let slice = s.at(z);
            for (dir, prev, next) in &mut columns {
                *prev = *next;
                *next = self.x.apply(slice.point(*dir, off));
            }
            if i == 0 {
                continue;
            }
            for (k, &[(_, a0, b0), (_, a1, b1)]) in columns.array_windows().enumerate() {
                let ink = color(i - 1, k);
                self.m.quad(a0, b0, b1, a1, ink.c, ink.g);
            }
        }
    }

    /// Closing fan at one end of a loft.
    fn cap(&mut self, s: &Surf, z: f32, nth: usize, inside: Vec3, ink: Ink) {
        let sl = s.at(z);
        let c = self.x.corner(Vec3::new(0.0, sl.cy, z));
        let mut a = self.x.corner(sl.point((0.0, 1.0), 0.0));
        for k in 1..=nth {
            let theta = TAU * k as f32 / nth as f32;
            let b = self.x.corner(sl.point((theta.sin(), theta.cos()), 0.0));
            self.tri_out(c, a, b, inside, ink);
            a = b;
        }
    }

    /// Flat decal fan over a loft surface, given as (z, theta) corners.
    fn decal(&mut self, s: &Surf, pts: &[(f32, f32)], off: f32, ink: Ink) {
        let n = pts.len();
        if n < 3 {
            return;
        }
        let (sz, sth) = pts
            .iter()
            .fold((0.0, 0.0), |acc, &(z, th)| (acc.0 + z, acc.1 + th));
        let (cz, cth) = (sz / n as f32, sth / n as f32);
        let c = s.pt(cz, cth, off);
        let nr = s.nrm(cz, cth);
        let ring: Vec<Vec3> = pts.iter().map(|&(z, th)| s.pt(z, th, off)).collect();
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            self.tri_n(c, *a, *b, nr, ink);
        }
    }
}

// ---------------------------------------------------------------------------
// Lofted surfaces: elliptical slices along Z, theta from +Y toward +X.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Slice {
    z: f32,
    cy: f32,
    rx: f32,
    ry: f32,
}

const fn sl(z: f32, cy: f32, rx: f32, ry: f32) -> Slice {
    Slice { z, cy, rx, ry }
}

impl Slice {
    fn point(self, (sin, cos): (f32, f32), off: f32) -> Vec3 {
        Vec3::new(
            (self.rx + off) * sin,
            self.cy + (self.ry + off) * cos,
            self.z,
        )
    }
}

struct Surf {
    s: Vec<Slice>,
}

impl Surf {
    fn at(&self, z: f32) -> Slice {
        for w in self.s.windows(2) {
            if let [a, b] = w
                && z >= a.z
                && z <= b.z
            {
                let f = ((z - a.z) / (b.z - a.z).max(1e-5)).clamp(0.0, 1.0);
                return Slice {
                    z,
                    cy: a.cy + (b.cy - a.cy) * f,
                    rx: a.rx + (b.rx - a.rx) * f,
                    ry: a.ry + (b.ry - a.ry) * f,
                };
            }
        }
        // Outside the loft keep the first profile at the requested depth.
        let first = self.s.first().copied().unwrap_or(sl(z, 0.0, 1.0, 1.0));
        Slice { z, ..first }
    }

    fn zs(&self) -> Vec<f32> {
        self.s.iter().map(|s| s.z).collect()
    }

    fn pt(&self, z: f32, th: f32, off: f32) -> Vec3 {
        self.at(z).point((th.sin(), th.cos()), off)
    }

    fn nrm(&self, z: f32, th: f32) -> Vec3 {
        let s = self.at(z);
        Vec3::new(th.sin() / s.rx, th.cos() / s.ry, 0.0).normalize_or_zero()
    }
}

const BODY: [Slice; 9] = [
    sl(-2.78, 2.55, 0.30, 0.40),
    sl(-2.50, 2.60, 1.00, 0.95),
    sl(-1.95, 2.62, 1.45, 1.20),
    sl(-1.05, 2.66, 1.60, 1.25),
    sl(-0.05, 2.80, 1.68, 1.35),
    sl(0.80, 2.88, 1.62, 1.32),
    sl(1.50, 2.80, 1.48, 1.28),
    sl(2.00, 2.62, 1.20, 1.10),
    sl(2.40, 2.45, 0.60, 0.75),
];

const HEAD: [Slice; 7] = [
    sl(1.90, 3.15, 0.88, 0.86),
    sl(2.25, 3.20, 0.80, 0.84),
    sl(2.60, 3.12, 0.66, 0.72),
    sl(2.95, 2.88, 0.54, 0.58),
    sl(3.22, 2.68, 0.52, 0.42),
    sl(3.40, 2.58, 0.45, 0.33),
    sl(3.50, 2.53, 0.33, 0.22),
];

const HEAD_PIVOT: Vec3 = Vec3::new(0.0, 3.0, 1.85);
const BODY_SIDES: usize = 18;
const HEAD_SIDES: usize = 12;

fn body_surf(breath: f32) -> Surf {
    Surf {
        s: BODY
            .iter()
            .map(|s| Slice {
                z: s.z,
                cy: s.cy + 0.02 * breath,
                rx: s.rx * (1.0 + 0.010 * breath),
                ry: s.ry * (1.0 + 0.015 * breath),
            })
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Small helpers.
// ---------------------------------------------------------------------------

fn hash(n: u32) -> f32 {
    (scatter(n) >> 8) as f32 / 16_777_216.0
}

/// Smooth 0..1..0 bump of length `dur` that starts at `start` in each `period`.
fn pulse(t: f32, period: f32, start: f32, dur: f32) -> f32 {
    let ph = t.rem_euclid(period) - start;
    if ph <= 0.0 || ph >= dur {
        0.0
    } else {
        (PI * ph / dur).sin()
    }
}

fn pick(set: &[Ink], i: usize) -> Ink {
    set.get(i % set.len().max(1)).copied().unwrap_or(NIGHT)
}

fn rot_xz(ax: f32, az: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, ax, 0.0, az)
}

/// Allow the upper joint to glide under the thick pelt when a shoulder
/// rolls up over a planted foot. Both bones keep their length through
/// the longest stride, with a little bend left in the knee.
fn leg_joints(socket: Vec3, ankle: Vec3, pole: Vec3) -> (Vec3, Vec3) {
    let (l1, l2) = (1.12, 1.02);
    let d = ankle - socket;
    let dist = d.length().clamp(l1 - l2 + 0.02, l1 + l2 - 0.02);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let hip = ankle - dir * dist;
    let x = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
    let y = (l1 * l1 - x * x).max(0.0).sqrt();
    let perp = (pole - dir * pole.dot(dir)).normalize_or_zero();
    (hip, hip + dir * x + perp * y)
}

// ---------------------------------------------------------------------------
// Entry point.
// ---------------------------------------------------------------------------

/// The idle pose leaves the feet, head and bell supports in their rest frames.
#[derive(Clone, Copy, Default)]
struct Gesture {
    torso: Xf,
    forelegs: [f32; 2],
    // Weight on both forefeet between a running stop and the first reverse step.
    fore_load: f32,
    // Signed transfer onto the middle hoof, in yoke space.
    plant: f32,
    gait: Gait,
    previous: Option<(Gait, f32)>,
    yaw: f32,
    nod: f32,
    flinch: f32,
    cloth: f32,
}

fn ease(u: f32) -> f32 {
    let u = u.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn beat(t: f32, start: f32, duration: f32) -> f32 {
    let u = ((t - start) / duration).clamp(0., 1.);
    (PI * u).sin().powi(2)
}

// Both hoof impacts share these marks with the mixer. The invitation
// starts with a smaller double tap before the longer weight transfer.
pub(super) const PLANTS: [f32; 2] = [WINDUP - 0.96, WINDUP - 0.31];

/// Stereo follows the same foreleg as the practice animation, even when
/// the listener has crossed the Ox or is facing away from it.
pub(super) fn practice_hoof(drill: &Drill, side: f32) -> Vec3 {
    OX + Gesture::exchange(drill).ankle(0, side) + Vec3::Z * 0.1
}

impl Gesture {
    fn exchange(d: &Drill) -> Self {
        let t = d.time;
        let side = d.side;
        // A cancelled pulse settles from the actual part of the step that
        // was interrupted. The raised hoof must not snap to the ground.
        let (windup, hold, stamp, recoil) = match d.phase {
            Phase::Windup => (t, 1., 0., 0.),
            Phase::Pulse => (WINDUP, 1. - ease(t / 0.42), beat(t, 0., 0.30), 0.),
            Phase::Recover if d.answer == Answer::Interrupt => {
                (d.interrupted_at, 1. - ease(t / 0.28), 0., Recoil::stop(t))
            }
            Phase::Recover => (0., 0., 0., 0.),
        };
        let bow = if d.phase == Phase::Recover {
            beat(t, 0.18, 1.22)
                * if d.answer == Answer::Interrupt {
                    1.
                } else {
                    0.38
                }
        } else {
            0.
        };
        // The far foot first, then the leading foot. Rock onto the planted side.
        let lift = if d.answer == Answer::Interrupt {
            Recoil::raised(t)
        } else {
            hold
        };
        let first = beat(windup, PLANTS[0] - 0.52, 0.52) * lift;
        let second = (beat(windup, PLANTS[1] - 0.50, 0.50) + 0.27 * beat(windup, 0., 0.174)) * lift;
        let balance = first - second;
        let brace = ease((windup - WINDUP + 1.4) / 1.4) * hold;
        let look = ease(windup / 0.68) * hold;
        let roll = side * (0.052 * (recoil - brace) - 0.035 * balance);
        let pitch = 0.065 * brace + 0.061 * stamp - 0.052 * recoil + 0.035 * bow;
        let shift = Vec3::new(
            side * (0.10 * balance + 0.05 * look - 0.095 * recoil),
            -0.075 * brace - 0.062 * stamp + 0.042 * (first + second) + 0.07 * recoil,
            0.085 * (brace + stamp) - 0.11 * recoil,
        );
        let torso = Xf::root(shift).pivot(Vec3::new(0., 2.7, BELL_Z), rot_xz(pitch, roll));
        Self {
            torso,
            plant: 0.,
            fore_load: 0.,
            gait: Gait::default(),
            previous: None,
            forelegs: if side > 0. {
                [first, second]
            } else {
                [second, first]
            },
            yaw: side * (0.14 * look + 0.045 * balance - 0.16 * recoil),
            nod: 0.11 * brace + 0.14 * stamp - 0.21 * recoil + 0.19 * bow,
            flinch: (-1.5 * recoil).max(0.),
            cloth: 0.20 * balance + 0.27 * brace + stamp - 0.86 * recoil + 0.33 * bow,
        }
    }

    /// A travelling cycle has three hooves in stance and three recovering.
    /// Its distance comes from gameplay, so the feet slow with the guardian.
    fn walk(gait: Gait) -> Self {
        let (s, c) = gait.phase.sin_cos();
        let shift = Vec3::new(0.045 * s, 0.056 * (s * s - c * c), -0.03 * c) * gait.weight;
        let mut torso = Xf::root(shift).pivot(
            Vec3::new(0., 2.7, BELL_Z),
            rot_xz(0.021 * c * gait.weight, -0.03 * s * gait.weight),
        );
        torso.t = gait.heading * torso.t;
        torso.q = gait.heading * torso.q;
        Self {
            torso,
            gait,
            nod: 0.046 * (2. * gait.phase - 1.1).sin() * gait.weight,
            cloth: gait.weight * (0.36 + s * 0.25),
            ..Self::default()
        }
    }

    /// The closing dance. Each forefoot leaves the stage and lands on its
    /// beat, the shoulders rock over the planted hoof and the head answers.
    fn dance(d: &Dancer) -> Self {
        let [left, right] = d.taps;
        let balance = left - right;
        let raised = left + right;
        let pitch = 0.155 * d.bow + 0.05 * d.dip - 0.045 * d.rise;
        let roll = -0.062 * balance;
        let mut torso = Xf::root(Vec3::ZERO).pivot(Vec3::new(0., 2.7, BELL_Z), rot_xz(pitch, roll));
        torso.t += Vec3::new(
            0.12 * balance,
            0.055 * raised - 0.38 * d.bow - 0.1 * d.dip + 0.05 * d.rise,
            0.27 * d.bow + 0.06 * d.dip - 0.05 * d.rise,
        );
        Self {
            torso,
            forelegs: d.taps,
            yaw: d.gaze.x,
            nod: 0.5 * d.bow + 0.13 * d.dip - d.gaze.y,
            cloth: 0.24 * balance + 0.53 * d.bow + 0.4 * d.dip - 0.3 * d.rise,
            ..Self::default()
        }
    }

    fn ankle(&self, row: usize, sx: f32) -> Vec3 {
        let (z, _, ax, _) = LEGS[row];
        let base = Vec3::new(sx * ax, 0.44, z);
        let mut ankle = self.gait.step(base, row, sx);
        if let Some((previous, weight)) = self.previous {
            ankle = previous.step(base, row, sx).lerp(ankle, weight);
        }
        if row == 0 {
            ankle.y += (base.y - ankle.y) * self.fore_load;
            let lift = self.forelegs[usize::from(sx > 0.)];
            ankle += Vec3::new(0.035 * sx, 0.24, 0.17) * lift;
        }
        if row == 1 && self.plant * sx > 0. {
            // Drop the sole directly on the fixed centre of rotation. The
            // other five legs step around it, even on a backwards entry.
            let mark = Vec3::new(sx * PIVOT_RADIUS, 0.44, -0.10);
            ankle = ankle.lerp(mark, self.plant.abs());
        }
        ankle
    }

    fn performance(ox: &Ceremony) -> Self {
        let stage = |phase, u, speed, stride| {
            let weight = if phase == Move::Tell {
                0.
            } else {
                ease(speed / 2.6)
            };
            let pivoting = if phase == Move::Sweep {
                ease(u / 0.19) * ease((1. - u) / 0.19)
            } else {
                0.
            };
            let backing = matches!(phase, Move::Pivot | Move::Bow)
                || (phase == Move::Recover && ox.lesson != Lesson::Sweep);
            let gait = Gait {
                phase: stride,
                weight: weight * (1. - pivoting),
                direction: if backing { -1. } else { 1. },
                turn: ox.pivot_side() * pivoting,
                heading: if phase == Move::Charge {
                    Quat::IDENTITY.slerp(ox.charge_heading(), weight)
                } else {
                    Quat::IDENTITY
                },
            };
            let (brace, twist) = match phase {
                Move::Tell => (ease(u * 5.6), 0.),
                Move::Charge => (1., 0.),
                Move::Pivot => (0., ease(u * 2.)),
                Move::Sweep => (0., 1. - ease((u - 0.72) / 0.28)),
                Move::Recover | Move::Bow | Move::Complete => (0., 0.),
            };
            let mut pose = Self::walk(gait);
            if phase == Move::Charge {
                // Sink onto the middle support as the stride lengthens.
                pose.torso.t.y -= 0.15 * gait.weight;
            }
            pose.plant = ox.pivot_side()
                * match phase {
                    Move::Pivot => ease(1. + (u - PLANT_AT) / 0.16),
                    Move::Sweep => 1.,
                    _ => 0.,
                };
            (pose, brace, twist)
        };
        let (mut pose, mut brace, mut twist) =
            stage(ox.phase, ox.progress(), ox.speed(), ox.stride());
        // An interrupt can arrive anywhere in a stride. Keep the departing
        // support foot and let the body settle over it before stepping back.
        let weight = ease(ox.time / 0.27);
        let lift = if ox.interrupted && ox.phase == Move::Pivot {
            Recoil::raised(ox.interrupt_age())
        } else {
            1. - weight
        };
        if matches!(ox.phase, Move::Pivot | Move::Recover | Move::Bow)
            && weight < 1.
            && let Some((phase, u, speed, stride)) = ox.departed()
        {
            let (from, hold, angle) = stage(phase, u, speed, stride);
            pose.previous = Some((from.gait, weight));
            if ox.interrupted && phase == Move::Charge {
                // Finish the outgoing step, then release the planted soles
                // into the backward gait as the head rises.
                pose.fore_load = (1. - lift) * (1. - ease((ox.time - 0.15) / 0.12));
            }
            pose.plant = from.plant + weight * (pose.plant - from.plant);
            pose.torso.t = from.torso.t.lerp(pose.torso.t, weight);
            pose.torso.q = from.torso.q.slerp(pose.torso.q, weight);
            pose.nod = from.nod + weight * (pose.nod - from.nod);
            pose.cloth = from.cloth + weight * (pose.cloth - from.cloth);
            brace = hold + weight * (brace - hold);
            twist = angle + weight * (twist - angle);
        }
        let bow = ox.bow();
        let recoil = Recoil::stop(ox.interrupt_age());
        // A close pass can interrupt the tell before the lead foot lands.
        let tap = [-1., 1.].map(|side| ox.step_lift(side) + ox.departed_lift(side) * lift);
        let balance = tap[0] - tap[1];
        // A checked shoulder folds low over the far hoof. An uninterrupted
        // charge opens the chest and reaches across from the original side.
        let fold = if ox.interrupted { twist } else { 0. };
        let lean = ox.pivot_side() * twist;
        // The eyes find the scout before the chest follows. Hold the gaze
        // down that lane through the rush even if the Saint doubles back.
        let follow = match ox.phase {
            Move::Tell | Move::Charge => 1.,
            Move::Bow if ox.double_turn => 1. - weight,
            Move::Pivot | Move::Recover
                if matches!(ox.departed(), Some((Move::Tell | Move::Charge, ..))) =>
            {
                1. - weight
            }
            _ => 0.,
        };
        let attention = ease(ox.cutoff_age() / 0.24) * follow * ease(ox.cutoff().abs());
        // The paper eyes turn first. The shoulders follow the returning
        // yoke, then take the stamp without moving the scoring foot.
        let (look, load) = if let Some(age) = ox.double_plant_age() {
            let turn = ease((age + 0.44) / 0.37);
            let stamp = beat(age, -0.10, 0.31);
            (attention * ox.lead * (2. * turn - 1.), stamp)
        } else {
            (attention * ox.cutoff().signum(), 0.)
        };
        let shift_side = look * (1. - ease(ox.speed() / 2.6));
        let catch = beat(ox.feint_age(), 0., 0.33);
        let check = beat(ox.check_age(), 0., 0.23) - 0.38 * beat(ox.check_age(), 0.16, 0.25);
        let flinch = check * ox.check_side();
        let pitch = 0.095 * brace - 0.065 * recoil + 0.155 * bow + 0.047 * fold - 0.048 * check;
        let roll = -ox.lead * 0.078 * brace - 0.115 * lean - 0.047 * balance - 0.043 * shift_side
            + 0.068 * flinch
            - 0.076 * ox.lead * load;
        let draw = ox.cord_draw();
        let shift = Vec3::new(
            0.10 * balance + ox.lead * 0.075 * brace + 0.18 * lean + 0.085 * shift_side
                - 0.11 * flinch,
            -0.085 * brace + 0.049 * (tap[0] + tap[1]) + 0.08 * recoil - 0.38 * bow - 0.14 * fold,
            0.10 * brace - 0.165 * recoil + 0.27 * bow - 0.10 * fold,
        );
        pose.torso = pose
            .torso
            .pivot(Vec3::new(0., 2.7, BELL_Z), rot_xz(pitch, roll));
        pose.torso.t += shift - Vec3::Y * (0.13 * load);
        // Take the strain on the far shoulder. The feet keep the same
        // planted line and the hanging rig still solves from the waist.
        if draw > 0. {
            pose.torso = pose.torso.pivot(
                Vec3::new(0., 2.7, BELL_Z),
                rot_xz(0.018 * draw, -ox.side() * 0.058 * draw),
            );
            pose.torso.t.y -= 0.075 * draw;
            pose.nod += 0.06 * draw;
        }
        pose.forelegs = tap;
        pose.yaw = ox.lead * (0.18 * brace - 0.26 * twist - 0.11 * recoil - 0.08 * fold);
        let chest = pose.torso.q * Vec3::Z;
        pose.yaw = pose.yaw * (1. - 0.83 * attention) + look * (0.35 + 0.095 * catch)
            - 0.15 * flinch
            - attention * chest.x.atan2(chest.z);
        // Reset the gaze before raising a hoof. The first lesson repeats
        // the lead, the sweep returns to the far side and a linked retry
        // switches leads. Keep looking at that same bell across the cut.
        let watch = match ox.phase {
            Move::Recover => {
                let side = if ox.lesson == Lesson::Charge {
                    ox.lead
                } else {
                    -ox.lead
                };
                side * ease((ox.progress() - 0.51) / 0.31)
            }
            Move::Tell | Move::Pivot if matches!(ox.departed(), Some((Move::Recover, ..))) => {
                ox.side() * (1. - ease(ox.time / 0.55))
            }
            _ => 0.,
        };
        pose.yaw += 0.27 * watch * (1. - attention);
        // Take the check at the ribs before tracking the sleeve. A reverse
        // approach cuts across the nose, a forward one goes down the flank.
        pose.torso.t.y -= 0.06 * check.max(0.);
        let turn = beat(ox.check_age(), 0.075, 0.34);
        pose.yaw += turn * (0.19 * ox.check_side() - 0.115 * ox.check_hand());
        pose.flinch = (-1.5 * recoil).max(0.56 * check).max(0.);
        pose.nod -= 0.14 * catch + 0.15 * check;
        pose.cloth += 0.25 * look - 0.6 * check;
        pose.nod += 0.22 * brace - 0.23 * recoil - 0.1 * twist + 0.50 * bow + 0.225 * fold;
        pose.cloth += 0.3 * brace + 0.47 * twist - 0.88 * recoil + 0.53 * bow - 0.72 * fold;
        pose
    }
}

#[derive(Clone, Copy, Default)]
struct Gait {
    phase: f32,
    weight: f32,
    direction: f32,
    turn: f32,
    heading: Quat,
}

impl Gait {
    fn procession(travelled_metres: f32, speed: f32) -> Self {
        // The procession uses three quarters of the charge stride. Let all
        // six feet settle as the Ox reaches the ends of the street.
        Self {
            phase: TAU * (travelled_metres / (STRIDE * 0.75)).fract(),
            weight: 0.75 * ease(speed / 0.85),
            direction: 1.,
            turn: 0.,
            heading: Quat::IDENTITY,
        }
    }

    fn step(self, ankle: Vec3, row: usize, side: f32) -> Vec3 {
        // One full cycle travels 3.8 m. During stance the local foot travels
        // backwards at ground speed. Smoothstep on the return keeps velocity
        // continuous at liftoff and touchdown, including a backing step.
        let shift = [0., 0.49, 0.047][row] + if side > 0. { 0.5 } else { 0. };
        let cycle = |steps: f32| {
            let u = (steps * self.phase / TAU + shift).rem_euclid(1.);
            let swing = ((u - 0.52) / 0.48).clamp(0., 1.);
            (0.26 - u + ease(swing), (PI * swing).sin().powi(2))
        };
        // A retreat takes two shorter steps per stride. Keep the same
        // ground speed in stance and clear the bracing middle hoof.
        let backing = self.direction < 0.;
        let steps = if backing { 2. } else { 1. };
        let (stride, rise) = cycle(steps);
        let width = if backing { 0.23 } else { 0.63 };
        let straight = Vec3::new(
            // The middle pair tracks outside the other two pairs at speed.
            side * (0.046 * rise + if row == 1 { width } else { 0. }),
            0.39 * rise,
            self.direction * stride * STRIDE / steps,
        );
        // Rotate the whole track, including the planted base. Shifting just
        // the swing would let a forehoof cross under the middle pair.
        let mut foot = self.heading * (ankle + straight * self.weight);
        if self.turn != 0. {
            // One turn step covers a quarter of a straight stride at the
            // body centre. The same angle plants both inner and outer hooves.
            let pivot = Vec3::X * self.turn.signum() * PIVOT_RADIUS;
            let (turn_step, turn_lift) = cycle(4.);
            let angle = self.turn.signum() * turn_step * (STRIDE / (4. * PIVOT_RADIUS));
            let arc = Quat::from_rotation_y(angle) * (ankle - pivot);
            foot += (pivot + arc - ankle + Vec3::Y * (turn_lift * 0.31)) * self.turn.abs();
        }
        foot
    }
}

#[derive(Clone, Copy)]
enum Act<'a> {
    Rest,
    Practice(&'a Drill),
    Walk(Gait),
    Dance(&'a Dancer),
    Night(&'a Ceremony),
}

/// The Ox on the closing stage. At rest every field is zero, which is also
/// how the procession stands before its first stride.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Dancer {
    /// How far the left and right forefoot are off the stage.
    pub taps: [f32; 2],
    /// Weight sinking onto the second hoof.
    pub dip: f32,
    /// Chest and head lifting after the flock.
    pub rise: f32,
    /// Turn and lift of the head towards the Saint, in radians.
    pub gaze: Vec2,
    pub bow: f32,
    /// Both bells folding forward until their lips touch.
    pub meet: f32,
}

pub(super) fn draw(m: &mut Mesh, origin: Vec3, t: f32) {
    m.guardian(|m| draw_pose(m, Xf::root(origin), t, Act::Rest, Recoil::default(), false));
}

pub(super) fn practice(m: &mut Mesh, t: f32, drill: &Drill, ring_at: Option<f32>, quiet: bool) {
    let hit = ring_at.map_or_else(Recoil::default, |when| {
        Recoil::at(t - when, drill.side, drill.answer == Answer::Rescue, quiet)
    });
    m.guardian(|m| draw_pose(m, Xf::root(OX), t, Act::Practice(drill), hit, quiet));
}

pub(super) fn ceremony(m: &mut Mesh, ox: &Ceremony, t: f32, quiet: bool) {
    let root = Xf {
        t: ox.origin(),
        q: Quat::from_rotation_y(ox.yaw()),
    };
    // A full stop changes the leading side immediately. Carry the impulse
    // across the pivot with the shoulder which actually received the hit.
    let hit = ox.last.map_or_else(Recoil::default, |contact| {
        Recoil::at(ox.ring_age(), contact.side, contact.group.is_none(), quiet)
    });
    m.guardian(|m| draw_pose(m, root, t, Act::Night(ox), hit, quiet));
}

pub(super) fn walking(m: &mut Mesh, origin: Vec3, yaw: f32, t: f32, metres: f32, speed: f32) {
    let root = Xf {
        t: origin,
        q: Quat::from_rotation_y(yaw),
    };
    let gait = Gait::procession(metres, speed);
    m.guardian(|m| draw_pose(m, root, t, Act::Walk(gait), Recoil::default(), false));
}

pub(super) fn dancing(m: &mut Mesh, origin: Vec3, yaw: f32, t: f32, dancer: &Dancer) {
    let root = Xf {
        t: origin,
        q: Quat::from_rotation_y(yaw),
    };
    let act = Act::Dance(dancer);
    m.guardian(|m| draw_pose(m, root, t, act, Recoil::default(), false));
}

/// Where the two waists touch in front of the bowed head, on either side.
pub(super) const MEETING: Vec3 = Vec3::new(0., 1.33, 4.27);

fn draw_pose(m: &mut Mesh, root: Xf, t: f32, act: Act<'_>, hit: Recoil, quiet: bool) {
    let t = if t.is_finite() { t } else { 0.0 };
    let breath = (t * 1.1).sin();
    let body = body_surf(breath);
    let mut motion = match act {
        Act::Rest => Gesture::default(),
        Act::Practice(d) => Gesture::exchange(d),
        Act::Walk(gait) => Gesture::walk(gait),
        Act::Dance(d) => Gesture::dance(d),
        Act::Night(c) => Gesture::performance(c),
    };
    hit.transfer(&mut motion);
    let mut pen = Pen {
        m,
        x: Xf {
            t: root.apply(motion.torso.t),
            q: root.q * motion.torso.q,
        },
    };
    draw_body(&mut pen, &body);
    draw_legs(&mut pen.with(root), breath, motion);
    draw_drape(&mut pen, &body, t);
    draw_mane(&mut pen, &body, t, breath);
    draw_bells(&mut pen.with(root), t, motion.torso, act, hit, quiet);
    draw_tail(&mut pen, t);
    draw_streamers(&mut pen, &body, t, motion.cloth);
    draw_banner(&mut pen, t, breath, motion.cloth);
    let wary = if let Act::Night(ox) = act {
        ox.wary_side()
    } else {
        None
    };
    draw_head(&mut pen, t, breath, motion, wary);
}

// ---------------------------------------------------------------------------
// Body.
// ---------------------------------------------------------------------------

fn draw_body(p: &mut Pen, body: &Surf) {
    let zs = body.zs();
    p.shell(body, &zs, (0.0, TAU), BODY_SIDES, 0.0, &|i, k| {
        if k > 7 && k < 11 {
            INDIGO
        } else if (i + k) % 2 == 0 {
            NIGHT
        } else {
            INDIGO
        }
    });
    let inside = Vec3::new(0.0, 2.6, 0.0);
    if let (Some(a), Some(b)) = (zs.first(), zs.last()) {
        p.cap(body, *a, BODY_SIDES, inside, NIGHT);
        p.cap(body, *b, BODY_SIDES, inside, INDIGO);
    }
}

// ---------------------------------------------------------------------------
// Legs: six articulated, hooved legs solved with two-bone IK so the hips ride
// the breathing body while the hooves stay planted.
// ---------------------------------------------------------------------------

// (z, hip x, ankle x, bend direction z)
const LEGS: [(f32, f32, f32, f32); 3] = [
    (1.78, 0.98, 1.20, 1.0),
    (0.02, 1.16, 1.46, 0.5),
    (-1.80, 1.02, 1.26, -1.0),
];

fn draw_legs(p: &mut Pen, breath: f32, motion: Gesture) {
    for (row, &(z, hx, _, pole)) in LEGS.iter().enumerate() {
        for &sx in &[-1.0f32, 1.0] {
            let hip = motion
                .torso
                .apply(Vec3::new(sx * hx, 2.30 + 0.02 * breath, z));
            let ankle = motion.ankle(row, sx);
            let bend = Vec3::new(0.15 * sx, 0.0, pole);
            leg(p, hip, ankle, bend, sx, row);
        }
    }
}

fn leg(p: &mut Pen, socket: Vec3, ankle: Vec3, bend: Vec3, sx: f32, row: usize) {
    let (hip, knee) = leg_joints(socket, ankle, bend);
    let lift = Vec3::new(0.0, 0.2, 0.0);
    let furs = [INDIGO, COBALT, NIGHT];
    // Thigh with layered armour tufts.
    p.tube(hip + lift, knee, 0.60, 0.36, 8, NIGHT);
    for j in 0..4 {
        let u = 0.15 + 0.22 * j as f32;
        let c = hip.lerp(knee, u);
        let r = 0.58 - 0.24 * u;
        let base = c + Vec3::new(sx * r * 0.9, 0.05, 0.0);
        let tip = base + Vec3::new(sx * 0.16, -0.46, 0.04 * (j as f32 - 1.5));
        p.blade(
            base,
            tip,
            Vec3::new(sx * 0.05, 0.0, 0.0),
            0.2,
            pick(&furs, j + row),
        );
    }
    // Knee guard: a gold plate facing the bend with a vermilion boss.
    let face = Vec3::new(0.0, 0.0, bend.z.signum());
    let plate = knee + face * 0.3;
    p.block(plate, Vec3::new(0.36, 0.44, 0.1), GOLD);
    p.tube(plate, plate + face * 0.16, 0.13, 0.07, 6, VERM);
    p.tube(
        knee + Vec3::new(sx * 0.3, 0.0, 0.0),
        knee + Vec3::new(sx * 0.4, 0.0, 0.0),
        0.2,
        0.14,
        6,
        GOLD_LO,
    );
    // Cannon with a wrapped cuff.
    p.tube(knee, ankle, 0.31, 0.21, 8, INDIGO);
    let at = |u: f32| knee.lerp(ankle, u);
    let rad = |u: f32| 0.31 + (0.21 - 0.31) * u;
    p.tube(
        at(0.22),
        at(0.62),
        rad(0.22) + 0.045,
        rad(0.62) + 0.045,
        8,
        VERM,
    );
    p.tube(
        at(0.59),
        at(0.66),
        rad(0.59) + 0.06,
        rad(0.66) + 0.06,
        6,
        GOLD,
    );
    // Fetlock ring and feathered fur.
    p.tube(
        ankle + Vec3::new(0.0, 0.1, 0.0),
        ankle - Vec3::new(0.0, 0.05, 0.0),
        0.24,
        0.26,
        6,
        GOLD_LO,
    );
    for j in 0..6 {
        let a = TAU * j as f32 / 6.0 + 0.4 * row as f32;
        let (s, c) = a.sin_cos();
        let base = ankle + Vec3::new(0.22 * s, 0.0, 0.22 * c);
        let tip = base + Vec3::new(0.12 * s, -0.36, 0.12 * c + 0.03);
        p.spike(
            base,
            tip,
            Vec3::new(c, 0.0, -s),
            0.12,
            if j % 2 == 0 { FROST } else { COBALT },
        );
    }
    // Cloven hoof.
    let sole = ankle.y - 0.44;
    let hoof_b = Vec3::new(ankle.x, sole, ankle.z + 0.1);
    let hoof_t = Vec3::new(ankle.x, sole + 0.27, ankle.z + 0.1);
    p.tube(hoof_b, hoof_t, 0.36, 0.27, 8, BONE);
    p.tube(
        hoof_t,
        hoof_t + Vec3::new(0.0, 0.06, 0.0),
        0.3,
        0.3,
        6,
        GOLD,
    );
    p.block(
        Vec3::new(ankle.x, sole + 0.1, ankle.z + 0.36),
        Vec3::new(0.05, 0.2, 0.14),
        NIGHT,
    );
}

// ---------------------------------------------------------------------------
// Saddle drapery: a quilted shell over the back, woodblock diamonds, hem
// pendants and swinging tassels.
// ---------------------------------------------------------------------------

const DRAPE_Z0: f32 = -1.75;
const DRAPE_Z1: f32 = 1.10;
const DRAPE_TH: f32 = 1.745;
const DRAPE_OFF: f32 = 0.09;

fn draw_drape(p: &mut Pen, body: &Surf, t: f32) {
    let cells = 14usize;
    let zs: Vec<f32> = (0..=cells)
        .map(|i| DRAPE_Z0 + (DRAPE_Z1 - DRAPE_Z0) * i as f32 / cells as f32)
        .collect();
    p.shell(body, &zs, (-DRAPE_TH, DRAPE_TH), 16, DRAPE_OFF, &|i, k| {
        drape_ink(i, k, cells)
    });
    // Concentric diamonds, drawn as decals so the edges stay crisp.
    let zc = 0.5 * (DRAPE_Z0 + DRAPE_Z1);
    let layers: [(f32, f32, Ink); 6] = [
        (1.02, 0.66, GOLD),
        (0.88, 0.56, VERM_DK),
        (0.72, 0.45, IVORY),
        (0.56, 0.35, VERM),
        (0.40, 0.25, GOLD_HI),
        (0.24, 0.14, VERM_DK),
    ];
    for &sx in &[-1.0f32, 1.0] {
        let tc = sx * 0.98;
        for (n, &(hz, ht, ink)) in layers.iter().enumerate() {
            let off = DRAPE_OFF + 0.025 + 0.012 * n as f32;
            let pts = [(zc + hz, tc), (zc, tc + ht), (zc - hz, tc), (zc, tc - ht)];
            p.decal(body, &pts, off, ink);
        }
        // Corner wedges either side of the diamond.
        for (dz, ink) in [(-1.0f32, GOLD_LO), (1.0, GOLD_LO)] {
            let z0 = zc + dz * 1.08;
            let pts = [
                (z0, tc - 0.5),
                (z0 + dz * 0.12, tc),
                (z0, tc + 0.5),
                (z0 + dz * 0.04, tc),
            ];
            p.decal(body, &pts, DRAPE_OFF + 0.03, ink);
        }
    }
    // Hem band, pendants and tassels.
    for &sx in &[-1.0f32, 1.0] {
        let th = sx * DRAPE_TH;
        let edge: Vec<Vec3> = zs
            .iter()
            .map(|&z| body.pt(z, th, DRAPE_OFF + 0.01))
            .collect();
        let drop = Vec3::new(0.05 * sx, -0.12, 0.0);
        let out = Vec3::new(sx, 0.0, 0.0);
        for (j, (&a, &b)) in edge.iter().zip(edge.iter().skip(1)).enumerate() {
            let band = if j % 2 == 0 { GOLD } else { GOLD_LO };
            p.quad(a, a + drop, b + drop, b, band);
            let mid = (a + b) * 0.5;
            let tip = mid + Vec3::new(0.12 * sx, -0.78, 0.0);
            let ink = if j % 2 == 0 { VERM } else { VERM_DK };
            p.tri_n(a + drop, b + drop, tip, out, ink);
            let inner = mid + Vec3::new(0.1 * sx, -0.5, 0.0);
            let w = (b - a) * 0.2;
            let lift = Vec3::new(0.014 * sx, 0.0, 0.0);
            p.tri_n(
                inner - w + lift,
                inner + w + lift,
                inner + Vec3::new(0.016 * sx, -0.2, 0.0),
                out,
                if j % 2 == 0 { GOLD } else { IVORY },
            );
            if j % 3 == 0 {
                let style = usize::from(j % 6 != 0);
                tassel(p, tip, 0.36, t, 0.9 * j as f32 + sx, style);
            }
        }
    }
    // Bronze bosses and gold studs.
    for &sx in &[-1.0f32, 1.0] {
        let th = sx * 0.98;
        let c = body.pt(zc, th, DRAPE_OFF + 0.08);
        let n = body.nrm(zc, th);
        p.tube(c, c + n * 0.12, 0.17, 0.09, 8, BRONZE_HI);
        p.tube(c + n * 0.12, c + n * 0.15, 0.07, 0.04, 6, GOLD_HI);
        for (dz, dth) in [(1.18f32, 0.0f32), (-1.18, 0.0), (0.0, 0.78), (0.0, -0.78)] {
            let q = body.pt(zc + dz, th + dth, DRAPE_OFF + 0.03);
            let qn = body.nrm(zc + dz, th + dth);
            p.orient(
                q + qn * 0.02,
                Vec3::splat(0.14),
                Quat::from_rotation_arc(Vec3::Y, qn) * Quat::from_rotation_y(0.78),
                GOLD_HI,
            );
        }
    }
    // Crescent finial on top of the saddle.
    let top = body.pt(zc, 0.0, DRAPE_OFF + 0.03);
    let mut prev: Option<Vec3> = None;
    let steps = 7;
    for i in 0..=steps {
        let ang = -0.3 + (PI + 0.6) * i as f32 / steps as f32;
        let pt = top + Vec3::new(0.0, 0.34 + 0.3 * ang.sin(), 0.3 * ang.cos());
        if let Some(q) = prev {
            p.tube(q, pt, 0.045, 0.045, 5, GOLD_HI);
        }
        prev = Some(pt);
    }
    p.tube(top, top + Vec3::new(0.0, 0.34, 0.0), 0.11, 0.06, 6, GOLD);
    p.tube(
        top + Vec3::new(0.0, 0.34, 0.0),
        top + Vec3::new(0.0, 0.46, 0.0),
        0.07,
        0.03,
        6,
        MOON,
    );
}

fn drape_ink(i: usize, k: usize, cells: usize) -> Ink {
    // Gold borders at the front and back, with a dark inner line.
    if i == 0 || i + 1 == cells {
        return GOLD;
    }
    if i == 1 || i + 2 == cells {
        return VERM_DK;
    }
    // Hem edge columns.
    if k == 0 || k == 15 {
        return GOLD;
    }
    // Dorsal stripe along the spine.
    if k == 7 || k == 8 {
        return if i % 3 == 1 { IVORY } else { GOLD };
    }
    if i.is_multiple_of(2) { VERM } else { VERM_HI }
}

/// A swinging cord with a bead and a two-tone tassel skirt.
fn tassel(p: &mut Pen, anchor: Vec3, len: f32, t: f32, phase: f32, style: usize) {
    let ax = 0.13 * (t * 1.5 + phase).sin() + 0.03 * (t * 0.7 + phase * 1.7).sin();
    let az = 0.10 * (t * 1.2 + phase * 0.6).sin();
    let mut q = p.sub(anchor, rot_xz(ax, az));
    let a = anchor;
    let bead = a - Vec3::new(0.0, len * 0.45, 0.0);
    let end = a - Vec3::new(0.0, len, 0.0);
    q.tube(a, bead, 0.02, 0.02, 3, GOLD_LO);
    q.tube(
        bead,
        bead - Vec3::new(0.0, 0.1, 0.0),
        0.07,
        0.07,
        4,
        if style == 0 { IVORY } else { GOLD_HI },
    );
    let skirt = if style == 0 { VERM } else { GOLD };
    let skirt2 = if style == 0 { GOLD } else { VERM };
    q.spike(bead - Vec3::new(0.0, 0.08, 0.0), end, Vec3::X, 0.1, skirt);
    q.spike(
        bead - Vec3::new(0.0, 0.08, 0.0),
        end + Vec3::new(0.0, 0.03, 0.0),
        Vec3::Z,
        0.09,
        skirt2,
    );
}

// ---------------------------------------------------------------------------
// Mane, fur and tufts.
// ---------------------------------------------------------------------------

fn draw_mane(p: &mut Pen, body: &Surf, t: f32, breath: f32) {
    let furs = [NIGHT, INDIGO, COBALT, INDIGO, FROST];
    // Rows of tufts measured as an angle from the spine: (angle, length, width).
    let rows: [(f32, f32, f32); 6] = [
        (0.0, 0.95, 0.32),
        (0.45, 0.88, 0.30),
        (0.90, 0.80, 0.28),
        (1.35, 0.70, 0.26),
        (1.80, 0.60, 0.24),
        (2.25, 0.52, 0.22),
    ];
    // Shoulder mane (in front of the saddle) and rump cascade (behind it).
    // `sweep` is how strongly tufts lie backwards; `fall` how much they hang.
    let groups: [(f32, f32, usize, f32, f32); 2] =
        [(2.05, 1.15, 5, 0.9, 0.25), (-1.85, -2.6, 5, 1.0, 0.4)];
    let mut seed = 7u32;
    for &(z_from, z_to, n, sweep, fall) in &groups {
        for (ri, &(th0, len, w)) in rows.iter().enumerate() {
            let signs: &[f32] = if th0 == 0.0 { &[1.0] } else { &[-1.0, 1.0] };
            for &sg in signs {
                let th = th0 * sg;
                for j in 0..n {
                    seed = seed.wrapping_add(1);
                    let jit = hash(seed);
                    let z =
                        z_from + (z_to - z_from) * (j as f32 + 0.5 * (ri % 2) as f32) / n as f32;
                    let base = body.pt(z, th, -0.05);
                    let nrm = body.nrm(z, th);
                    let flutter = (t * 1.3 + z * 1.7 + th * 2.0).sin() * 0.05 + 0.02 * breath;
                    let hang = fall + 0.45 * th.sin().abs();
                    let dir = (Vec3::new(0.0, -hang, 0.0)
                        + Vec3::new(0.0, 0.0, -sweep)
                        + nrm * (0.5 + 0.12 * jit)
                        + Vec3::new(0.0, flutter, 0.0))
                    .normalize_or_zero();
                    let l = len * (0.85 + 0.3 * jit) * if j % 2 == 0 { 1.0 } else { 0.8 };
                    let tip = base + dir * l;
                    let ink = pick(&furs, ri + j + usize::from(sg > 0.0));
                    if ri < 4 {
                        let bend = Vec3::new(0.0, 0.04 + 0.06 * jit, 0.0) + nrm * 0.05;
                        p.blade(base, tip, bend, w, ink);
                    } else {
                        p.spike(base, tip, nrm.cross(Vec3::Z), w, ink);
                    }
                }
            }
        }
    }
    // Flank and belly fringe below the saddle hem.
    let mut seed = 211u32;
    for &sg in &[-1.0f32, 1.0] {
        for j in 0..10 {
            seed = seed.wrapping_add(1);
            let z = -1.9 + 0.42 * j as f32;
            let jit = hash(seed);
            for (th0, l) in [(2.2f32, 0.6f32), (2.7, 0.5)] {
                let th = th0 * sg;
                let base = body.pt(z, th, -0.04);
                let tip = base + Vec3::new(0.12 * sg, -l * (0.85 + 0.3 * jit), -0.1);
                p.spike(
                    base,
                    tip,
                    Vec3::Z,
                    0.2,
                    pick(&furs, j + usize::from(sg > 0.0)),
                );
            }
        }
    }
    // Chest beard and dewlap below the banner.
    let mut seed = 977u32;
    for j in 0..9 {
        seed = seed.wrapping_add(1);
        let jit = hash(seed);
        let sg = if j % 2 == 0 { -1.0 } else { 1.0 };
        let x = sg * (0.12 + 0.1 * j as f32);
        let base = Vec3::new(x, 1.95 - 0.02 * j as f32, 2.12);
        let sway = 0.04 * (t * 1.1 + j as f32).sin();
        let tip = base
            + Vec3::new(
                sg * 0.1 + sway,
                -(0.7 + 0.1 * jit) * (1.0 - 0.06 * j as f32),
                0.18,
            );
        p.blade(base, tip, Vec3::new(0.0, 0.0, 0.08), 0.15, pick(&furs, j));
    }
}

// ---------------------------------------------------------------------------
// Bells: gold arms, cords and large bronze bells that sway.
// ---------------------------------------------------------------------------

const BELL_Z: f32 = -0.25;

// The loose shell, its timer and the outside paper share one swing.
pub(super) fn rattle(left: f32) -> f32 {
    (23. * RESCUE_TIME * (1. - left)).sin() * left
}

// The incoming bell starts to open before the lead changes. Both bells
// are at the ends of their own swings on that frame, then the old lead
// settles. The practice session starts with just one shoulder raised.
fn bell_swing(d: &Drill, t: f32, hook: Vec3, side: f32, rest: Quat) -> (Quat, f32) {
    let active = side == d.side;
    let weight = if active {
        1.
    } else {
        match d.phase {
            Phase::Recover => ease(1. - (RECOVER - d.time) / 0.57),
            Phase::Windup if t >= RECOVER => 1. - ease(d.time / 0.62),
            _ => 0.,
        }
    };
    let target = d.target(t) - OX;
    let local = target.with_x(side * target.x.abs());
    let out = Quat::from_rotation_arc(Vec3::NEG_Y, (local - hook).normalize_or(Vec3::NEG_Y));
    let left = if active && d.answer == Answer::Loose {
        d.loose / RESCUE
    } else {
        0.
    };
    (rest.slerp(out, weight), left)
}

fn hang(local: Vec3, rest: Vec3, side: f32, meet: f32) -> (Vec3, Quat) {
    let tip = Vec3::new(side * 0.358, -1.05, 0.16);
    let drop = (local - rest).lerp(tip, meet).normalize_or(Vec3::NEG_Y);
    let hook = local - drop * 1.12;
    (hook, Quat::from_rotation_arc(Vec3::NEG_Y, drop))
}

// The same salute as the ceremony, started from the swing the bell already
// has. At zero it is the procession's own hanging line.
fn saluting_bell(d: &Dancer, side: f32, base: Vec3, rest: Quat) -> (Vec3, Quat) {
    if d.meet <= 0. {
        return (base, rest);
    }
    let waist = base + rest * Vec3::NEG_Y * 1.12;
    let salute = MEETING + Vec3::new(side * 0.56, -0.18 * d.bow, 0.);
    let sweep = (PI * d.meet).sin();
    let local = waist.lerp(salute, d.meet) + Vec3::new(side * 1.16, 0., 0.57) * sweep;
    hang(local, base, side, d.meet)
}

// Solve the pivot *from* the simulated waist, leaving that waist in place as
// the mast flexes. Both bell lips cant outwards as they meet in front.
fn travelling_bell(ox: &Ceremony, side: f32, root: Xf, rest: Vec3) -> (Vec3, Quat, f32) {
    let local = root.q.conjugate() * (ox.bell(side) - root.t);
    let (hook, swing) = hang(local, rest, side, ox.meet());
    let left = if ox.side() == side && ox.loose > 0. {
        ox.rescue_fraction()
    } else {
        0.
    };
    (hook, swing, left)
}

// Keep a clue above the waist where the dancer and the rear legs cannot
// hide it. The wide turn stretches the paper out. The checked turn rolls
// the same length of paper into a hook, with the gilt edge on the inside.
fn unfurl(sx: f32, trail: f32, curl: f32) -> (Vec3, Vec3) {
    let angle = 2.74 * curl;
    let (s, c) = (angle * trail).sin_cos();
    let reach = if angle < 0.001 {
        Vec3::X * (sx * trail)
    } else {
        Vec3::new(sx * s, 1. - c, 0.) / angle
    };
    let normal = Vec3::new(-sx * s, c, 0.);
    (reach * 1.66, normal)
}

fn knot(p: &mut Pen, ox: &Ceremony, hook: Vec3, sx: f32, t: f32, hit: Recoil) {
    let active = sx == ox.side();
    let pull = match ox.phase {
        Move::Tell if active => ease(ox.time / 0.5),
        Move::Pivot => {
            let u = ease(ox.time / 0.62);
            if active {
                u
            } else if matches!(ox.departed(), Some((Move::Tell | Move::Charge, ..))) {
                1. - u
            } else {
                0.
            }
        }
        Move::Charge | Move::Sweep if active => 1.,
        Move::Recover | Move::Bow if active => 1. - ease(ox.time / 0.43),
        _ => 0.,
    };
    if pull <= 0.001 {
        return;
    }
    let loose = if active {
        ox.rescue_fraction().sqrt()
    } else {
        0.
    };
    let curl = if active && ox.interrupted {
        match ox.phase {
            Move::Pivot => ease((ox.progress() - 0.18) / 0.57),
            Move::Sweep | Move::Bow | Move::Recover => 1. - loose,
            _ => 0.,
        }
    } else {
        0.
    };
    let draw = if active { ox.cord_draw() } else { 0. };
    let mark = |u: f32| {
        let trail = u * pull * (1. - 0.18 * draw);
        let wave = (u * 7. - t * 4.7).sin();
        let bend = (0.14 * wave * (1. - draw) + hit.silk(u)) * trail;
        let (reach, normal) = unfurl(sx, trail, curl);
        let arc = (0.36 * (PI * trail).sin() + 0.37 * trail) * (1. - curl);
        let origin = hook
            + reach
            + Vec3::new(
                -sx * 0.44 * loose * trail * trail,
                arc + bend - 1.21 * loose * trail * trail,
                (0.53 * curl - 0.16) * trail + 0.21 * bend,
            );
        let flap = normal + Vec3::new(sx * (u - 0.46) * 0.56 * (1. - curl), 0., 1.3 * bend);
        let band = flap * (0.145 * (1. - u * 0.34) * pull);
        (origin, band)
    };
    let (mut a, mut b) = mark(0.);
    let mut edge = a;
    for (i, &code) in b"V*V*V*".iter().enumerate() {
        let (c, d) = mark((i + 1) as f32 / 6.);
        let corners = [a - b, c - d, c + d, a + b].map(|q| p.x.apply(q));
        p.m.letter(corners, VERM_DK.c, 0.56, code, [0, 255]);
        p.quad(a + b, c + d, c + d * 1.22, a + b * 1.22, GOLD_HI.glow(1.02));
        (edge, a, b) = (a, c, d);
    }
    p.tri(
        a + b,
        a + (a - edge).normalize_or_zero() * 0.38 * pull,
        a - b,
        GOLD_HI,
    );
}

fn draw_bells(p: &mut Pen, t: f32, torso: Xf, act: Act<'_>, impact: Recoil, quiet: bool) {
    for &sx in &[-1.0f32, 1.0] {
        let hit = impact.on(sx);
        let phase = if sx > 0.0 { 0.0 } else { 1.9 };
        let arm0 = torso.apply(Vec3::new(sx * 1.05, 3.95, BELL_Z));
        let base = Vec3::new(sx * 2.5, 3.2, BELL_Z);
        let ax = 0.085 * (t * 1.35 + phase).sin() + 0.02 * (t * 2.9 + phase).sin();
        let az = 0.04 * sx * (t * 1.1 + phase * 0.7).sin();
        let rest = rot_xz(ax, az);
        let draw = match act {
            Act::Night(ox) if sx == ox.side() => ox.cord_draw(),
            _ => 0.,
        };
        let (hook, swing, left) = match act {
            Act::Night(ox) => travelling_bell(ox, sx, p.x, torso.apply(base)),
            Act::Practice(d) => {
                let (swing, left) = bell_swing(d, t, base, sx, rest);
                (base, swing, left)
            }
            Act::Rest => (base, rest, 0.),
            Act::Walk(_) => (torso.apply(base), rest, 0.),
            Act::Dance(d) => {
                let sway = rot_xz(0., 0.13 * (d.taps[1] - d.taps[0]));
                let (hook, swing) = saluting_bell(d, sx, torso.apply(base), sway * rest);
                (hook, swing, 0.)
            }
        };
        // The articulated yoke folds forward past the cheeks for the salute.
        // Both pins stay outside the body while the bells meet.
        let meet = match act {
            Act::Night(ox) => {
                knot(p, ox, hook, sx, t, hit);
                Some(ox.meet())
            }
            Act::Dance(d) if d.meet > 0. => Some(d.meet),
            _ => None,
        };
        let arm = if let Some(meet) = meet {
            let elbow = torso
                .apply(base)
                .lerp(Vec3::new(2.22 * sx, 3.18, 2.59), meet);
            p.tube(elbow, hook, 0.069, 0.055, 7, hit.yoke(GOLD, 0.25));
            p.tube(
                elbow - Vec3::Y * 0.09,
                elbow + Vec3::Y * 0.09,
                0.128,
                0.128,
                8,
                hit.yoke(VERM, 0.45),
            );
            elbow
        } else {
            hook
        };
        p.tube(arm0, arm, 0.09, 0.07, 8, hit.yoke(GOLD, 0.76));
        p.tube(
            torso.apply(Vec3::new(sx * 1.75, 3.0, BELL_Z)),
            arm - Vec3::new(sx * 0.12, 0.03, 0.0),
            0.06,
            0.05,
            6,
            hit.yoke(GOLD_LO, 1.),
        );
        p.tube(
            hook + Vec3::new(0.0, 0.0, -0.1),
            hook + Vec3::new(0.0, 0.0, 0.1),
            0.13,
            0.13,
            8,
            hit.yoke(GOLD_HI, 0.),
        );
        p.tube(
            hook + Vec3::new(0.0, 0.0, 0.1),
            hook + Vec3::new(0.0, 0.0, 0.15),
            0.07,
            0.04,
            6,
            VERM,
        );
        // The little brass runner slides down both cords together. The
        // bronze itself stays at the scored waist until an actual ring.
        let mut b = p.sub(hook, swing * hit.shell());
        if draw > 0. {
            let at = hook - Vec3::Y * (0.09 + 0.21 * draw);
            b.tube(
                at - Vec3::Z * 0.124,
                at + Vec3::Z * 0.124,
                0.044,
                0.044,
                5,
                GOLD_HI.glow(1.32),
            );
        }
        // A graze leaves one cord slack even at the zero crossing of
        // the rattle. Let the lip level again before the rescue expires.
        let cant = sx * 0.24 * ease(left / 0.14);
        let amplitude = if matches!(act, Act::Practice(_)) {
            0.22
        } else {
            0.29
        };
        let wobble = amplitude * rattle(left) * if quiet { 0.27 } else { 1. };
        bell(&mut b, hook, t, phase, [wobble, cant], hit);
    }
}

// Keep each facet and its ink on one meridian of the shell. Deriving a
// fresh perpendicular from the world axis on each frame turns the engraving
// by a fraction of a revolution whenever the hanging axis crosses vertical.
fn band(
    p: &mut Pen,
    crown: Vec3,
    [(top, ra), (bottom, rb)]: [(f32, f32); 2],
    sides: usize,
    ink: Ink,
    engraved: bool,
) {
    let top = p.x.apply(crown - Vec3::Y * top);
    let bottom = p.x.apply(crown - Vec3::Y * bottom);
    let mut from = p.x.q * Vec3::X;
    for i in 0..sides {
        let (s, c) = (TAU * ((i + 1) % sides) as f32 / sides as f32).sin_cos();
        let to = p.x.q * Vec3::new(c, 0., s);
        let (a, b) = (top + from * ra, top + to * ra);
        let (c, d) = (bottom + to * rb, bottom + from * rb);
        if engraved {
            p.m.letter([a, b, c, d], ink.c, ink.g, b"Oo"[i % 2], [0, 255]);
        } else {
            p.m.quad(a, b, c, d, ink.c, ink.g);
        }
        p.m.tri(top, b, a, ink.c, ink.g);
        p.m.tri(bottom, d, c, ink.c, ink.g);
        from = to;
    }
}

/// During a sweep or bow the player sees directly up the bronze throat.
/// Turn the metal back on itself and hang the clapper inside that cavity.
fn mouth(p: &mut Pen, crown: Vec3, hit: Recoil) {
    let at = |dy| crown - Vec3::Y * dy;
    let mut profile = [
        (0.81, 0.56, BRONZE_HI),
        (0.93, 0.69, GOLD_HI),
        (0.99, 0.702, BRONZE_HI),
        (1.00, 0.70, GOLD),
        (1.07, 0.72, GOLD_HI),
        (1.07, 0.631, BRONZE_LO),
        (0.96, 0.563, Ink::new(0x31172a, 0.07)),
        (0.834, 0.47, NIGHT),
    ];
    // The underside of the rim and the throat stay in shadow.
    for (depth, _, ink) in &mut profile[..5] {
        *ink = hit.burnished(*ink, *depth);
    }
    for i in 0..16 {
        let edge = |j: usize| {
            let (s, c) = (j as f32 * TAU / 16.).sin_cos();
            Vec3::new(c, 0., s)
        };
        let a = edge(i);
        let b = edge((i + 1) % 16);
        for pair in profile.windows(2) {
            let (y, r, ink) = pair[0];
            let (h, s, _) = pair[1];
            p.quad(
                at(y) + a * r,
                at(y) + b * r,
                at(h) + b * s,
                at(h) + a * s,
                ink,
            );
        }
    }
    band(p, crown, [(0.824, 0.48), (0.84, 0.47)], 16, NIGHT, false);
    band(p, crown, [(0.84, 0.16), (0.88, 0.11)], 8, GOLD_LO, false);
}

fn bell(support: &mut Pen, hook: Vec3, t: f32, phase: f32, [wobble, cant]: [f32; 2], hit: Recoil) {
    // A loose bell rocks around the scoring waist. The top of each cord stays
    // at the hook while the other end follows the tilting crown.
    let waist = hook - Vec3::Y * 1.12;
    let loose = Xf::root(Vec3::ZERO).pivot(waist, rot_xz(wobble, cant + 0.27 * wobble));
    let crown = hook - Vec3::new(0.0, 0.42, 0.0);
    // Two vermilion cords and a gold loop.
    for dz in [-0.12f32, 0.12] {
        support.tube(
            hook + Vec3::new(0.0, -0.1, dz * 0.4),
            loose.apply(crown + Vec3::new(0.0, 0.03, dz)),
            0.025,
            0.025,
            4,
            VERM,
        );
    }
    let b = &mut support.sub(waist, loose.q);
    band(b, crown, [(-0.02, 0.1), (0.07, 0.15)], 8, GOLD_HI, false);
    // Bell profile (y below crown, radius): shoulder, waist, flare and lip.
    let prof: [(f32, f32, Ink); 4] = [
        (0.10, 0.28, BRONZE_HI),
        (0.28, 0.42, BRONZE),
        (0.55, 0.44, BRONZE_HI),
        (0.82, 0.56, BRONZE),
    ];
    let mut prev = (0.0f32, 0.12f32);
    for (row, &(dy, r, ink)) in prof.iter().enumerate() {
        let ink = hit.burnished(ink, dy);
        band(
            b,
            crown,
            [(prev.0 - 0.01, prev.1), (dy, r)],
            10,
            ink,
            row == 3,
        );
        prev = (dy, r);
    }
    mouth(b, crown, hit);
    // Dark engraved bands hold the silhouette when the rim is lit.
    for (dy, r) in [(0.36f32, 0.47f32), (0.74, 0.57)] {
        band(
            b,
            crown,
            [(dy, r), (dy + 0.06, r + 0.012)],
            10,
            BRONZE_LO,
            false,
        );
    }
    // Lotus petals around the shoulder and the lip.
    for j in 0..8 {
        let a = TAU * j as f32 / 8.0 + 0.2;
        let (s, c) = a.sin_cos();
        let base = crown + Vec3::new(0.4 * s, -0.27, 0.4 * c);
        let tip = crown + Vec3::new(0.47 * s, -0.62, 0.47 * c);
        b.spike(base, tip, Vec3::new(c, 0.0, -s), 0.12, GOLD);
    }
    for j in 0..5 {
        let a = TAU * j as f32 / 5.0 + 0.5;
        let (s, c) = a.sin_cos();
        let base = crown + Vec3::new(0.56 * s, -0.84, 0.56 * c);
        let tip = crown + Vec3::new(0.7 * s, -1.0, 0.7 * c);
        b.spike(base, tip, Vec3::new(c, 0.0, -s), 0.15, BRONZE_LO);
    }
    // The tongue is hinged inside the throat. Its weight first resists the
    // swinging shell, then carries the knot past the returning rim.
    let hinge = crown - Vec3::Y * 0.88;
    let lip = crown - Vec3::Y * 1.05;
    let ang = 0.18 * (t * 1.35 + phase - 0.9).sin() - wobble * 1.45;
    let mut c = b.sub(hinge, rot_xz(ang, 0.) * hit.tongue());
    band(&mut c, hinge, [(0., 0.04), (0.33, 0.03)], 6, GOLD_LO, false);
    band(&mut c, lip, [(0.16, 0.09), (0.28, 0.07)], 6, IVORY, false);
    let knot = lip - Vec3::Y * 0.26;
    let flutter = 0.045 * (t * 2.1 + phase).sin();
    let bend = Vec3::new(-flutter, 0., 0.18 * hit.silk(0.19));
    let draw = Vec3::new(flutter, 0., 0.30 * hit.silk(0.86));
    c.leaf(
        knot,
        knot - Vec3::Y * 0.34 + draw,
        Vec3::X,
        bend,
        0.13,
        VERM,
    );
    c.leaf(
        knot,
        knot - Vec3::Y * 0.31 + draw * 0.7,
        Vec3::Z,
        bend,
        0.10,
        GOLD,
    );
}

// ---------------------------------------------------------------------------
// Tail: a chain of segments that follow each other.
// ---------------------------------------------------------------------------

fn draw_tail(p: &mut Pen, t: f32) {
    let seg = [
        (Vec3::new(0.0, 2.95, -2.62), Vec3::new(0.0, 2.5, -2.9)),
        (Vec3::new(0.0, 2.5, -2.9), Vec3::new(0.0, 2.0, -3.0)),
        (Vec3::new(0.0, 2.0, -3.0), Vec3::new(0.0, 1.5, -3.04)),
        (Vec3::new(0.0, 1.5, -3.04), Vec3::new(0.0, 1.0, -3.04)),
    ];
    let base = p.x;
    let mut cur = base;
    for (i, &(a, b)) in seg.iter().enumerate() {
        let f = i as f32;
        let yaw = 0.1 * (t * 0.8 - f * 0.55).sin() * (1.0 + 0.3 * f);
        let swing = 0.05 * (t * 0.6 - f * 0.4 + 1.0).sin();
        cur = cur.pivot(a, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(swing));
        let mut q = p.with(cur);
        let r0 = 0.2 - 0.03 * f;
        let r1 = 0.2 - 0.03 * (f + 1.0);
        q.tube(a, b, r0, r1, 8, if i % 2 == 0 { INDIGO } else { NIGHT });
        // Gold tail rings.
        if i == 1 || i == 3 {
            q.tube(
                a.lerp(b, 0.5),
                a.lerp(b, 0.62),
                r0 * 0.9 + 0.05,
                r0 * 0.9 + 0.05,
                8,
                GOLD,
            );
        }
        if i == 0 {
            q.tube(a, a + (b - a) * 0.2, 0.26, 0.24, 8, VERM);
        }
        // Side tufts.
        for &sg in &[-1.0f32, 1.0] {
            let mid = a.lerp(b, 0.55) + Vec3::new(sg * r0 * 0.8, 0.0, 0.0);
            q.blade(
                mid,
                mid + Vec3::new(sg * 0.22, -0.28, -0.1),
                Vec3::new(sg * 0.04, 0.0, 0.0),
                0.12,
                pick(&[COBALT, FROST], i + usize::from(sg > 0.0)),
            );
        }
        if i == 3 {
            let end = b;
            for j in 0..9 {
                let ang = TAU * j as f32 / 9.0;
                let (s, c) = ang.sin_cos();
                let tip = end + Vec3::new(0.32 * s, -0.5 - 0.1 * (j % 3) as f32, 0.16 * c - 0.1);
                q.blade(
                    end + Vec3::new(0.05 * s, 0.1, 0.05 * c),
                    tip,
                    Vec3::new(0.1 * s, 0.0, 0.1 * c),
                    0.17,
                    pick(&[NIGHT, INDIGO, COBALT, FROST], j),
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Streamers: ribbons that flow back from the rear of the saddle.
// ---------------------------------------------------------------------------

fn draw_streamers(p: &mut Pen, body: &Surf, t: f32, cloth: f32) {
    let segs = 8usize;
    // (side, angle from spine, width, length, ink, phase)
    let ribbons: [(f32, f32, f32, f32, Ink, f32); 4] = [
        (-1.0, 0.4, 0.22, 1.7, VERM, 0.0),
        (1.0, 0.4, 0.22, 1.7, VERM, 1.7),
        (-1.0, 0.85, 0.14, 1.45, GOLD, 3.1),
        (1.0, 0.85, 0.14, 1.45, GOLD, 4.4),
    ];
    for &(sg, th, w, len, ink, ph) in &ribbons {
        let a = body.pt(DRAPE_Z0 + 0.12, sg * th, DRAPE_OFF + 0.03);
        let across = Vec3::new(sg * 0.5, 0.86, 0.0);
        let path = |s: f32| -> Vec3 {
            let wave = (t * 2.1 - s * 5.0 + ph).sin();
            let wave2 = (t * 2.7 - s * 4.0 + ph * 1.3).sin();
            Vec3::new(
                a.x + sg * 0.55 * s + 0.2 * s * wave,
                a.y + 0.5 * s - 1.1 * s * s + 0.1 * s * wave2 + 0.41 * s * s * cloth,
                a.z - len * s,
            )
        };
        let mut prev = [a - across * w, a + across * w];
        for i in 1..=segs {
            let s = i as f32 / segs as f32;
            let c = path(s);
            let k = w * (1.0 - 0.45 * s);
            let cur = [c - across * k, c + across * k];
            let tone = if i % 2 == 0 {
                ink
            } else {
                ink.glow(ink.g + 0.1)
            };
            if i == segs {
                let tip = c + Vec3::new(0.0, -0.16, -0.12);
                p.tri(prev[0], prev[1], tip, GOLD_HI);
            } else {
                p.quad(prev[0], prev[1], cur[1], cur[0], tone);
            }
            prev = cur;
        }
    }
}

// ---------------------------------------------------------------------------
// Breast banner hung from the collar.
// ---------------------------------------------------------------------------

fn draw_banner(p: &mut Pen, t: f32, breath: f32, cloth: f32) {
    let top = Vec3::new(0.0, 2.5, 2.46);
    let sway = 0.035 * (t * 0.9).sin() + 0.015 * breath;
    // The chest stops the fabric swinging inward on a sharp recoil.
    let mut b = p.sub(
        top,
        rot_xz(
            0.05 * (t * 0.8 + 1.0).sin() + 0.02 * breath - 0.24 * cloth.abs(),
            sway,
        ),
    );
    let n = Vec3::Z;
    let w = 0.62;
    let z = top.z;
    // Gold border plate behind, then vermilion cloth, ivory diamond, boss.
    b.quad_n(
        [
            Vec3::new(-w - 0.07, top.y, z - 0.01),
            Vec3::new(w + 0.07, top.y, z - 0.01),
            Vec3::new(w + 0.07, top.y - 0.9, z - 0.01),
            Vec3::new(-w - 0.07, top.y - 0.9, z - 0.01),
        ],
        n,
        GOLD,
    );
    b.tri_n(
        Vec3::new(-w - 0.07, top.y - 0.9, z - 0.01),
        Vec3::new(w + 0.07, top.y - 0.9, z - 0.01),
        Vec3::new(0.0, top.y - 1.5, z - 0.01),
        n,
        GOLD,
    );
    b.quad_n(
        [
            Vec3::new(-w, top.y, z),
            Vec3::new(w, top.y, z),
            Vec3::new(w, top.y - 0.9, z),
            Vec3::new(-w, top.y - 0.9, z),
        ],
        n,
        VERM,
    );
    b.tri_n(
        Vec3::new(-w, top.y - 0.9, z),
        Vec3::new(w, top.y - 0.9, z),
        Vec3::new(0.0, top.y - 1.4, z),
        n,
        VERM_DK,
    );
    let c = Vec3::new(0.0, top.y - 0.62, z + 0.012);
    b.quad_n(
        [
            c + Vec3::new(0.0, 0.34, 0.0),
            c + Vec3::new(0.3, 0.0, 0.0),
            c + Vec3::new(0.0, -0.34, 0.0),
            c + Vec3::new(-0.3, 0.0, 0.0),
        ],
        n,
        GOLD_HI,
    );
    b.quad_n(
        [
            c + Vec3::new(0.0, 0.22, 0.012),
            c + Vec3::new(0.19, 0.0, 0.012),
            c + Vec3::new(0.0, -0.22, 0.012),
            c + Vec3::new(-0.19, 0.0, 0.012),
        ],
        n,
        IVORY,
    );
    b.tube(
        c + Vec3::new(0.0, 0.0, 0.01),
        c + Vec3::new(0.0, 0.0, 0.09),
        0.1,
        0.05,
        8,
        VERM_HI,
    );
    for (i, x) in [-0.45f32, 0.0, 0.45].iter().enumerate() {
        let y = if i == 1 { top.y - 1.5 } else { top.y - 0.96 };
        tassel(&mut b, Vec3::new(*x, y, z), 0.3, t, 1.7 * i as f32, i % 2);
    }
    // Gold chain across the top.
    b.tube(
        Vec3::new(-w - 0.1, top.y, z),
        Vec3::new(w + 0.1, top.y, z),
        0.06,
        0.06,
        6,
        GOLD_HI,
    );
}

// ---------------------------------------------------------------------------
// Head: lofted ox face with paint, circlet, eyes, ears, horns and lanterns.
// ---------------------------------------------------------------------------

fn head_surf() -> Surf {
    Surf { s: HEAD.to_vec() }
}

fn draw_head(p: &mut Pen, t: f32, breath: f32, motion: Gesture, wary: Option<f32>) {
    let yaw = 0.07 * (t * 0.33).sin() + 0.03 * (t * 0.81 + 1.3).sin() + motion.yaw;
    let pitch = 0.03 * (t * 0.52 + 0.4).sin() + 0.012 * breath + motion.nod;
    let mut h = p.sub(HEAD_PIVOT, Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0));
    let s = head_surf();
    let zs = s.zs();
    h.shell(&s, &zs, (0.0, TAU), HEAD_SIDES, 0.0, &|i, k| {
        if i >= 4 {
            if k % 2 == 0 {
                BONE
            } else {
                Ink::new(0xc9b98e, 0.12)
            }
        } else if (5..=7).contains(&k) {
            COBALT
        } else if k % 2 == 0 {
            NIGHT
        } else {
            INDIGO
        }
    });
    let inside = Vec3::new(0.0, 3.0, 2.6);
    if let (Some(a), Some(b)) = (zs.first(), zs.last()) {
        h.cap(&s, *a, HEAD_SIDES, inside, NIGHT);
        h.cap(&s, *b, HEAD_SIDES, inside, BONE);
    }
    face_paint(&mut h, &s);
    eyes(&mut h, t, motion.flinch);
    ears(&mut h, t, wary, motion);
    nose(&mut h, &s, t);
    horns(&mut h, t, motion.nod);
    head_fur(&mut h, &s, t);
}

fn face_paint(h: &mut Pen, s: &Surf) {
    // Ivory blaze from forehead to muzzle with gold lozenges.
    let blaze = [2.34, 2.6, 2.95, 3.22, 3.4];
    h.shell(s, &blaze, (-0.2, 0.2), 2, 0.025, &|i, _| {
        if i == 1 { GOLD } else { IVORY }
    });
    // Circlet and thin ivory border.
    h.shell(s, &[2.5, 2.62], (-1.9, 1.9), 10, 0.05, &|_, _| GOLD);
    h.shell(s, &[2.62, 2.66], (-1.9, 1.9), 10, 0.052, &|_, _| IVORY);
    h.shell(s, &[2.46, 2.5], (-1.9, 1.9), 10, 0.048, &|_, k| {
        if k % 2 == 0 { VERM } else { VERM_DK }
    });
    // Moon gem on the circlet.
    h.decal(
        s,
        &[(2.34, 0.0), (2.56, 0.3), (2.78, 0.0), (2.56, -0.3)],
        0.075,
        GOLD_HI,
    );
    h.decal(
        s,
        &[(2.43, 0.0), (2.56, 0.14), (2.69, 0.0), (2.56, -0.14)],
        0.095,
        MOON,
    );
    // Muzzle band.
    h.shell(s, &[3.26, 3.34], (0.0, TAU), HEAD_SIDES, 0.035, &|_, k| {
        if k % 3 == 0 { GOLD_HI } else { GOLD }
    });
    h.shell(s, &[3.34, 3.37], (0.0, TAU), HEAD_SIDES, 0.04, &|_, _| VERM);
    // Vermilion muzzle stripes.
    for th in [-1.1f32, -0.5, 0.5, 1.1] {
        h.shell(s, &[3.04, 3.5], (th - 0.07, th + 0.07), 1, 0.03, &|_, _| {
            VERM
        });
    }
    // Cheek paint: stacked chevrons.
    for &sg in &[-1.0f32, 1.0] {
        let zs = [2.5, 2.68, 2.86, 3.04, 3.22];
        h.shell(
            s,
            &zs,
            (sg * 0.95, sg * 1.95),
            4,
            0.03,
            &|i, k| match (i + k) % 3 {
                0 => VERM,
                1 => GOLD,
                _ => VERM_DK,
            },
        );
    }
}

fn eyes(h: &mut Pen, t: f32, flinch: f32) {
    let blink = pulse(t, 5.3, 4.9, 0.32)
        .max(pulse(t, 8.9, 2.4, 0.28))
        .max(flinch);
    let open = 1.0 - 0.94 * blink;
    for &sg in &[-1.0f32, 1.0] {
        let n = Vec3::new(sg * 0.62, 0.12, 0.78).normalize();
        let e1 = Vec3::Y.cross(n).normalize_or_zero();
        let e2 = n.cross(e1);
        let c = Vec3::new(sg * 0.6, 3.22, 2.8) + n * 0.03;
        // Almond with a slight upward sweep at the outer corner.
        let almond = |w: f32, ht: f32, lift: f32| -> [Vec3; 4] {
            [
                c + e1 * (-w) + e2 * (-0.03 * w) + n * lift,
                c + e1 * (-0.15 * w) + e2 * (ht * open) + n * lift,
                c + e1 * w + e2 * (0.06 * w) + n * lift,
                c + e1 * (0.1 * w) + e2 * (-ht * 0.8 * open) + n * lift,
            ]
        };
        // Gold rim, dark lid shadow, bright iris, slit pupil.
        h.quad_n(almond(0.3, 0.18, 0.0), n, GOLD);
        h.quad_n(almond(0.26, 0.14, 0.012), n, NIGHT);
        h.quad_n(almond(0.2, 0.11, 0.024), n, EYE);
        let slit = [
            c + e2 * (0.1 * open) + n * 0.034,
            c + e1 * 0.03 + n * 0.034,
            c + e2 * (-0.1 * open) + n * 0.034,
            c - e1 * 0.03 + n * 0.034,
        ];
        h.quad_n(slit, n, NIGHT);
        // Heavy gold-lined brow above the eye.
        let b0 = c + e1 * (-0.3) + e2 * 0.16;
        let b1 = c + e1 * (-0.05) + e2 * 0.27 + n * 0.03;
        let b2 = c + e1 * 0.32 + e2 * 0.17;
        h.tube(b0, b1, 0.05, 0.06, 6, GOLD_HI);
        h.tube(b1, b2, 0.06, 0.04, 6, GOLD_HI);
    }
}

fn ears(h: &mut Pen, t: f32, wary: Option<f32>, motion: Gesture) {
    // Include the chest. Once the whole body follows a feint the neck
    // alone can be almost straight, or even counter-rotated.
    let gaze = motion.torso.q * Quat::from_rotation_y(motion.yaw) * Vec3::Z;
    for (idx, &sg) in [-1.0f32, 1.0].iter().enumerate() {
        let flick = pulse(t, if idx == 0 { 7.3 } else { 9.7 }, 1.0, 0.7) * 0.4
            + 0.03 * (t * 0.9 + idx as f32 * 2.0).sin();
        let base = Vec3::new(sg * 0.82, 3.2, 2.3);
        // Prick the listening ear towards the chosen lane, and pin both
        // on compression. A distrustful ear remains folded on the rematch.
        let listen = (gaze.x * sg * 3.).clamp(-1., 1.);
        let fold = if wary == Some(sg) {
            1.02
        } else {
            (flick - 0.45 * listen + 0.68 * motion.flinch).min(0.86)
        };
        let mut e = h.sub(base, rot_xz(0.0, -sg * fold));
        let tip = base + Vec3::new(sg * 0.9, -0.05, -0.1);
        let face = Vec3::new(0.0, 1.0, 0.25);
        // Dark leaf with a vermilion lining and a gold edge.
        e.leaf(base, tip, face, Vec3::new(0.0, 0.03, 0.0), 0.27, INDIGO);
        e.leaf(
            base + Vec3::new(0.0, 0.0, 0.05),
            tip + Vec3::new(-sg * 0.14, 0.0, 0.05),
            face,
            Vec3::new(0.0, 0.03, 0.0),
            0.17,
            VERM,
        );
        e.tube(
            base + Vec3::new(sg * 0.08, 0.24, 0.02),
            tip + Vec3::new(-sg * 0.02, 0.02, 0.0),
            0.03,
            0.015,
            4,
            GOLD_HI,
        );
        // Earring.
        let hang = base.lerp(tip, 0.55) + Vec3::new(0.0, -0.2, 0.05);
        e.tube(
            hang,
            hang - Vec3::new(0.0, 0.2, 0.0),
            0.02,
            0.02,
            4,
            GOLD_LO,
        );
        e.tube(
            hang - Vec3::new(0.0, 0.18, 0.0),
            hang - Vec3::new(0.0, 0.32, 0.0),
            0.08,
            0.05,
            6,
            GOLD_HI,
        );
    }
}

fn nose(h: &mut Pen, s: &Surf, t: f32) {
    let zend = s.s.last().map_or(3.5, |x| x.z);
    let cy = s.s.last().map_or(2.55, |x| x.cy);
    for &sg in &[-1.0f32, 1.0] {
        h.block(
            Vec3::new(sg * 0.12, cy + 0.0, zend + 0.012),
            Vec3::new(0.1, 0.07, 0.02),
            VERM_DK,
        );
    }
    // Gold septum ring.
    let c = Vec3::new(0.0, cy - 0.04, zend + 0.03);
    let ang = 0.1 * (t * 1.3).sin();
    let mut r = h.sub(c + Vec3::new(0.0, 0.1, 0.0), rot_xz(ang, 0.0));
    let steps = 10;
    for i in 0..steps {
        let a0 = TAU * i as f32 / steps as f32;
        let a1 = TAU * (i + 1) as f32 / steps as f32;
        let q = |a: f32| c + Vec3::new(0.14 * a.cos(), -0.1 + 0.15 * a.sin(), 0.0);
        r.tube(q(a0), q(a1), 0.025, 0.025, 4, GOLD_HI);
    }
    r.tube(
        c + Vec3::new(0.0, -0.26, 0.0),
        c + Vec3::new(0.0, -0.31, 0.0),
        0.05,
        0.04,
        6,
        VERM_HI,
    );
}

fn horns(h: &mut Pen, t: f32, nod: f32) {
    for (idx, &sg) in [-1.0f32, 1.0].iter().enumerate() {
        let p0 = Vec3::new(sg * 0.62, 3.7, 2.4);
        let p1 = Vec3::new(sg * 1.8, 3.95, 2.1);
        let p2 = Vec3::new(sg * 3.0, 4.3, 2.2);
        let p3 = Vec3::new(sg * 2.35, 5.05, 3.0);
        let bez = |u: f32| -> Vec3 {
            let v = 1.0 - u;
            p0 * (v * v * v) + p1 * (3.0 * v * v * u) + p2 * (3.0 * v * u * u) + p3 * (u * u * u)
        };
        let segs = 10;
        let rad = |u: f32| 0.17 * (1.0 - u).powf(0.85) + 0.025;
        for i in 0..segs {
            let (u0, u1) = (i as f32 / segs as f32, (i + 1) as f32 / segs as f32);
            let (a, b) = (bez(u0), bez(u1));
            let dir = (b - a).normalize_or_zero();
            let ink = if u0 < 0.1 {
                GOLD
            } else if i % 2 == 0 {
                IVORY
            } else {
                BONE
            };
            h.tube(a, b + dir * 0.03, rad(u0), rad(u1), 7, ink);
        }
        // Gold and vermilion bands, jewelled collar.
        for (u, ink, w) in [
            (0.2f32, GOLD_HI, 0.06f32),
            (0.36, VERM, 0.05),
            (0.40, GOLD, 0.05),
            (0.62, GOLD_HI, 0.05),
            (0.80, VERM, 0.04),
        ] {
            let c = bez(u);
            let d = (bez(u + 0.02) - bez(u - 0.02)).normalize_or_zero();
            let r = rad(u) + 0.045;
            h.tube(c - d * w * 0.5, c + d * w * 0.5, r, r, 8, ink);
        }
        let c0 = bez(0.0);
        let d0 = (bez(0.03) - c0).normalize_or_zero();
        h.tube(c0 - d0 * 0.1, c0 + d0 * 0.1, 0.25, 0.22, 8, GOLD_LO);
        h.tube(c0 + d0 * 0.1, c0 + d0 * 0.17, 0.235, 0.2, 8, VERM);
        // Gold tip cap and finial.
        let tip = bez(1.0);
        let d1 = (bez(1.0) - bez(0.96)).normalize_or_zero();
        h.tube(tip - d1 * 0.12, tip + d1 * 0.12, 0.06, 0.012, 6, GOLD_HI);
        // Hanging lantern at the horn tip.
        let ph = idx as f32 * 2.3;
        let ang = 0.08 * (t * 1.05 + ph).sin() - 0.87 * nod;
        let ang2 = 0.06 * (t * 0.8 + ph * 1.3).sin();
        let top = tip - Vec3::new(0.0, 0.05, 0.0);
        let mut l = h.sub(top, rot_xz(ang, ang2));
        lantern(&mut l, top, t, ph);
    }
}

fn lantern(l: &mut Pen, top: Vec3, t: f32, ph: f32) {
    let flick = 1.25 + 0.2 * (t * 7.3 + ph).sin() + 0.1 * (t * 11.1 + ph * 2.0).sin();
    let warm = Ink::new(0xff9226, flick);
    l.tube(
        top,
        top - Vec3::new(0.0, 0.3, 0.0),
        0.015,
        0.015,
        4,
        GOLD_LO,
    );
    let a = top - Vec3::new(0.0, 0.3, 0.0);
    let b = a - Vec3::new(0.0, 0.1, 0.0);
    l.tube(a, b, 0.05, 0.22, 6, GOLD);
    let c = b - Vec3::new(0.0, 0.36, 0.0);
    l.tube(b, c, 0.22, 0.2, 6, warm);
    for i in 0..3 {
        let ang = TAU * i as f32 / 3.0 + 0.5;
        let (s, co) = ang.sin_cos();
        l.tube(
            b + Vec3::new(0.22 * s, 0.0, 0.22 * co),
            c + Vec3::new(0.2 * s, 0.0, 0.2 * co),
            0.022,
            0.022,
            4,
            VERM,
        );
    }
    let d = c - Vec3::new(0.0, 0.08, 0.0);
    l.tube(c, d, 0.22, 0.08, 6, GOLD);
    l.spike(d, d - Vec3::new(0.0, 0.3, 0.0), Vec3::X, 0.1, VERM);
    l.spike(d, d - Vec3::new(0.0, 0.28, 0.0), Vec3::Z, 0.09, GOLD);
}

fn head_fur(h: &mut Pen, s: &Surf, t: f32) {
    let furs = [NIGHT, INDIGO, COBALT, FROST, INDIGO];
    let mut seed = 31u32;
    // Layered crest between the horns, sweeping back over the neck.
    for row in 0..3 {
        for j in 0..7 {
            seed = seed.wrapping_add(1);
            let jit = hash(seed);
            let z = 2.55 - 0.1 * j as f32 - 0.02 * row as f32;
            for &sg in &[-1.0f32, 1.0] {
                if row == 0 && sg > 0.0 {
                    continue;
                }
                let th = sg * (0.15 + 0.28 * row as f32);
                let base = s.pt(z, th, -0.04);
                let flutter = 0.05 * (t * 1.4 + j as f32).sin();
                let tip = base
                    + Vec3::new(
                        sg * (0.1 + 0.12 * row as f32),
                        0.55 + 0.35 * jit - 0.1 * row as f32 + flutter,
                        -0.55 - 0.3 * jit,
                    );
                h.blade(
                    base,
                    tip,
                    Vec3::new(0.0, 0.1, 0.0),
                    0.24 - 0.02 * row as f32,
                    pick(&furs, j + row),
                );
            }
        }
    }
    // Cheek ruff.
    for &sg in &[-1.0f32, 1.0] {
        for j in 0..6 {
            seed = seed.wrapping_add(1);
            let jit = hash(seed);
            let z = 2.0 + 0.15 * j as f32;
            for (r, th0) in [1.4f32, 1.9, 2.4].iter().enumerate() {
                let base = s.pt(z, sg * th0, -0.04);
                let tip = base
                    + Vec3::new(
                        sg * (0.18 + 0.1 * jit),
                        -0.3 - 0.18 * r as f32,
                        -0.3 - 0.2 * jit,
                    );
                h.spike(base, tip, Vec3::Y, 0.17, pick(&furs, j + r));
            }
        }
    }
    // Ceremonial goatee: long ivory blades.
    for j in 0..5 {
        let x = (j as f32 - 2.0) * 0.1;
        let base = Vec3::new(x, 2.3, 3.2);
        let sway = 0.04 * (t * 1.2 + j as f32).sin();
        let long = 0.5 - 0.09 * (j as f32 - 2.0).abs();
        let tip = base + Vec3::new(x * 0.5 + sway, -long, 0.1);
        h.blade(
            base,
            tip,
            Vec3::new(0.0, 0.0, 0.05),
            0.1,
            if j % 2 == 0 { FROST } else { COBALT },
        );
    }
    // Collar of vermilion cloth with gold edges.
    h.shell(s, &[1.93, 2.0], (0.0, TAU), HEAD_SIDES, 0.1, &|_, _| GOLD);
    h.shell(s, &[2.0, 2.12], (0.0, TAU), HEAD_SIDES, 0.12, &|_, k| {
        if k % 2 == 0 { VERM } else { VERM_HI }
    });
    h.shell(s, &[2.12, 2.19], (0.0, TAU), HEAD_SIDES, 0.11, &|_, _| GOLD);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_turn_early_stop_carries_the_stamp_into_the_bow() {
        use cf_gameplay::flight::{Flight, Input, journey::Place};
        for side in [-1., 1.] {
            let mut ox = Ceremony::double_turn(side);
            let mut game = Flight::at(Vec3::new(3.4 * side, 0., 2.), 0., Place::Square.court());
            for tick in 0..250 {
                ox.prepare(&mut game);
                let previous = Gesture::performance(&ox);
                let before = game.pose;
                let events = game.step(Input {
                    launch: tick == 120,
                    held: (120..193).contains(&tick),
                    movement: if tick >= 120 {
                        glam::Vec2::Y
                    } else {
                        glam::Vec2::ZERO
                    },
                    lift: f32::from((120..136).contains(&tick)),
                    ..Default::default()
                });
                if ox.step(&mut game, before, events, false).interrupt {
                    let bow = Gesture::performance(&ox);
                    assert!((bow.torso.t.y - previous.torso.t.y).abs() < 0.04);
                    assert!((bow.yaw - previous.yaw).abs() < 0.05);
                    break;
                }
            }
            assert_eq!(ox.phase, Move::Bow);
        }
    }

    #[test]
    fn double_turn_eyes_lead_the_stamp_without_snapping_across_it() {
        for side in [-1., 1.] {
            let mut ox = Ceremony::double_turn(side);
            let mut last = 0.;
            let mut sold = false;
            let mut turned = false;
            for tick in 0..350 {
                ox.time = tick as f32 * cf_gameplay::flight::DT;
                let glance = Gesture::performance(&ox).yaw * side;
                if ox.planted() {
                    assert!(sold && turned);
                    assert!((glance - last).abs() < 0.04);
                    break;
                }
                sold |= glance < -0.24;
                turned |= sold && glance > 0.25;
                last = glance;
            }
            assert!(ox.planted());
        }
    }

    #[test]
    fn the_ox_looks_to_the_next_bell_before_stepping_out_of_recovery() {
        use cf_gameplay::flight::{Court, Flight, Input};
        for lead in [-1., 1.] {
            for lesson in [Lesson::Charge, Lesson::Sweep, Lesson::Final] {
                let mut game = Flight::at(Vec3::Z * 22., 0., Court { solids: vec![] });
                let mut ox = Ceremony::new(lesson, lead);
                let mut preview = 0;
                for _ in 0..1500 {
                    let before = game.pose;
                    let events = game.step(Input::default());
                    let previous = Gesture::performance(&ox);
                    let was_recovering = ox.phase == Move::Recover;
                    ox.step(&mut game, before, events, false);
                    if was_recovering && ox.phase != Move::Recover {
                        let next = Gesture::performance(&ox);
                        assert!(previous.yaw * ox.side() > 0.18);
                        assert!((previous.yaw - next.yaw).abs() < 0.02);
                        break;
                    }
                    if ox.phase == Move::Recover && ox.progress() > 0.85 {
                        let side = if lesson == Lesson::Charge {
                            lead
                        } else {
                            -lead
                        };
                        let pose = Gesture::performance(&ox);
                        assert!(pose.yaw * side > 0.18);
                        preview += 1;
                    }
                }
                assert!(preview > 40);
            }
        }
    }

    #[test]
    fn a_draw_compresses_the_far_shoulder_without_dragging_the_waist() {
        use cf_gameplay::flight::{Court, Flight, Impulse, Input};
        for lead in [-1., 1.] {
            let mut ox = Ceremony::new(Lesson::Final, lead);
            ox.phase = Move::Sweep;
            ox.linked = true;
            let start = ox.target().with_y(0.) - Vec3::Z * 5.5;
            let mut game = Flight::at(start, PI, Court { solids: vec![] });
            let mut rest = ox.clone();
            let mut standing = game.clone();
            for t in 1..=16 {
                let input = Input {
                    launch: t == 1,
                    held: true,
                    movement: glam::Vec2::Y,
                    impulse: Impulse::Launch(1.),
                    yaw: PI,
                    ..Input::default()
                };
                for (g, o, control) in [
                    (&mut game, &mut ox, input),
                    (&mut standing, &mut rest, Input::default()),
                ] {
                    let before = g.pose;
                    let events = g.step(control);
                    o.step(g, before, events, false);
                }
            }
            assert!(!ox.release_now() && ox.cord_draw() > 0.5);
            let shoulder = Vec3::new(2.5 * ox.side(), 3.2, BELL_Z);
            let strained = Gesture::performance(&ox);
            let idle = Gesture::performance(&rest);
            assert!(idle.torso.apply(shoulder).y - strained.torso.apply(shoulder).y > 0.10);
            assert_eq!(strained.ankle(1, lead), idle.ankle(1, lead));
            assert_eq!(ox.target(), rest.target());
            for quiet in [true, false] {
                let mut m = Mesh::default();
                ceremony(&mut m, &ox, game.pose.time, quiet);
                assert!(band_at(&m, ox.target()));
            }
        }
    }

    #[test]
    fn a_loose_bell_hangs_unevenly_even_at_rest_in_steady_mode() {
        let mut drill = Drill::default();
        for side in [-1., 1.] {
            drill.side = side;
            let mut normal = Mesh::default();
            drill.answer = Answer::None;
            practice(&mut normal, 1., &drill, None, true);
            drill.answer = Answer::Loose;
            drill.loose = RESCUE;
            let mut loose = Mesh::default();
            practice(&mut loose, 1., &drill, None, true);
            let bell = drill.target(1.);
            assert!(band_at(&loose, bell));
            assert!(normal.vertices.iter().zip(&loose.vertices).any(|(a, b)| {
                let p = Vec3::from(a.position);
                p.distance(bell) < 0.85 && p.distance(Vec3::from(b.position)) > 0.10
            }));
        }
    }

    #[test]
    fn quiet_grazes_reduce_the_rattle_without_moving_the_strike_point() {
        let mut d = Drill::default();
        d.answer = Answer::Loose;
        d.loose = RESCUE - 0.071;
        for side in [-1., 1.] {
            d.side = side;
            let render = |d: &Drill, quiet| {
                let mut m = Mesh::default();
                practice(&mut m, 1., d, None, quiet);
                assert!(band_at(&m, d.target(1.)));
                m
            };
            let mut resting = d.clone();
            resting.loose = RESCUE;
            let rest = render(&resting, false);
            let distance = |mesh: Mesh| {
                assert_eq!(mesh.vertices.len(), rest.vertices.len());
                mesh.vertices
                    .iter()
                    .zip(&rest.vertices)
                    .map(|(v, r)| Vec3::from(v.position).distance(Vec3::from(r.position)))
                    .fold(0_f32, f32::max)
            };
            let full = distance(render(&d, false));
            let quiet = distance(render(&d, true));
            assert!(full > 0.1 && quiet < 0.45 * full);
        }
    }

    #[test]
    fn the_head_commits_to_the_scout_and_each_sleeve_window_matches_a_rendered_sole() {
        use cf_gameplay::flight::{Court, Flight, Input};
        for (side, lead) in [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)] {
            let mut game = Flight::at(Vec3::new(side * 3.6, 0., -1.), 0., Court { solids: vec![] });
            let mut ox = Ceremony::new(Lesson::Charge, lead);
            let mut planted = 0;
            let mut turned = 0;
            for tick in 0..500 {
                let before = game.pose;
                let e = game.step(Input {
                    launch: tick == 0,
                    held: true,
                    hover: true,
                    feint: tick == 0,
                    ..Input::default()
                });
                ox.step(&mut game, before, e, false);
                if ox.phase == Move::Recover {
                    break;
                }
                let pose = Gesture::performance(&ox);
                check_stance(&pose);
                if ox.phase == Move::Tell && (0.28..0.56).contains(&ox.feint_age()) {
                    assert!(pose.yaw * side > 0.25);
                    turned += 1;
                }
                if let Some(point) = ox.check_point() {
                    let at = (point.x - ox.origin().x).signum();
                    let sole = ox.origin() + pose.ankle(0, at) + Vec3::new(0., -0.44, 0.1);
                    assert!(sole.distance(point) <= 0.001, "{tick} {sole:?} {point:?}");
                    planted += 1;
                }
            }
            assert!(turned >= 28 && planted > 185);
        }
    }

    #[test]
    fn the_muzzle_follows_the_sleeve_further_down_the_flank_than_across_the_front() {
        use cf_gameplay::flight::{Court, Flight, Input};
        for lead in [-1., 1.] {
            let pass = |direction: f32| {
                let mut game = Flight::at(
                    Vec3::new(2.55 * lead, 0., -9.45),
                    0.,
                    Court { solids: vec![] },
                );
                let mut ox = Ceremony::new(Lesson::Charge, lead);
                let mut shoulder = 0.;
                let mut glance = 0.;
                for tick in 0..150 {
                    let strike = tick == 90 && direction != 0.;
                    if strike {
                        game.pose.velocity = Vec3::Z * (direction * 7.);
                    }
                    ox.prepare(&mut game);
                    let before = game.pose;
                    let events = game.step(Input::default());
                    let out = ox.step(&mut game, before, events, strike);
                    assert_eq!(out.check, strike);
                    let pose = Gesture::performance(&ox);
                    if tick == 104 {
                        shoulder = pose.torso.apply(Vec3::new(0., 2.7, BELL_Z)).y;
                    }
                    if tick == 119 {
                        glance = pose.yaw * lead;
                    }
                }
                (shoulder, glance, Gesture::performance(&ox).yaw)
            };
            let rest = pass(0.);
            let flank = pass(-1.);
            let front = pass(1.);
            assert!(flank.0 < rest.0 - 0.04 && front.0 < rest.0 - 0.04);
            assert!(flank.1 > front.1 + 0.17 && front.1 > rest.1 + 0.04);
            assert_eq!(flank.2, rest.2);
            assert_eq!(front.2, rest.2);
        }
    }

    #[test]
    fn procession_hooves_plant_as_the_cart_passes_and_settle_at_rest() {
        let ankle = Vec3::new(-1.2, 0.44, 1.78);
        let planted = |travel| {
            let foot = Gait::procession(travel, 2.).step(ankle, 0, -1.);
            foot + Vec3::Z * travel
        };
        assert!(planted(0.24).abs_diff_eq(planted(1.10), 1e-5));
        for travel in [0.35, 2.16, 5.9] {
            assert_eq!(Gait::procession(travel, 0.).step(ankle, 0, -1.), ankle);
        }
    }

    #[test]
    fn the_outer_hoof_stays_planted_as_the_body_turns() {
        let ankle = Vec3::new(-1.2, 0.44, 1.78);
        let pivot = Vec3::X * PIVOT_RADIUS;
        let stance = |metres| {
            let gait = Gait {
                phase: TAU * metres / STRIDE,
                turn: 1.,
                ..Gait::default()
            };
            let foot = gait.step(ankle, 0, -1.);
            let rotation = Quat::from_rotation_y(metres / PIVOT_RADIUS);
            pivot + rotation * (foot - pivot)
        };
        assert!(stance(0.06).abs_diff_eq(stance(0.42), 1e-4));
    }

    fn check_stance(gesture: &Gesture) {
        let mut support = 0;
        for side in [-1., 1.] {
            for (row, (z, x, _, pole)) in LEGS.into_iter().enumerate() {
                let foot = gesture.ankle(row, side);
                support += usize::from(foot.y < 0.46);
                if row > 0 {
                    let prev = gesture.ankle(row - 1, side);
                    assert!(foot.distance(prev) >= 0.70, "hooves overlapped");
                }
                // Check full inhalation, the furthest point of the stride.
                let socket = gesture.torso.apply(Vec3::new(x * side, 2.32, z));
                let bend = Vec3::new(0.15 * side, 0., pole);
                let (hip, knee) = leg_joints(socket, foot, bend);
                assert!(
                    hip.distance(socket) < 0.18,
                    "row {row} side {side} socket {socket:?} foot {foot:?} hip offset {}",
                    hip.distance(socket)
                );
                assert!((hip.distance(knee) - 1.12).abs() < 1e-4);
                assert!(
                    (knee.distance(foot) - 1.02).abs() < 1e-4,
                    "lower leg stretched {} m",
                    knee.distance(foot)
                );
            }
        }
        assert!(support >= 3, "only {support} feet in stance");
    }

    #[test]
    fn the_weight_changes_side_and_the_middle_hoof_holds_the_turn() {
        use cf_gameplay::flight::{Court, Flight, Input};
        for lead in [-1., 1.] {
            for stop in [true, false] {
                let mut game = Flight::at(Vec3::Z * 22., 0., Court { solids: vec![] });
                let mut ox = Ceremony::new(Lesson::Sweep, lead);
                ox.interrupted = stop;
                let planted = if stop { -lead } else { lead };
                let mut count = 0;
                for _ in 0..960 {
                    if !matches!(ox.phase, Move::Pivot | Move::Sweep) {
                        break;
                    }
                    let gesture = Gesture::performance(&ox);
                    check_stance(&gesture);
                    if ox.phase == Move::Sweep || ox.progress() >= PLANT_AT {
                        let sole = gesture.ankle(1, planted) + Vec3::new(0., -0.44, 0.1);
                        let center = ox.origin() + Quat::from_rotation_y(ox.yaw()) * sole;
                        assert!(
                            center.distance(ox.planted_hoof()) < 1e-4,
                            "hoof strayed by {} m",
                            center.distance(ox.planted_hoof())
                        );
                        if ox.phase == Move::Pivot {
                            let shoulder = gesture.torso.q * Vec3::X;
                            assert!(shoulder.y * planted < -0.075, "The shoulder did not drop");
                        }
                        count += 1;
                    }
                    ox.prepare(&mut game);
                    let before = game.pose;
                    let events = game.step(Input::default());
                    ox.step(&mut game, before, events, false);
                }
                assert_eq!(ox.phase, Move::Recover);
                assert!(count > 550);
            }
        }
    }

    #[test]
    fn travelling_hooves_have_stance_without_colliding() {
        for (weight, direction, turn) in [(1., 1., 0.), (0.8, -1., 0.), (0., 1., -1.), (0., 1., 1.)]
        {
            for i in 0..256 {
                let gait = Gait {
                    phase: TAU * i as f32 / 256.,
                    weight,
                    direction,
                    turn,
                    heading: Quat::IDENTITY,
                };
                let mut support = 0;
                for side in [-1., 1.] {
                    let mut last = None;
                    for (row, (z, _, x, _)) in LEGS.into_iter().enumerate() {
                        let foot = gait.step(Vec3::new(x * side, 0.44, z), row, side);
                        support += usize::from(foot.y <= 0.441);
                        if let Some(prev) = last {
                            assert!(foot.distance(prev) >= 0.7, "phase {i} row {row} overlaps");
                        }
                        last = Some(foot);
                    }
                }
                assert!(support >= 3);
            }
        }
    }

    #[test]
    fn a_close_interrupt_settles_the_second_tap_on_either_lead() {
        use cf_gameplay::flight::{Court, Flight, ceremony::rehearsal::pilot};
        for side in [-1., 1.] {
            let mut game = Flight::at(Vec3::new(3.5 * side, 0., -9.), 0., Court { solids: vec![] });
            let mut c = Ceremony::new(Lesson::Charge, side);
            let mut interrupted = false;
            for _ in 0..120 {
                let (input, strike) = pilot(&c, &game);
                let old = Gesture::performance(&c);
                c.prepare(&mut game);
                let from = game.pose;
                let events = game.step(input);
                let out = c.step(&mut game, from, events, strike);
                if out.interrupt {
                    assert_eq!(c.phase, Move::Pivot);
                    assert!(old.ankle(0, side).y > 0.61);
                    interrupted = true;
                }
                if interrupted {
                    let foot = Gesture::performance(&c).ankle(0, side);
                    assert!(old.ankle(0, side).distance(foot) < 0.04);
                    if (0.14..0.19).contains(&c.interrupt_age()) {
                        assert!(
                            (foot.y - 0.44).abs() < 0.002,
                            "raised hoof at weight transfer"
                        );
                    }
                }
            }
            assert!(interrupted);
            assert!(Gesture::performance(&c).ankle(0, side).y < 0.49);
        }
    }

    #[test]
    fn a_stopped_charge_has_ground_support_before_the_head_rises() {
        use cf_gameplay::flight::{Court, Flight, Input};
        for side in [-1., 1.] {
            let mut game = Flight::at(Vec3::new(3.8 * side, 0., 22.), 0., Court { solids: vec![] });
            let mut c = Ceremony::new(Lesson::Charge, side);
            let mut grounded = 0;
            for t in 0..300 {
                c.prepare(&mut game);
                let from = game.pose;
                let events = game.step(Input {
                    movement: glam::Vec2::Y,
                    launch: t == 0,
                    held: t < 209,
                    ..Input::default()
                });
                c.step(&mut game, from, events, false);
                if (0.13..0.24).contains(&c.interrupt_age()) {
                    assert!(
                        matches!(c.departed(), Some((Move::Charge, _, speed, _)) if speed > 1.)
                    );
                    let pose = Gesture::performance(&c);
                    check_stance(&pose);
                    if c.interrupt_age() < 0.15 {
                        let tap = [pose.ankle(0, -1.).y, pose.ankle(0, 1.).y];
                        assert!(tap.iter().all(|&y| y < 0.46), "forelegs: {tap:?}");
                    }
                    grounded += 1;
                }
            }
            assert!(grounded >= 12);
        }
    }

    #[test]
    fn changing_moves_does_not_pop_the_shoulder_or_teleport_a_hoof() {
        use cf_gameplay::flight::{Court, Flight, ceremony::rehearsal::pilot};
        let mut game = Flight::at(Vec3::new(3.8, 0., 22.), 0., Court { solids: vec![] });
        let mut c = Ceremony::default();
        let mut transitions = 0;
        for _ in 0..3600 {
            let (input, strike) = pilot(&c, &game);
            let old = Gesture::performance(&c);
            let phase = c.phase;
            c.prepare(&mut game);
            let from = game.pose;
            let events = game.step(input);
            c.step(&mut game, from, events, strike);
            if phase == c.phase && c.time > 0.045 {
                continue;
            }
            transitions += usize::from(phase != c.phase);
            let now = Gesture::performance(&c);
            let context = (phase, c.phase, c.time);
            assert!((now.nod - old.nod).abs() < 0.035, "{context:?} head jumped");
            assert!(
                now.torso.t.distance(old.torso.t) < 0.07,
                "{context:?} torso jumped"
            );
            for row in 0..3 {
                for side in [-1., 1.] {
                    let shift = now.ankle(row, side).distance(old.ankle(row, side));
                    assert!(shift < 0.19, "{context:?} hoof moved {shift}m");
                }
            }
            if c.phase == Move::Complete {
                break;
            }
        }
        assert!(transitions >= 8 && c.phase == Move::Complete);
    }

    #[test]
    fn the_bells_touch_during_the_bow_without_dragging_a_tassel() {
        use cf_gameplay::flight::DT;
        let mut c = Ceremony::new(Lesson::Final, -1.);
        c.phase = Move::Bow;
        let mut m = Mesh::default();
        let mut together = false;
        for tick in (0..=(c.duration() / DT).round() as u64).step_by(10) {
            c.time = tick as f32 * DT;
            c.ticks = tick;
            let root = Xf::root(c.origin());
            for side in [-1., 1.] {
                let arm = Gesture::performance(&c)
                    .torso
                    .apply(Vec3::new(side * 2.5, 3.2, BELL_Z));
                let (hook, swing, _) = travelling_bell(&c, side, root, arm);
                m.vertices.clear();
                let mut pen = Pen {
                    m: &mut m,
                    x: root.pivot(hook, swing),
                };
                bell(
                    &mut pen,
                    hook,
                    c.time,
                    if side > 0. { 0. } else { 1.9 },
                    [0.; 2],
                    Recoil::default(),
                );
                assert!(m.vertices.iter().all(|v| v.position[1] > 0.1));
                let gap = m
                    .vertices
                    .iter()
                    .map(|v| (v.position[0] - root.t.x) * side)
                    .fold(f32::INFINITY, f32::min);
                assert!(gap > -0.035, "bronze overlaps by {}m", -gap);
                if c.meet() >= 0.9999 {
                    together = true;
                    assert!(gap < 0.02, "lip misses the seam by {gap}m");
                }
            }
        }
        assert!(together);
    }

    #[test]
    fn the_dancing_ox_leaves_the_stage_from_the_stance_it_walks_from() {
        let pose = |draw: &dyn Fn(&mut Mesh)| {
            let mut m = Mesh::default();
            draw(&mut m);
            bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
        };
        let at = Vec3::new(0., 0., -7.6);
        let rest = Dancer::default();
        let standing = pose(&|m| dancing(m, at, 0., 3.7, &rest));
        assert!(standing == pose(&|m| walking(m, at, 0., 3.7, 12.9, 0.)));
        let bowed = Dancer { bow: 1., ..rest };
        assert!(standing != pose(&|m| dancing(m, at, 0., 3.7, &bowed)));
    }

    #[test]
    fn each_dancing_hoof_leaves_the_stage_and_lands_where_it_stood() {
        let rest = Gesture::dance(&Dancer::default());
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let mut taps = [0.; 2];
            taps[i] = 1.9;
            let lifted = Gesture::dance(&Dancer {
                taps,
                ..Dancer::default()
            });
            assert!(lifted.ankle(0, side).y > rest.ankle(0, side).y + 0.4);
            assert_eq!(lifted.ankle(0, -side), rest.ankle(0, -side));
            for row in 1..3 {
                assert_eq!(lifted.ankle(row, side), rest.ankle(row, side));
            }
        }
    }

    #[test]
    fn both_bells_touch_in_the_closing_bow_and_start_from_their_own_swing() {
        for t in [0., 1.3, 4.7, 9.1] {
            for side in [-1., 1.] {
                let gap = |d: &Dancer| {
                    let base = Gesture::dance(d)
                        .torso
                        .apply(Vec3::new(side * 2.5, 3.2, BELL_Z));
                    let rest = rot_xz(0.085 * (t * 1.35_f32).sin(), 0.04 * side * t.sin());
                    let (hook, swing) = saluting_bell(d, side, base, rest);
                    let mut m = Mesh::default();
                    let mut pen = Pen {
                        m: &mut m,
                        x: Xf::root(Vec3::ZERO).pivot(hook, swing),
                    };
                    bell(&mut pen, hook, t, 0., [0.; 2], Recoil::default());
                    assert!(m.vertices.iter().all(|v| v.position[1] > 0.1));
                    m.vertices
                        .iter()
                        .map(|v| v.position[0] * side)
                        .fold(f32::INFINITY, f32::min)
                };
                let pose = |meet, bow| Dancer {
                    meet,
                    bow,
                    ..Dancer::default()
                };
                let apart = gap(&pose(0., 0.));
                assert!(apart > 1.4 && (gap(&pose(0.001, 0.)) - apart).abs() < 0.02);
                for bow in [0.3, 1.] {
                    let touch = gap(&pose(1., bow));
                    assert!((-0.035..0.02).contains(&touch), "{touch} m at bow {bow}");
                }
            }
        }
    }

    #[test]
    fn moving_yoke_keeps_each_hanging_waist_at_the_real_target() {
        let mut m = Mesh::default();
        for lead in [-1., 1.] {
            let mut ox = Ceremony::new(Lesson::Final, lead);
            for (phase, time) in [
                (Move::Tell, 0.14),
                (Move::Charge, 1.21),
                (Move::Pivot, 1.34),
                (Move::Sweep, 2.24),
                (Move::Sweep, 3.65),
                (Move::Bow, 0.65),
                (Move::Bow, 1.6),
                (Move::Recover, 0.53),
            ] {
                ox.phase = phase;
                ox.loose = if phase == Move::Sweep { 0.91 } else { 0. };
                ox.time = time;
                m.vertices.clear();
                ceremony(&mut m, &ox, time, false);
                assert!(
                    m.vertices
                        .iter()
                        .all(|v| Vec3::from(v.position).is_finite())
                );
                for side in [-1., 1.] {
                    assert!(
                        band_at(&m, ox.bell(side)),
                        "lead {lead} side {side} {phase:?}"
                    );
                }
            }
        }
    }

    // Read the actual end-cap centres of the printed band. Its top and
    // bottom are 0.16 m above and 0.12 m below the contact waist.
    fn band_at(m: &Mesh, target: Vec3) -> bool {
        let positions = || m.vertices.iter().map(|v| Vec3::from(v.position));
        positions().any(|upper| {
            let delta = upper - target;
            (delta.length() - 0.16).abs() < 0.0001
                && positions().any(|lower| lower.distance(target - delta * 0.75) < 0.0001)
        })
    }

    #[test]
    fn rendered_bronze_waist_matches_contact_on_both_shoulders() {
        let mut drill = Drill::default();
        let mut m = Mesh::default();
        for side in [-1., 1.] {
            drill.side = side;
            for (phase, time, answer) in [
                (Phase::Windup, 0., Answer::None),
                (Phase::Windup, WINDUP - 0.21, Answer::Loose),
                (Phase::Pulse, 0.14, Answer::Ring),
                (Phase::Recover, 0.23, Answer::Interrupt),
                (Phase::Recover, RECOVER - 0.11, Answer::Rescue),
            ] {
                drill.phase = phase;
                drill.time = time;
                drill.answer = answer;
                drill.loose = RESCUE - 0.17;
                let t = 8.2 + time;
                m.vertices.clear();
                practice(&mut m, t, &drill, None, false);
                let target = drill.target(t);
                let positions = || m.vertices.iter().map(|v| Vec3::from(v.position));
                assert!(positions().all(Vec3::is_finite));
                let aligned = band_at(&m, target);
                assert!(aligned, "{side} {phase:?} {answer:?}");
            }
        }
    }

    #[test]
    fn the_engraved_band_does_not_spin_as_the_bell_crosses_vertical() {
        for side in [-1., 1.] {
            let profile = |angle| {
                let mut m = Mesh::default();
                let swing = Quat::from_rotation_z(0.68 * side) * Quat::from_rotation_x(angle);
                let x = Xf::root(Vec3::ZERO).pivot(Vec3::ZERO, swing);
                let mut pen = Pen { m: &mut m, x };
                bell(&mut pen, Vec3::ZERO, 0., 0., [0.; 2], Recoil::default());
                m.vertices
                    .iter()
                    .map(|v| swing.conjugate() * Vec3::from(v.position))
                    .collect::<Vec<_>>()
            };
            let before = profile(-0.001);
            let after = profile(0.001);
            assert_eq!(before.len(), after.len());
            let shift = before
                .into_iter()
                .zip(after)
                .map(|(a, b)| a.distance(b))
                .fold(0_f32, f32::max);
            assert!(shift < 0.055, "a facet jumped {shift} m across the swing");
        }
    }

    #[test]
    fn the_struck_bell_leaves_its_rest_line_then_finds_it_again() {
        use cf_gameplay::flight::{DT, ceremony::Contact};
        let mut mesh = Mesh::default();
        for side in [-1., 1.] {
            let mut ox = Ceremony::new(Lesson::Charge, side);
            ox.phase = Move::Charge;
            ox.time = 1.;
            ox.ticks = 120;
            ox.last = Some(Contact {
                at: ox.target() + Vec3::Z * 0.71,
                target: ox.target(),
                group: Some(0),
                side,
                exposed: true,
                tick: 120,
            });
            for dt in [0, 10, 108] {
                ox.ticks = 120 + dt;
                ox.time = 1. + dt as f32 * DT;
                mesh.vertices.clear();
                ceremony(&mut mesh, &ox, ox.time, false);
                assert_eq!(band_at(&mesh, ox.bell(side)), dt != 10, "tick {dt}");
                assert!(band_at(&mesh, ox.bell(-side)), "other side moved");
            }
        }
    }

    #[test]
    fn practice_uses_the_real_ring_time_for_the_same_recoil() {
        let mut mesh = Mesh::default();
        let mut drill = Drill::default();
        for side in [-1., 1.] {
            drill.side = side;
            for answer in [Answer::Ring, Answer::Rescue, Answer::Interrupt] {
                drill.answer = answer;
                for dt in [-0.005, 0., 0.083, 0.9] {
                    mesh.vertices.clear();
                    practice(&mut mesh, 2. + dt, &drill, Some(2.), false);
                    assert_eq!(
                        band_at(&mesh, drill.target(2. + dt)),
                        dt != 0.083,
                        "{answer:?} at {dt}"
                    );
                }
            }
        }
    }

    #[test]
    fn both_bells_keep_their_swing_when_the_lead_changes() {
        let mut d = Drill::default();
        let hook = |side| Vec3::new(2.5 * side, 3.2, BELL_Z);
        let swing = |d: &Drill, side| bell_swing(d, 8., hook(side), side, Quat::IDENTITY).0;
        d.phase = Phase::Recover;
        d.time = RECOVER;
        let outgoing = swing(&d, 1.);
        let incoming = swing(&d, -1.);
        d.phase = Phase::Windup;
        d.side = -1.;
        d.time = 0.;
        assert!(outgoing.abs_diff_eq(swing(&d, 1.), 0.0001));
        assert!(incoming.abs_diff_eq(swing(&d, -1.), 0.0001));
        assert!((outgoing * Vec3::NEG_Y).x > 0.4);
        d.time = 0.7;
        assert!(swing(&d, 1.).abs_diff_eq(Quat::IDENTITY, 0.0001));
    }

    #[test]
    fn interrupt_settles_the_raised_hoof_from_either_step() {
        for (at, foot) in [(WINDUP - 1.22, 0), (WINDUP - 0.56, 1)] {
            let mut d = Drill::default();
            d.time = at;
            let before = Gesture::exchange(&d).forelegs;
            assert!(before[foot] > 0.95 && before[1 - foot] < 0.01);
            d.phase = Phase::Recover;
            d.answer = Answer::Interrupt;
            d.interrupted_at = at;
            d.time = 0.;
            assert_eq!(Gesture::exchange(&d).forelegs, before);
            d.time = 0.14;
            assert_eq!(Gesture::exchange(&d).forelegs, [0.; 2]);
        }
    }
}

//! The real crossing sets the course of loose paper and the current on the
//! canal. A redraw cannot trigger them. Entering a district clears the wake.
mod visits;
use super::{Material, Mesh, Pose, Vec3, vec3};
use cf_gameplay::flight::{
    FLOAT_DEPTH, FLOAT_HEIGHT, FLOAT_OPENING, FLOAT_WIDTH,
    journey::{BANK, Journey, Moment, OutingCue, Place, STRIPS, TOY, Tick, Trust, cart},
};
use std::f32::consts::{FRAC_PI_8, PI, TAU};
pub(in crate::flight) use visits::Reply;

const AMBER: u32 = 0xffb638;
const PAPER: u32 = 0xffedac;
const JADE: u32 = 0x75f8da;
const LAGOON: u32 = 0x167787;
const TILES: usize = 12;

#[derive(Clone, Copy, Debug)]
struct Crossing {
    time: f32,
    direction: f32,
}

#[derive(Clone, Debug, Default)]
pub(in crate::flight) struct Imprints {
    pub visits: visits::Visits,
    // Hold the closing petal and its side through the next bank or recall.
    pub mend_from: Option<(usize, f32)>,
    passage: Option<Crossing>,
    toy: Option<f32>,
    // At flight speed the next tile can lift before this one lands.
    taps: [Option<f32>; TILES],
    // A second split clears the scoring record. Let the already moving
    // paper finish its own turn with the species that actually brushed it.
    shell: [Option<cf_gameplay::flight::Species>; 2],
}

impl Imprints {
    pub(in crate::flight) fn observe(&mut self, n: &Journey, tick: Tick, p: Pose) {
        self.visits.observe(n, tick, p);
        if tick.outing == Some(OutingCue::Mend) {
            self.mend_from = crate::flight::resonance::mend_from(n);
        }
        match tick.moment {
            Some(Moment::Gap | Moment::Bridge) => {
                self.passage = Some(Crossing {
                    time: n.age,
                    direction: p.velocity.z.signum(),
                });
            }
            Some(Moment::PaperOx) => self.toy = Some(n.age),
            Some(Moment::Fold) => self.taps.fill(None),
            _ => {}
        }
        if (tick.tap || tick.moment == Some(Moment::Trust))
            && let Some(i) = n.trust.beats.checked_sub(1)
            && let Some(born) = self.taps.get_mut(usize::from(i))
        {
            *born = Some(n.age);
        }
        if tick.strip {
            for (i, who) in n.brushed.iter().enumerate() {
                if n.flick[i] == 1. {
                    self.shell[i] = who.map(|k| n.progress.groups[k]);
                }
            }
        }
    }

    pub(super) fn draw(&self, m: &mut Mesh, n: &Journey, p: Pose, quiet: bool) {
        let before = m.material;
        m.guardian(|m| match n.progress.place {
            Place::Aviary if !quiet => {
                fitting(m, p, n.collar);
                for (i, &at) in STRIPS.iter().enumerate() {
                    if n.flick[i] > 0. {
                        let species = n.brushed[i].map(|k| n.progress.groups[k]);
                        if let Some(kind) = self.shell[i].or(species) {
                            let shell = kind == cf_gameplay::flight::Species::Beetle;
                            let sign = if i == 0 { 1. } else { -1. };
                            let t = 1. - n.flick[i];
                            ribbon(m, at, sign, t, shell);
                            let carrier = n.brushed[i].map_or(p.center(), |k| p.flock[k]);
                            if kind == cf_gameplay::flight::Species::Spider {
                                crate::flight::silk::filament(
                                    m,
                                    at,
                                    at.lerp(carrier, envelope(t)),
                                    p.time,
                                    t < 0.48,
                                );
                            } else {
                                sleeve(m, p, carrier, sign, t, shell);
                            }
                        }
                    }
                }
            }
            Place::Street if !quiet => {
                if let Some(pass) = self.passage {
                    paper(m, cart(pass.time), pass.direction, n.age - pass.time);
                }
                if let Some(time) = self.toy {
                    homeward(m, cart(n.age), n.age - time);
                }
            }
            Place::Garden => {
                bank(m, n, if quiet { &[None; TILES] } else { &self.taps });
                if !quiet && n.progress.trusted {
                    join(m, n.beetle(p), n.trust.join);
                }
            }
            Place::Canal if !quiet => {
                if let Some(pass) = self.passage {
                    current(m, pass.direction, n.age - pass.time);
                }
            }
            _ => {}
        });
        m.material = before;
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn envelope(t: f32) -> f32 {
    ease(t * 7.) * (1. - ease((t - 0.6) * 2.5))
}

// A pointed fold with a bright seam along only one face. The second,
// darker facet stays visible as it turns through the street lighting.
fn pleat(m: &mut Mesh, at: Vec3, half: Vec3, width: Vec3, dye: u32) {
    let ridge = at + half.cross(width).normalize_or_zero() * (width.length() * 0.48);
    let a = at - half;
    let b = at + half;
    m.tri(a, at - width, ridge, dye, 1.35);
    m.tri(at - width, b, ridge, PAPER, 1.68);
    m.tri(a, at + width, ridge, LAGOON, 0.74);
    m.tri(at + width, b, ridge, dye, 1.28);
}

// The bird already draws a long arc away from the sill. Shorter pairs of
// stitches fasten from the outside in as the three collar leaves close.
fn fitting(m: &mut Mesh, p: Pose, t: f32) {
    if !(0. < t && t < 1.) {
        return;
    }
    m.material = Material::Silk;
    let forward = p.forward();
    for sign in [-1., 1.] {
        let side = forward.cross(Vec3::Y) * sign;
        for j in 0..3 {
            let u = (t - 0.1 * j as f32) / 0.8;
            let size = envelope(u);
            if size <= 0. {
                continue;
            }
            let arc = (PI * u).sin();
            let r = 0.27 + 1.15 * (1. - ease(u));
            let center = p.center()
                + side * r
                + forward * (0.43 - u)
                + Vec3::Y * (0.09 + 0.68 * arc - 0.16 * j as f32);
            let quill = Vec3::Y * (PI * u).cos() * 0.24 - side * 0.18;
            let width = quill.cross(forward).normalize_or_zero() * 0.083;
            pleat(
                m,
                center,
                quill * size,
                width * size,
                if j == 1 { JADE } else { AMBER },
            );
        }
    }
}

// A starling leaves three straight brush cuts. A beetle opens a wider
// fan of round-backed plates. Both grow from the touched strip and fold
// up toward its peg, clear of the gap between the two hanging ribbons.
fn ribbon(m: &mut Mesh, at: Vec3, sign: f32, t: f32, shell: bool) {
    m.material = if shell {
        Material::Porcelain
    } else {
        Material::Feather
    };
    for j in 0..3 {
        let u = (t - j as f32 * 0.064) / 0.872;
        let size = envelope(u);
        if size <= 0. {
            continue;
        }
        let arc = (PI * u).sin();
        let out = Vec3::X * sign;
        let r = (if shell { 1.02 } else { 0.53 }) + j as f32 * 0.16;
        let center = at + out * (0.12 + arc * r) + vec3(0., 2.25 * u, 0.38 * (1. - u));
        let along = (out * (r * (PI * u).cos()) + Vec3::Y).normalize();
        let across = Vec3::Z.cross(along);
        if shell {
            let a = center - along * 0.18 * size;
            let b = center + along * 0.18 * size;
            for side in [-1., 1.] {
                let edge = across * (side * 0.14 * size);
                let s = a.lerp(b, 0.33) + edge;
                let e = a.lerp(b, 0.72) + edge;
                let crease = along * size * 0.107 + Vec3::Z * size * 0.037;
                m.tri(a, s, center, LAGOON, 1.);
                m.quad(s, e, center + crease, center, JADE, 1.5);
                m.tri(e, b, center + crease, PAPER, 1.82);
            }
        } else {
            pleat(m, center, along * 0.36 * size, across * 0.075 * size, AMBER);
        }
    }
}

// The outside ribbon may already be behind the chase camera. Catch the
// same print on the real returning group and tuck it under one sleeve.
// Once the next slip starts no new group carries the old mark.
fn sleeve(m: &mut Mesh, p: Pose, carrier: Vec3, sign: f32, t: f32, shell: bool) {
    let outward = p.forward().cross(Vec3::Y) * sign;
    let span = outward + Vec3::Y * 0.51;
    let axis = if shell { Vec3::Y } else { span };
    let edge = if shell {
        outward
    } else {
        Vec3::Y - outward * 0.51
    };
    for k in 0..3 {
        let u = (t - 0.045 * k as f32) / 0.65;
        let size = envelope(u);
        if size <= 0. {
            continue;
        }
        let hand = p.center() + outward * (0.51 + 0.46 * (PI * u).sin()) - p.forward() * 0.31;
        let stamp = carrier.lerp(hand, ease(u * 3.1)) + Vec3::Y * (0.46 - 0.19 * k as f32) * size;
        let (h, w, dye) = if shell {
            (0.097, 0.097, JADE)
        } else {
            (0.165, 0.043, AMBER)
        };
        pleat(m, stamp, axis * (h * size), edge * (w * size), dye);
    }
}

// A twist from the passing mask strips off a little of each accordion
// fold. Both sides remember the position of the cart at that instant.
// The echoes run down the street in the actual direction of the slip.
fn paper(m: &mut Mesh, start: Vec3, dir: f32, elapsed: f32) {
    if !(0.0..0.92).contains(&elapsed) {
        return;
    }
    m.material = Material::Silk;
    for side in [-1., 1.] {
        for j in 0..3 {
            let k = j as f32;
            let u = (elapsed - k * 0.042) / (0.82 - k * 0.07);
            let rise = envelope(u);
            if rise <= 0. {
                continue;
            }
            let line = |i: usize| {
                let f = i as f32 / 9.;
                let t = u - f * (0.19 * rise).min(u * 0.86);
                let arc = (PI * t).sin();
                let ripple = TAU * (1.43 * t + 0.24 * k) + 0.47 * side;
                let point = start
                    + vec3(
                        side * (FLOAT_OPENING * 0.5 + 0.17 + 2.4 * t + arc * 0.38 * ripple.cos()),
                        0.97 + k * 0.71 + arc * (1.77 + 0.46 * ripple.sin()) + 0.45 * t,
                        dir * (FLOAT_DEPTH * 0.5 + 0.18 + (14.6 - k * 1.28) * t),
                    );
                let twist = ripple + f * 0.96;
                let w = vec3(twist.cos(), twist.sin(), 0.) * 0.11 * rise * (1. - f * 0.88);
                (point, w)
            };
            let (tip, wing) = line(0);
            let dye = if j == 1 { JADE } else { AMBER };
            // Slashes follow the crease of the paper rather than the view.
            for i in 0..9 {
                let (a, wa) = line(i);
                let (b, wb) = line(i + 1);
                let color = if i % 4 == 0 { PAPER } else { dye };
                m.letter(
                    [a - wa, a + wa, b + wb, b - wb],
                    color,
                    1.33,
                    b'v',
                    [0, 255],
                );
            }
            pleat(m, tip, (tip - line(1).0) * 0.88, wing * 1.55, dye);
        }
    }
}

// A saved toy now sits on the left carriage. Follow its red folds back
// from the dye yard in an arch that passes over the player and the roof.
fn homeward(m: &mut Mesh, cart: Vec3, age: f32) {
    if !(0.0..1.32).contains(&age) {
        return;
    }
    m.material = Material::Silk;
    let to = cart
        + vec3(
            -(FLOAT_OPENING + FLOAT_WIDTH) * 0.25,
            FLOAT_HEIGHT + 0.68,
            0.35,
        );
    for i in 0..16 {
        let t = (age - i as f32 * 0.024) / 0.94;
        let scale = envelope(t);
        if scale <= 0. {
            continue;
        }
        let d = to - TOY;
        let tangent = d + Vec3::Y * (15. * (PI * t).cos());
        let front = tangent.normalize();
        let side = front.cross(Vec3::Y).normalize();
        let twist = i as f32 * 2.4 + t * 7.;
        let wing = side * twist.cos() + side.cross(front) * twist.sin();
        let p = TOY + d * t + Vec3::Y * (4.8 * (PI * t).sin()) + wing * (0.42 * scale);
        pleat(
            m,
            p,
            front * 0.24 * scale,
            wing * 0.131 * scale,
            if i % 3 == 0 { AMBER } else { 0xf05432 },
        );
    }
}

// One split tile for each of the twelve audible steps. Crossing the crack
// removes the unfinished bend. The finished inlay survives a later visit
// without replaying the lift of a fresh tile or the beetle's approach.
fn bank(m: &mut Mesh, n: &Journey, taps: &[Option<f32>; TILES]) {
    m.material = Material::Porcelain;
    let earned = if n.progress.trusted {
        TILES
    } else {
        usize::from(n.trust.beats)
    };
    for (slot, born) in taps.iter().take(earned).enumerate() {
        let i = slot + 1;
        let radial = Trust::at(FRAC_PI_8 * i as f32).with_y(0.) / BANK;
        let forward = Vec3::Y.cross(radial);
        let base = radial * (BANK - 1.18) + Vec3::Y * 0.049;
        let life = born.map_or(0., |t| {
            let u = ((n.age - t) / 0.5).clamp(0., 1.);
            (1. - ease(u)) * ease(u * 5.)
        });
        let clasp = i % 4 == 0;
        for sign in [-1., 1.] {
            let outward = radial * sign;
            let a = base - forward * 0.41 + outward * 0.036;
            let b = base + forward * 0.43 + outward * 0.02;
            let crest = Vec3::Y * (0.092 + life * 0.44);
            let center = base + outward * 0.19 + crest;
            let edge = base + outward * if clasp { 0.44 } else { 0.36 } + crest * 0.47;
            let shade = if clasp { AMBER } else { JADE };
            m.tri(a, center, edge - forward * 0.15, LAGOON, 0.82);
            m.tri(a, b, center, shade, 1.07 + life);
            m.quad(
                center,
                b,
                edge + forward * 0.11,
                edge - forward * 0.15,
                shade,
                0.73 + life,
            );
            m.tri(b, edge + forward * 0.11, b + forward * 0.066, PAPER, 1.);
            if life > 0. {
                for j in 0..3 {
                    let h = j as f32 * 0.3;
                    let offset = Vec3::Y * (0.98 + h) * life + forward * (h - 0.3);
                    pleat(
                        m,
                        center + offset,
                        forward * (life * 0.14),
                        outward * (life * 0.053),
                        PAPER,
                    );
                }
            }
        }
    }
}

fn join(m: &mut Mesh, at: Vec3, t: f32) {
    if !(0. < t && t < 1.) {
        return;
    }
    m.material = Material::Porcelain;
    let scale = envelope(t);
    let r = (0.38 + 0.61 * (PI * t).sin()) * scale;
    for j in 0..8 {
        let a = TAU * (j as f32 / 8. + 0.33 * t);
        let radial = vec3(a.cos(), 0., a.sin());
        let at = at + r * (radial + Vec3::Y * (0.42 * (a * 3.).cos()));
        let along = radial.cross(Vec3::Y) + Vec3::Y * (0.71 * (TAU * t).cos());
        pleat(
            m,
            at,
            along * 0.16 * scale,
            Vec3::Y * 0.069 * scale,
            if j % 2 == 0 { JADE } else { AMBER },
        );
    }
}

// The needlework beside the causeway lifts into two curling wakes. Both
// banks start at the bridge, so the effect reads from above as well as below.
fn current(m: &mut Mesh, dir: f32, elapsed: f32) {
    if !(0.0..1.56).contains(&elapsed) {
        return;
    }
    m.material = Material::Chime;
    for side in [-1., 1.] {
        for j in 0..3 {
            let t = (elapsed - j as f32 * 0.098) / 1.31;
            let size = envelope(t);
            if size <= 0. {
                continue;
            }
            let curl = |x: f32| {
                let t = t - x * (0.19 * size).min(t * 0.86);
                let pulse = TAU * (t * 1.56 + j as f32 * 0.13);
                let wave = (pulse.sin().max(0.) * size).powi(2);
                vec3(
                    side * (3.45 + 0.62 * j as f32 + 0.46 * pulse.cos()),
                    0.045 + wave * (1.26 - j as f32 * 0.21),
                    dir * (1.75 + 19.7 * t),
                )
            };
            let mut previous = curl(0.);
            let color = if j == 1 { AMBER } else { JADE };
            for i in 1..=12 {
                let f = i as f32 / 12.;
                let next = curl(f);
                let wake = Vec3::X * side * (0.12 * size * (1. - 0.64 * f));
                if i < 6 {
                    m.quad(
                        previous - wake,
                        previous + wake,
                        next + wake,
                        next - wake,
                        color,
                        1.6,
                    );
                } else if i % 2 == 0 {
                    m.tri(previous - wake, previous + wake, next, PAPER, 1.51);
                }
                previous = next;
            }
            let tip = curl(0.);
            let front = (tip - curl(0.1)).normalize_or(Vec3::Z * dir);
            let span = Vec3::Y.cross(front) * (0.161 * size);
            let head = front * (0.32 * size);
            // Level the leading fold over the water at the top and
            // bottom of each leap. Only the printed wake touches down.
            let reach = tip.y - 0.036;
            pleat(
                m,
                tip,
                head.with_y(head.y.clamp(-reach, reach)),
                span,
                color,
            );
            for s in [-1., 1.] {
                let rear = curl(0.15);
                m.tri(
                    tip,
                    rear,
                    rear + span * (1.84 * s) + Vec3::Y * (0.15 * size),
                    PAPER,
                    1.47,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests;

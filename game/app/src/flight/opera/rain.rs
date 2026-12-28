//! Rain gallery race. Three paper fans hang on loft threads, each opened
//! around a clear throat. Wet gauze frames the climb, a lantern
//! boat sculls up the east channel, a silk mark sends the mask off the
//! boards and a lit carpet receives it on the west deck.
mod boat;
#[cfg(test)]
mod tests;
use super::*;
use crate::flight::{guidance::Waymark, wayfinding};
use boat::vessel;

const INDIGO: u32 = 0x171834;
const VERMILION: u32 = 0xe63f29;
const IVORY: u32 = 0xffefcd;
const WINE: u32 = 0x6f1a42;
const GOLD: u32 = 0xe2a24e;
const PAPER: u32 = 0xffd79c;
const LAMP: u32 = 0xffb35c;
const RAIN: u32 = 0x80b9ce;
const WET: u32 = 0xbfe8f4;
const SLATE: u32 = 0x8b8199;
const ROBE: u32 = 0x2e315f;
const STRAW: u32 = 0xb98b55;
const SKIN: u32 = 0xe39e75;
const BOARDS: u32 = 0x3a1d2e;
/// Upper rows sit in the loft shadow. Lower rows catch the box lamps.
const GAUZE: [[u32; 2]; 3] = [
    [0x33254a, 0x201a36],
    [0x53436e, 0x302453],
    [0x98516f, 0x52234b],
];

/// The gameplay gate keeps this radius clear. Nothing is drawn inside it.
use cf_gameplay::flight::journey::opera::reprise::{CLEAR, FINISH, GATES, START, fan_normal};
/// Threads disappear into the fly loft above the beams.
const LOFT: f32 = 22.6;
/// The boat channel runs between the flooded stalls and the prompter.
const CHANNEL: f32 = 4.75;
const SOUTH: f32 = 18.;
const NORTH: f32 = -14.;
/// The weather leans the same way on every cloth and tassel.
const WIND: Vec3 = vec3(-0.55, 0., -0.835);
// Two facets per fold, with a forward ridge on the centre line.
const PLEATS: usize = 24;

/// Hanging gauze. The batten runs between the two top points and the
/// cords climb to the anchors. Drops are lengths at either end.
struct Veil {
    top: [Vec3; 2],
    anchor: [Vec3; 2],
    drop: [f32; 2],
    strips: usize,
    rows: usize,
    phase: f32,
}

const VEILS: [Veil; 3] = [
    // Over the climb between the first and second fans. The hem stays
    // above every camera line to the top of the moon.
    Veil {
        top: [vec3(-3.6, 20.3, 3.5), vec3(3.4, 20.3, 2.7)],
        anchor: [vec3(-3.4, LOFT, 3.5), vec3(3.2, LOFT, 2.7)],
        drop: [3., 3.7],
        strips: 9,
        rows: 4,
        phase: 0.3,
    },
    // Beside the long descent, parallel to it and five metres west.
    Veil {
        top: [vec3(-9., 20.3, 1.6), vec3(-15.2, 20.3, -3.9)],
        anchor: [vec3(-9.2, LOFT, 1.6), vec3(-15., LOFT, -3.9)],
        drop: [4.7, 5.8],
        strips: 11,
        rows: 5,
        phase: 2.1,
    },
    // Keep the valance above the sightline to the west carpet.
    Veil {
        top: [vec3(-16.3, 11.2, -4.9), vec3(-16.3, 11.2, -11.1)],
        anchor: [vec3(-16.5, 11.3, -4.9), vec3(-16.5, 11.3, -11.1)],
        drop: [0.72, 0.95],
        strips: 8,
        rows: 3,
        phase: 4.4,
    },
];

/// Reduced motion slows the clock, softens every sway and removes the
/// quick flutter and pulses. Drips need the particle layer.
#[derive(Clone, Copy)]
struct Air {
    t: f32,
    sway: f32,
    lively: bool,
    drops: bool,
}

impl Air {
    fn new(t: f32, motion: Motion) -> Self {
        let lively = motion != Motion::Reduced;
        Self {
            t: if lively { t } else { t * 0.4 },
            sway: if lively { 1. } else { 0.25 },
            lively,
            drops: motion == Motion::Full,
        }
    }

    fn gust(self, phase: f32) -> f32 {
        let t = self.t;
        self.sway * (0.6 * (t * 0.73 + phase).sin() + 0.4 * (t * 1.61 + phase * 1.7).sin())
    }

    fn wave(self, rate: f32, phase: f32) -> f32 {
        self.sway * (self.t * rate + phase).sin()
    }

    fn flutter(self, phase: f32) -> f32 {
        if self.lively {
            (self.t * 4.3 + phase).sin()
        } else {
            0.
        }
    }

    fn pulse(self, rate: f32) -> f32 {
        if self.lively {
            0.5 + 0.5 * (self.t * rate).sin()
        } else {
            0.5
        }
    }

    /// A repeating 0..1 age, or a fixed one when motion is reduced.
    fn age(self, rate: f32, phase: f32, still: f32) -> f32 {
        if self.lively {
            (self.t * rate + phase).rem_euclid(1.)
        } else {
            still
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cue {
    Idle,
    Next,
    Scored,
    Done,
    Won,
    Lost,
}

impl Cue {
    fn of(index: usize, stage: usize) -> Self {
        let gate = index + 1;
        match stage {
            0 if index == 0 => Self::Next,
            0 => Self::Idle,
            1..=3 if gate == stage => Self::Next,
            2..=4 if gate + 1 == stage => Self::Scored,
            1..=3 if gate < stage => Self::Done,
            1..=3 => Self::Idle,
            4 => Self::Done,
            5 => Self::Won,
            _ => Self::Lost,
        }
    }
}

/// The boat and the study camera share the course down the east aisle.
pub(super) fn channel(progress: f32) -> Vec3 {
    let z = SOUTH + (NORTH - SOUTH) * progress.clamp(0., 1.);
    vec3(CHANNEL + 0.11 * (z * 0.37).sin(), WATER, z)
}

/// Stage 0 waits, 1 to 3 name the next fan, 4 lands, 5 wins and 6
/// misses. The boat travels from the south (0) to the north (1).
pub(super) fn draw(
    m: &mut Mesh,
    t: f32,
    motion: Motion,
    stage: usize,
    boat: f32,
    mark: Waymark,
    ready: bool,
) {
    let old = m.material;
    let air = Air::new(t.max(0.), motion);
    // Guidance pulses run on the mark. The wind keeps its own clock.
    let mark = mark.timed(air.t).stilled(!air.lively);
    for veil in &VEILS {
        hang(m, air, veil);
    }
    // The live fan, the flag and the carpet are the course. With guidance
    // off they stay lit and keep swaying in the wind, but stop pulsing.
    launch(m, air, START, GATES[0], stage == 0, mark);
    for (i, at) in GATES.into_iter().enumerate() {
        let cue = Cue::of(i, stage);
        m.hoop(|m| {
            fan(m, air, i, at, cue, mark);
            if cue == Cue::Next {
                let to = GATES.get(i + 1).copied().unwrap_or(FINISH);
                wayfinding::vane(m, at, fan_normal(i), CLEAR, to, mark);
            }
        });
    }
    course(m, stage, mark, ready);
    carpet(m, air, FINISH, stage, ready, mark);
    if boat.is_finite() {
        vessel(m, air, boat.clamp(0., 1.));
    }
    m.material = old;
}

// The one beat a guidance cue pulses on: still at Off and under Steady
// camera or reduced motion, where `Air::pulse` also rests at 0.5.
fn beat(mark: Waymark, rate: f32) -> f32 {
    if mark.still() {
        0.5
    } else {
        0.5 + 0.5 * (mark.clock() * rate).sin()
    }
}

// Keep the departure visible as the camera swings through the just-scored
// fan. In particular the crane hands off down and left before the pearl
// has come fully into view.
fn course(m: &mut Mesh, stage: usize, mark: Waymark, ready: bool) {
    let (from, to, heading) = match stage {
        0 | 1 => (START, GATES[0], Vec3::NEG_Z),
        2 | 3 => (GATES[stage - 2], GATES[stage - 1], fan_normal(stage - 2)),
        4 => (GATES[2], FINISH + Vec3::Y * 0.6, fan_normal(2)),
        _ => return,
    };
    wayfinding::trail(m, from, to, heading, mark);
    if stage >= 3 {
        let strength = if stage == 3 { 0.48 * mark.route() } else { 1. };
        if strength > 0. {
            m.hoop(|m| pennant(m, strength, ready, mark));
        }
    }
}

// The near corner drops below the frame on the pearl dive. Hang one
// swallowtail on the far end of the lip, above the actual landing.
const FOOT: Vec3 = vec3(1.35, 0.27, -1.78);

pub(in crate::flight) fn finish_lamp() -> Vec3 {
    FINISH + FOOT + vec3(0.62, 3.6, 0.)
}

// The flag marks the landing at every level. Turning jade times Drop,
// which is guidance.
fn pennant(m: &mut Mesh, strength: f32, ready: bool, mark: Waymark) {
    let ready = ready && mark.shown();
    let foot = FINISH + FOOT;
    let crown = finish_lamp();
    let point = crown - Vec3::Y * 1.48;
    let glow = strength * (1.84 + 0.2 * beat(mark, 2.6));
    m.material = Material::Silk;
    let thread = if ready { MINT } else { HONEY };
    stripe(m, foot, point, Vec3::Z * (0.04 * strength), thread, glow);
    let spread = vec3(-0.68, 0., 0.73);
    let folds = if ready {
        [0x138678, 0x085062]
    } else {
        [VERMILION, WINE]
    };
    for sign in [-1., 1.] {
        let wing = crown + spread * (0.84 * sign) - Vec3::Y * 0.11;
        let mid = point + Vec3::Y * 0.66 + vec3(0.17, 0., 0.12);
        let edge = wing + spread * (0.15 * sign) + Vec3::Y * 0.18;
        m.tri(crown, mid, wing, folds[usize::from(sign > 0.)], strength);
        m.tri(
            wing,
            mid,
            point,
            if ready || sign < 0. { thread } else { PAPER },
            glow,
        );
        m.tri(wing, point, edge, INDIGO, 0.24);
        m.tri(crown, wing, edge, GOLD, glow * 0.71);
    }
    light(m, crown, 0.24, thread, glow);
    if ready {
        // Both colour and shape change, even with all motion turned down.
        for s in [-1., 1.] {
            stripe(
                m,
                point + spread * (0.42 * s) - Vec3::Y * 0.16,
                point - Vec3::Y * 0.62,
                Vec3::Y * 0.065,
                MINT,
                glow,
            );
        }
    }
}

pub(super) fn invitation(m: &mut Mesh, t: f32, motion: Motion, mark: Waymark) {
    let air = Air::new(t, motion);
    let mark = mark.timed(air.t).stilled(!air.lively);
    launch(m, air, START, GATES[0], true, mark);
    vessel(m, air, 0.);
}

/// A flat stripe whose face points up.
fn lay(m: &mut Mesh, a: Vec3, b: Vec3, half: f32, color: u32, glow: f32) {
    let w = Vec3::Y.cross(b - a).normalize_or_zero() * half;
    stripe(m, a, b, w, color, glow);
}

/// A flat ring on the water or a floor, facing up.
fn halo(m: &mut Mesh, center: Vec3, r: f32, width: f32, segments: usize, color: u32, glow: f32) {
    let dir = |x: f32| vec3(x.cos(), 0., x.sin());
    for k in 0..segments {
        let a = TAU * k as f32 / segments as f32;
        let b = TAU * (k + 1) as f32 / segments as f32;
        m.quad(
            center + dir(a) * r,
            center + dir(b) * r,
            center + dir(b) * (r + width),
            center + dir(a) * (r + width),
            color,
            glow,
        );
    }
}

/// Cord, double knot and a four-strand skirt. It leans with the wind.
#[allow(clippy::too_many_arguments)]
fn tassel(
    m: &mut Mesh,
    air: Air,
    top: Vec3,
    length: f32,
    across: Vec3,
    color: u32,
    glow: f32,
    phase: f32,
) {
    let swing = 0.22 * air.gust(phase) + 0.06 * air.flutter(phase * 1.7);
    let down = (Vec3::NEG_Y + WIND * swing).normalize_or_zero();
    let across = (across - down * across.dot(down)).normalize_or_zero();
    let depth = across.cross(down);
    let knot = top + down * (length * 0.5);
    stripe(m, top, knot, across * 0.011, GOLD, 0.8);
    let s = 0.02 + 0.05 * length;
    for w in [across, depth] {
        m.quad(
            knot - down * s,
            knot + w * s,
            knot + down * s,
            knot - w * s,
            color,
            glow,
        );
    }
    let head = knot + down * s;
    for k in 0..4 {
        let o = (k as f32 - 1.5) * s * 0.55;
        let tip = head + down * (length * 0.45) + across * (o * 1.6) + depth * (o * 0.4);
        m.tri(
            head + across * (o - s * 0.2),
            head + across * (o + s * 0.2),
            tip,
            color,
            glow * 0.8,
        );
    }
}

/// Each strip is pleated about one continuous ridge. The free edges
/// part below the batten and rake back into a pair of long scallops.
fn hang(m: &mut Mesh, air: Air, v: &Veil) {
    let [a, b] = v.top;
    let along = (b - a).normalize_or_zero();
    let facing = along.cross(Vec3::Y);
    let into = facing.dot(WIND);
    let slide = along.dot(WIND);
    let count = v.strips as f32;
    let pitch = (b - a).length() / count;
    m.material = Material::Timber;
    m.tube(
        a - along * 0.18,
        b + along * 0.18,
        0.054,
        0.054,
        5,
        WOOD,
        0.36,
    );
    for (top, anchor) in [
        (a + along * 0.1, v.anchor[0]),
        (b - along * 0.1, v.anchor[1]),
    ] {
        stripe(m, top, anchor, along * 0.015, BRASS, 0.55);
    }
    for s in 0..v.strips {
        let mid = (s as f32 + 0.5) / count;
        let fullness = (mid * TAU + v.phase * 0.22).sin().abs();
        let fall = v.drop[0] + (v.drop[1] - v.drop[0]) * mid;
        let length = fall * (0.68 + 0.29 * fullness);
        let phase = v.phase + s as f32 * 0.49;
        // One cross section per row, shared by the two faces and their seams.
        let cloth = |k: f32| {
            let g = air.gust(phase - k * 1.4);
            let bend = k * (0.5 + 0.5 * k);
            let curl = air.flutter(phase * 2.1 + k * 6.);
            let p = a.lerp(b, mid) - Vec3::Y * (length * k)
                + facing * ((into * 0.22 + g * (0.3 + 0.35 * into.abs()) + curl * 0.043) * bend)
                + along * (g * slide * 0.18 * bend)
                + Vec3::Y * (g.abs() * 0.12 * k * k);
            let width = along * (pitch * (0.48 - 0.115 * bend)) + facing * (0.13 * g * k);
            let keel =
                facing * (pitch * (0.14 + 0.11 * k + 0.03 * curl * k)) - Vec3::Y * (0.16 * bend);
            [p - width, p + keel, p + width]
        };
        m.material = Material::Silk;
        let mut top = cloth(0.);
        for row in 0..v.rows {
            let end = (row + 1) as f32 / v.rows as f32;
            let hem = cloth(0.94 * end);
            let colors = GAUZE[row * GAUZE.len() / v.rows];
            for (i, dye) in colors.into_iter().enumerate() {
                m.quad(
                    top[i],
                    top[i + 1],
                    hem[i + 1],
                    hem[i],
                    dye,
                    0.33 + 0.18 * end,
                );
            }
            top = hem;
        }
        let edge = cloth(1.);
        let tip = edge[1] - Vec3::Y * (0.16 + 0.21 * fullness) + WIND * (0.08 * air.gust(phase));
        for i in 0..2 {
            m.quad(
                top[i],
                top[i + 1],
                edge[i + 1],
                edge[i],
                [GOLD, BRASS][i],
                0.78,
            );
            m.tri(edge[i], edge[i + 1], tip, [VERMILION, WINE][i], 0.57);
        }
        if s % 3 == 1 {
            m.material = Material::Rain;
            let wick = tip - Vec3::Y * (0.22 + 0.12 * fullness);
            stripe(m, tip, wick, along * 0.011, GOLD, 0.84);
            let bead = wick - Vec3::Y * 0.10;
            m.quad(
                wick,
                bead + along * 0.052,
                bead - Vec3::Y * 0.11,
                bead - along * 0.052,
                RAIN,
                0.94,
            );
            if air.drops {
                let age = air.age(0.67, phase, 0.);
                let p = bead - Vec3::Y * (0.12 + 1.74 * age * age);
                m.tri(
                    p + along * 0.017,
                    p - along * 0.017,
                    p - Vec3::Y * 0.16,
                    WET,
                    1.1,
                );
            }
        }
    }
}

/// The two floor marks share the same pierced fan. Exposed sticks
/// leave a dark crescent between the silk and the pin.
fn inlay(m: &mut Mesh, pivot: Vec3, ahead: Vec3, radius: f32, spread: f32, glow: f32, rim: u32) {
    let across = ahead.cross(Vec3::Y);
    let ray = |k: f32| {
        let a = spread * (k / 5. - 1.);
        (ahead * a.cos() + across * a.sin()) * radius
    };
    for j in 0..10 {
        let a = ray(j as f32);
        let b = ray(j as f32 + 1.);
        let mid = ray(j as f32 + 0.5);
        let shade = if j % 2 == 0 { GOLD } else { 0xad5731 };
        let stick = |u: f32| pivot + a.lerp(b, u) * 0.45;
        m.tri(pivot, stick(0.41), stick(0.59), PAPER, glow);
        for (inner, outer, dye, light) in [
            (0.45, 0.51, rim, glow),
            (0.51, 0.88, shade, glow * 0.76),
            (0.88, 0.94, VERMILION, glow * 0.73),
        ] {
            m.quad(
                pivot + a * inner,
                pivot + a * outer,
                pivot + b * outer,
                pivot + b * inner,
                dye,
                light,
            );
        }
        m.tri(pivot + a * 0.94, pivot + mid, pivot + b * 0.94, rim, glow);
    }
}

/// The pad calls the start while the run waits: a pulsing glow and two
/// split streamers that echo the lifted shoulders of the first fan. This
/// is guidance. With guidance off the plain pad stays.
fn launch(m: &mut Mesh, air: Air, start: Vec3, toward: Vec3, waiting: bool, mark: Waymark) {
    let call = waiting && mark.shown();
    let glow = if call {
        1.12 + 0.27 * beat(mark, 2.4)
    } else {
        0.57
    };
    let (c, ahead, across) = pad(m, start, toward, glow);
    if !call {
        return;
    }
    let at = |x: f32, z: f32| c + across * x + ahead * z;
    m.material = Material::Silk;
    for sign in [-1., 1.] {
        let streamer = |u: f32| {
            let g = air.gust(sign * 1.7 + u * 2.2);
            let bow = (u * PI).sin();
            let p = at(
                sign * (0.93 + 0.24 * bow - 0.24 * u * u + 0.09 * g * u),
                -0.23 + 0.98 * u * u + 0.08 * g * u,
            ) + Vec3::Y * (1.63 * u);
            let w = (across * sign + ahead * (0.9 - 1.7 * u)) * (0.14 - 0.09 * u);
            [p - w, p + ahead * 0.081, p + w]
        };
        let mut low = streamer(0.);
        for j in 1..=7 {
            let high = streamer(j as f32 / 7.);
            let colors = if j == 2 || j == 7 {
                [HONEY, GOLD]
            } else {
                [VERMILION, WINE]
            };
            for (i, dye) in colors.into_iter().enumerate() {
                m.quad(low[i], high[i], high[i + 1], low[i + 1], dye, glow * 0.86);
            }
            low = high;
        }
        for i in 0..2 {
            m.tri(
                low[i],
                low[i + 1],
                low[i * 2] + ahead * 0.19 + Vec3::Y * 0.23,
                PAPER,
                glow,
            );
        }
    }
}

/// A lacquer lozenge with one long gilt arrowhead along the first leg.
/// Fixed art. Keep the centre open at mask height. Returns its centre,
/// heading and side.
fn pad(m: &mut Mesh, start: Vec3, toward: Vec3, glow: f32) -> (Vec3, Vec3, Vec3) {
    let c = start.with_y(0.078);
    let ahead = (toward - start).with_y(0.).normalize_or(Vec3::NEG_Z);
    let across = ahead.cross(Vec3::Y);
    let at = |x: f32, z: f32| c + across * x + ahead * z;
    m.material = Material::Silk;
    for sign in [-1., 1.] {
        let border = [
            at(0., -1.23),
            at(0.93 * sign, -0.58),
            at(1.09 * sign, 0.36),
            at(0.72 * sign, 0.95),
            at(0., 1.48),
        ];
        for &[a, b] in border.array_windows() {
            let band = |p: Vec3, k: f32| c.lerp(p, k);
            m.tri(c, band(a, 0.88), band(b, 0.88), INDIGO, 0.43);
            m.quad(
                band(a, 0.88),
                band(a, 0.92),
                band(b, 0.92),
                band(b, 0.88),
                HONEY,
                glow,
            );
            m.quad(band(a, 0.92), a, b, band(b, 0.92), VERMILION, 0.81);
        }
        let lift = Vec3::Y * 0.008;
        m.tri(
            at(sign * 0.34, 0.71) + lift,
            at(0., 1.99) + lift,
            at(0., 1.23) + lift,
            PAPER,
            glow,
        );
    }
    let pivot = at(0., -0.39) + Vec3::Y * 0.012;
    inlay(m, pivot, ahead, 0.97, 1.14, glow, PAPER);
    halo(m, pivot + Vec3::Y * 0.005, 0.135, 0.052, 12, HONEY, glow);
    (c, ahead, across)
}

/// A six-sided lantern with a pinched foot and a folded paper belly.
/// The corner lights and the fan pivots are cut from the same pattern.
fn light(m: &mut Mesh, p: Vec3, size: f32, dye: u32, glow: f32) {
    let up = Vec3::Y * size;
    let edge = |i: i32| {
        let a = i as f32 * TAU / 6.;
        vec3(a.sin(), 0., a.cos()) * size
    };
    m.material = Material::Silk;
    for j in 0..6 {
        let side = |v: Vec3| {
            [
                p - up * 1.32,
                p - up * 0.92 + v * 0.57,
                p + v,
                p + up * 0.92 + v * 0.57,
                p + up * 1.32,
            ]
        };
        let a = side(edge(j));
        let b = side(edge(j + 1));
        let lum = if j % 2 == 0 { glow } else { glow * 0.76 };
        m.tri(a[0], a[1], b[1], BRASS, 0.66);
        m.quad(a[1], a[2], b[2], b[1], dye, lum * 0.84);
        m.quad(a[2], a[3], b[3], b[2], dye, lum);
        m.tri(a[3], a[4], b[3], GOLD, 0.86);
    }
}

/// The scored plane runs through the sharp inner lip. Two different
/// bevels distinguish the approach face from the return side, and the
/// enamel between them keeps the hoop solid at grazing angles.
// How brightly a fan's thread shines. The live fan's pulse calls the next
// opening, so it runs on the mark's beat.
fn shine(cue: Cue, mark: Waymark) -> f32 {
    match cue {
        Cue::Next => 1.84 + 0.24 * beat(mark, 3.2),
        Cue::Idle => 0.36,
        Cue::Scored => 0.32,
        Cue::Done | Cue::Won => 0.19,
        Cue::Lost => 0.27,
    }
}

// A fan rim: live, scored or spent. Its shine pulses on the mark.
fn rim(m: &mut Mesh, at: Vec3, normal: Vec3, cue: Cue, thread: u32, mark: Waymark) {
    let shine = shine(cue, mark);
    let right = normal.cross(Vec3::Y);
    let section = |k: i32| {
        let a = TAU * (k % 32) as f32 / 32.;
        let dir = right * a.sin() + Vec3::Y * a.cos();
        let shoulder = at + dir * (CLEAR + if cue == Cue::Next { 0.26 } else { 0.083 });
        // Even the middle of the chord stays outside CLEAR.
        [
            at + dir * (CLEAR + 0.025),
            shoulder - normal * 0.15,
            shoulder + normal * 0.086,
            shoulder + dir * 0.13 - normal * 0.105,
        ]
    };
    m.material = Material::Bronze;
    let mut a = section(0);
    for j in 1..=32 {
        let b = section(j);
        if cue == Cue::Next {
            // The black lacquer lip cuts the warm thread out of the moon.
            // Only the approach face is lit. The reverse is dark oxblood.
            m.quad(a[0], b[0], b[1], a[1], thread, shine);
            m.quad(a[1], b[1], b[3], a[3], INK, 0.29);
            m.quad(a[3], b[3], b[2], a[2], WINE, 0.39);
            m.quad(a[2], b[2], b[0], a[0], MULBERRY, 0.47);
        } else {
            // A spent ring keeps only a few jade stitches on the wire.
            let stitch = cue == Cue::Scored && j % 4 == 0;
            let dye = if stitch { MINT } else { thread };
            m.quad(
                a[0],
                b[0],
                b[1],
                a[1],
                dye,
                if stitch { 0.84 } else { shine },
            );
            m.quad(a[1], b[1], b[2], a[2], INDIGO, 0.26);
        }
        a = b;
    }
}

/// A pair of lacquer spars flank each valley. Pulling the spars closer
/// together deepens the fold without moving the flight aperture.
// The live fan is the course, so it stays lit at every level. Its pulse
// calls the next opening, so it runs on the mark's beat.
fn fan(m: &mut Mesh, air: Air, index: usize, at: Vec3, cue: Cue, mark: Waymark) {
    let normal = fan_normal(index);
    let right = normal.cross(Vec3::Y);
    let shine = shine(cue, mark);
    let (thread, paper, spread) = match cue {
        Cue::Next => (0xffb638, 0.94, 1.),
        Cue::Idle => (0x8e5c51, 0.39, 0.36),
        Cue::Scored => (0x225062, 0.23, 0.12),
        Cue::Done | Cue::Won => (0x262742, 0.15, 0.06),
        Cue::Lost => (SLATE, 0.21, 0.12),
    };
    rim(m, at, normal, cue, thread, mark);
    let tilt: f32 = match index {
        0 => 0.17,
        1 => -0.43,
        _ => 0.,
    };
    let up = Vec3::Y * tilt.cos() + right * tilt.sin();
    let across = normal.cross(up);
    let seed = index as f32 * 2.3;
    let span = 0.86 + 1.74 * spread;
    let scale = 0.66 + 0.34 * spread;
    let (accent, shade) = match cue {
        Cue::Next => (VERMILION, 0x841932),
        Cue::Idle => (0x8b2845, 0x4f1936),
        Cue::Scored => (0x285569, 0x17273e),
        _ => (0x33304a, INDIGO),
    };
    let mut last = [Vec3::ZERO; 6];
    for j in 0..=PLEATS {
        let t = 2. * j as f32 / PLEATS as f32 - 1.;
        let a = t * span;
        let ray = up * a.cos() + across * a.sin();
        let tangent = across * a.cos() - up * a.sin();
        let ridge = j.is_multiple_of(2);
        // A steep breaking crest, a long banking wing and a shell
        // with two swept points low on its sides.
        let u = t.abs();
        let reach = match index {
            0 => 0.42 + 1.10 * (1. - u).powi(2) + 0.31 * (TAU * u).sin().abs(),
            1 => {
                0.44 + 0.88 * (PI * (0.52 + 0.42 * t)).cos().abs() * (1. - u.powi(6))
                    + 0.69 * (1. - u)
                    + 0.24 * t
            }
            _ => 0.63 + 0.45 * (1. - u) + 0.67 * (PI * u).sin().powi(4),
        };
        let swing = 0.065 * air.gust(seed + 3. * t) + 0.022 * air.flutter(seed + 7. * t);
        let root = at + ray * (CLEAR + 0.18);
        let foot = root + ray * (0.12 + scale * 0.13) + normal * if ridge { -0.099 } else { 0.099 };
        let depth = if ridge { -0.29 } else { 0.22 };
        let end = foot
            + ray * (reach * scale + if ridge { 0.14 } else { -0.08 })
            + normal * (depth + swing);
        let edge = [
            foot,
            foot.lerp(end, 0.09),
            foot.lerp(end, 0.67),
            foot.lerp(end, 0.72),
            foot.lerp(end, 0.95),
            end,
        ];
        if j > 0 {
            m.material = Material::Silk;
            let face = if ridge { accent } else { shade };
            let deep = if ridge { 0x353764 } else { INDIGO };
            let leaf = if j.abs_diff(PLEATS / 2) < 3 {
                deep
            } else {
                face
            };
            for (k, (dye, bright)) in [
                (GOLD, 1.03),
                (leaf, 0.78),
                (BRASS, 1.),
                (deep, 0.72),
                (GOLD, 1.12),
            ]
            .into_iter()
            .enumerate()
            {
                m.quad(
                    last[k],
                    edge[k],
                    edge[k + 1],
                    last[k + 1],
                    dye,
                    paper * bright,
                );
            }
        }
        last = edge;
        if !ridge {
            continue;
        }
        m.material = Material::Bronze;
        let width = tangent * (0.036 + 0.019 * spread);
        m.quad(
            root - width,
            root + width,
            foot + width * 0.53,
            foot - width * 0.53,
            GOLD,
            paper,
        );
        // The gold stick tapers to the tip. Its bevel stays visible
        // from the side when the paper has folded nearly shut.
        let bead = foot - normal * 0.07;
        for sign in [-1., 1.] {
            let side = foot + width * (0.53 * sign);
            m.tri(
                side,
                bead,
                end,
                if sign > 0. { HONEY } else { BRASS },
                paper + 0.09,
            );
            m.tri(side, bead, root, GOLD, paper);
        }
        if j.abs_diff(PLEATS / 2) == 2 {
            stripe(m, end, end.with_y(LOFT), right * 0.012, GOLD, 0.5);
        }
        if air.drops && ray.y < -0.1 {
            let age = air.age(0.7, j as f32 * 0.29 + seed, 0.);
            let p = end - Vec3::Y * (age * age * 2.3);
            m.material = Material::Rain;
            m.tri(
                p - right * 0.014,
                p + right * 0.014,
                p - Vec3::Y * 0.16,
                RAIN,
                0.9 - age * 0.3,
            );
        }
    }

    // Fold the indigo backing into the spars behind each paper cutout.
    let pin = at + up * (CLEAR + 0.4 + 0.55 * scale) - normal * 0.42;
    let cut = |x: f32, y: f32, d: f32| pin + (across * x + up * y - normal * d) * scale;
    m.material = Material::Silk;
    let ridge = cut(0., 0.43, -0.034);
    let heel = cut(0., -0.51, -0.045);
    for sign in [-1., 1.] {
        let wing = cut(sign * 1.23, 0.21, -0.18);
        let corner = cut(sign * 0.96, -0.31, -0.14);
        let folded = cut(sign * 0.64, 0.53, -0.13);
        m.quad(heel, ridge, folded, corner, INDIGO, 0.43);
        m.tri(corner, folded, wing, 0x33335e, 0.53);
        m.tri(
            wing,
            corner,
            at + up * (CLEAR + 0.65) + across * (0.72 * sign * scale),
            WINE,
            0.44,
        );
        stripe(m, heel, corner, up * 0.023, GOLD, paper);
        stripe(m, corner, wing, across * 0.026, GOLD, paper);
    }
    m.material = Material::Porcelain;
    match index {
        0 => breaker(m, cut, paper),
        1 => crane(m, cut, paper),
        _ => pearl(m, cut, paper),
    }
    // The brass fork carries a lamp below the rim even when folded.
    let pivot = at - up * (CLEAR + 0.57);
    for sign in [-1., 1.] {
        let out = across * sign;
        let seat = at - up * (CLEAR + 0.053) + out * 0.73;
        let elbow = seat - up * 0.22 + out * 0.09;
        m.quad(
            seat,
            elbow,
            pivot - up * 0.08,
            pivot + up * 0.09,
            shade,
            paper,
        );
        stripe(m, elbow, pivot - up * 0.09, up * 0.024, GOLD, paper + 0.18);
    }
    light(m, pivot, 0.225, thread, shine * 0.93);
    tassel(
        m,
        air,
        pivot - Vec3::Y * 0.28,
        0.87,
        right,
        accent,
        paper + 0.19,
        seed,
    );
}

/// A rising wave curls away from a vermilion sun. The dark cut
/// between the lip and the undertow is open to the folded paper.
fn breaker(m: &mut Mesh, p: impl Fn(f32, f32, f32) -> Vec3, glow: f32) {
    let sun = p(0.68, 0.23, 0.015);
    let disc = |i: i32| {
        let a = (i % 10) as f32 * TAU / 10.;
        p(0.68 + 0.37 * a.cos(), 0.23 + 0.37 * a.sin(), -0.035)
    };
    for j in 0..10 {
        m.tri(sun, disc(j), disc(j + 1), VERMILION, glow);
    }
    let base = p(-1.27, -0.39, -0.06);
    let heel = p(-0.34, -0.49, 0.05);
    let knee = p(-0.45, 0.19, 0.09);
    let lip = p(-0.18, 0.58, 0.085);
    let curl = p(0.16, 0.39, 0.09);
    let throat = p(-0.16, 0.13, 0.15);
    let run = p(0.19, -0.27, 0.13);
    let tail = p(1.29, -0.18, -0.04);
    m.tri(base, heel, knee, 0x357ca0, glow);
    m.tri(base, knee, lip, WET, glow);
    m.quad(heel, knee, lip, throat, 0x68bcd2, glow);
    m.tri(lip, throat, curl, WET, glow);
    m.tri(heel, throat, run, 0x4085af, glow);
    m.tri(heel, run, tail, RAIN, glow);
    m.tri(run, tail, p(0.88, -0.045, 0.11), IVORY, glow);
    let peak = p(0.06, 0.77, 0.16);
    let finger = p(0.49, 0.53, 0.12);
    m.tri(knee, lip, peak, PAPER, glow);
    m.quad(lip, peak, finger, curl, IVORY, glow);
    m.tri(curl, finger, p(0.56, 0.26, 0.14), PAPER, glow);
    m.tri(curl, p(0.34, 0.43, 0.15), p(0.29, 0.17, 0.19), IVORY, glow);
    m.tri(
        base,
        p(-0.75, -0.31, 0.14),
        p(-0.39, 0.13, 0.19),
        IVORY,
        glow,
    );
}

/// The neck leads left into the bank. One wing turns down, the other
/// separates into three long ivory fingers against the loft.
fn crane(m: &mut Mesh, p: impl Fn(f32, f32, f32) -> Vec3, glow: f32) {
    let chest = p(-0.32, -0.09, 0.16);
    let keel = p(0.03, -0.26, 0.10);
    let shoulder = p(-0.08, 0.14, 0.19);
    let tail = p(0.81, -0.12, 0.05);
    let elbow = p(0.39, 0.61, 0.10);
    let wing = p(1.33, 0.92, -0.06);
    m.tri(chest, p(-0.74, -0.56, 0.), p(0.16, -0.17, 0.), RAIN, glow);
    m.tri(keel, p(-0.51, -0.61, 0.), p(0.32, -0.21, 0.), WET, glow);
    m.tri(keel, tail, p(1.32, -0.34, -0.08), GOLD, glow);
    m.tri(shoulder, tail, p(1.29, 0.01, -0.06), PAPER, glow);
    m.tri(shoulder, elbow, wing, IVORY, glow);
    m.tri(shoulder, wing, p(0.62, 0.29, 0.08), PAPER, glow);
    m.tri(
        shoulder,
        p(1.24, 0.61, 0.02),
        p(0.48, 0.12, 0.13),
        IVORY,
        glow,
    );
    m.tri(
        shoulder,
        p(1.09, 0.34, 0.08),
        p(0.42, -0.01, 0.12),
        WET,
        glow,
    );
    m.tri(chest, shoulder, keel, WET, glow);
    m.tri(keel, shoulder, tail, IVORY, glow);
    let neck = p(-0.71, 0.32, 0.14);
    let cheek = p(-0.78, 0.2, 0.12);
    let brow = p(-0.99, 0.39, 0.08);
    m.quad(cheek, chest, shoulder, neck, IVORY, glow);
    m.tri(cheek, brow, neck, PAPER, glow);
    m.tri(brow, p(-0.84, 0.50, 0.09), neck, VERMILION, glow);
    m.tri(brow, cheek, p(-1.41, 0.28, -0.05), GOLD, glow);
    m.tri(
        p(-0.94, 0.35, 0.15),
        p(-0.83, 0.35, 0.15),
        p(-0.89, 0.3, 0.15),
        INK,
        0.3,
    );
}

/// Ivory shell valves sweep down to a pearl. A sharp pendant under the
/// nacre points through the last fan toward the deck.
fn pearl(m: &mut Mesh, p: impl Fn(f32, f32, f32) -> Vec3, glow: f32) {
    for sign in [-1., 1.] {
        let root = p(sign * 0.12, -0.39, 0.11);
        let fold = p(sign * 0.54, 0.17, 0.08);
        let high = p(sign * 0.89, 0.68, -0.03);
        let flare = p(sign * 1.29, 0.45, -0.05);
        let low = p(sign * 0.91, -0.14, 0.015);
        m.tri(root, fold, high, GOLD, glow);
        m.tri(root, high, flare, IVORY, glow);
        m.tri(root, flare, low, RAIN, glow);
        m.tri(
            root,
            p(sign * 1.21, 0.02, 0.06),
            p(sign * 0.73, -0.29, 0.07),
            PAPER,
            glow,
        );
        m.tri(
            root,
            p(sign * 0.84, -0.28, 0.04),
            p(0., -0.59, 0.02),
            GOLD,
            glow,
        );
    }
    let rim = |i: i32| {
        let a = (i % 12) as f32 * TAU / 12.;
        p(0.36 * a.cos(), 0.12 + 0.36 * a.sin(), 0.075)
    };
    let heart = p(-0.07, 0.23, 0.37);
    for j in 0..12 {
        let dye = match j {
            1..=4 => IVORY,
            6..=9 => RAIN,
            _ => WET,
        };
        m.tri(heart, rim(j), rim(j + 1), dye, glow + 0.07);
    }
    m.tri(
        p(-0.12, 0.21, 0.39),
        p(-0.02, 0.26, 0.39),
        p(-0.11, 0.34, 0.32),
        IVORY,
        glow + 0.42,
    );
}

/// Keep the whole gold frame on the scored part of the west deck.
/// A pleated apron turns over its east lip to catch the diving camera.
fn carpet(m: &mut Mesh, air: Air, feet: Vec3, stage: usize, ready: bool, mark: Waymark) {
    let ready = ready && mark.shown();
    let (west, east, half) = (-2.25, 1.33, 2.62);
    let at = |x: f32, z: f32, h: f32| feet + vec3(x, 0.014 + h, z);
    let glow = match stage {
        4 => 1.25 + 0.24 * beat(mark, 2.6),
        5 => 1.34,
        6 => 0.44,
        _ => 0.72,
    };
    let live = matches!(stage, 4 | 5);
    let thread = if stage == 5 || ready { MINT } else { HONEY };
    let silk = if stage == 5 { 0x17646a } else { VERMILION };
    m.material = Material::Silk;
    let rect = |m: &mut Mesh, inset: f32, h: f32, color: u32, light: f32| {
        let (x0, x1, z) = (west + inset, east - inset, half - inset);
        m.quad(
            at(x0, z, h),
            at(x1, z, h),
            at(x1, -z, h),
            at(x0, -z, h),
            color,
            light,
        );
    };
    rect(m, 0., 0., silk, 0.67);
    rect(m, 0.058, 0.004, thread, glow);
    rect(m, 0.134, 0.008, INDIGO, 0.38);
    rect(m, 0.22, 0.012, BRASS, glow * 0.86);
    rect(m, 0.25, 0.016, 0x242449, 0.44);

    // Two opposed rows of nested semicircles along the short borders.
    for sign in [-1., 1.] {
        for x in [-1.44, -0.46, 0.52] {
            let wave = |j: i32, r: f32| {
                let a = PI * j as f32 / 6.;
                at(x + a.cos() * r, sign * (2.31 - a.sin() * r), 0.022)
            };
            for j in 0..6 {
                m.quad(
                    wave(j, 0.44),
                    wave(j + 1, 0.44),
                    wave(j + 1, 0.49),
                    wave(j, 0.49),
                    GOLD,
                    glow * 0.84,
                );
                m.tri(
                    at(x, sign * 2.31, 0.022),
                    wave(j, 0.29),
                    wave(j + 1, 0.29),
                    silk,
                    0.68,
                );
            }
        }
        // Paired chevrons are stitched across the mouth, pointing west.
        for x in [0.48, 0.78] {
            m.quad(
                at(x, 0., 0.023),
                at(x + 0.24, sign * 0.59, 0.023),
                at(x + 0.31, sign * 0.59, 0.023),
                at(x + 0.13, 0., 0.023),
                thread,
                glow,
            );
        }
    }
    let center = at(0., 0., 0.023);
    let spread = if live { 1.42 } else { 1.04 };
    inlay(
        m,
        center,
        Vec3::NEG_X,
        1.78,
        spread,
        glow,
        if stage == 5 { MINT } else { PAPER },
    );
    let seal = center + Vec3::Y * 0.005;
    halo(m, seal, 0.32, 0.082, 20, thread, glow + 0.14);
    let dir = |j: i32| {
        let a = TAU * (j % 20) as f32 / 20.;
        vec3(a.cos(), 0., a.sin())
    };
    for j in (0..20).step_by(2) {
        m.tri(
            seal,
            seal + dir(j + 2) * 0.235,
            seal + dir(j) * 0.235,
            silk,
            0.86,
        );
    }
    // A wide, folded centre panel and two shorter pairs cap the rail.
    for j in -2_i32..=2 {
        let u = j as f32;
        let z = u * 1.02;
        let root = at(east, z, 0.);
        let lip = at(1.54, z, 0.);
        let side = Vec3::Z * 0.50;
        let depth = 0.91 - 0.18 * u.abs();
        let hem = lip - Vec3::Y * depth * 0.6 + Vec3::X * 0.032;
        let tip = lip - Vec3::Y * depth + Vec3::X * (0.15 + 0.055 * air.gust(u));
        let crest = lip + Vec3::X * 0.035;
        m.quad(
            root - side,
            root + side,
            lip + side,
            lip - side,
            GOLD,
            glow * 0.79,
        );
        for sign in [-1., 1.] {
            let foot = hem + side * (sign * 0.91);
            let top = lip + side * sign;
            let point = crest.lerp(tip, 0.58);
            m.quad(
                top,
                point,
                tip,
                foot,
                if sign > 0. { INDIGO } else { 0x3e345a },
                0.57,
            );
            m.tri(top, crest, point, silk, 0.89);
            stripe(m, foot, tip, Vec3::Y * 0.034, thread, glow);
        }
        tassel(
            m,
            air,
            tip,
            if j == 0 { 0.48 } else { 0.32 },
            Vec3::Z,
            thread,
            glow,
            u,
        );
    }
    for x in [west + 0.17, east - 0.17] {
        for sign in [-1., 1.] {
            let size = if live { 0.174 } else { 0.113 };
            let lamp = at(x, sign * (half - 0.17), 0.012 + size * 1.32);
            light(
                m,
                lamp,
                size,
                if stage == 5 || ready { MINT } else { LAMP },
                glow + 0.12,
            );
        }
    }
    if live {
        // One ripple expands just inside the narrow side of the carpet.
        let age = air.age(0.62, 0., 0.54);
        halo(
            m,
            seal + Vec3::Y * 0.006,
            0.47 + 0.54 * age,
            0.073 - 0.049 * age,
            28,
            thread,
            1.72 - 0.94 * age,
        );
    }
}

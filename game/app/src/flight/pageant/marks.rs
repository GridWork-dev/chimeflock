//! A gold opening means a return can answer. A red knot hangs low on a
//! graze. A clean ring sheds gold leaves even if a late group is still out.
//! Only the dark vermilion edge of a live attack rises from the paving.
use super::super::{guardian, guidance::Waymark, mesh::Mesh, resonance};
use cf_gameplay::flight::ceremony::{
    CHARGE_FRONT, CHARGE_HEIGHT, CHARGE_WIDTH, Ceremony, Phase, SWEEP_HEIGHT, SWEEP_RADIUS,
    charge_back, charge_front,
};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const PEARL: u32 = 0xfff1bc;
const GOLD: u32 = 0xffac2a;
const RED: u32 = 0xf63a21;
const JADE: u32 = 0x7fffe5;
const INK: u32 = 0x211724;
const FADED: u32 = 0x7e91ac;
const ASH: u32 = 0xb4c9e4;

/// The brackets show which bell is live, loose or crossed at every level.
/// Only the jade opening that times the call is guidance.
pub(super) fn draw(m: &mut Mesh, c: &Ceremony, quiet: bool, mark: Waymark) {
    if c.active() && !c.answered {
        invitation(m, c, quiet, mark);
    }
    match c.phase {
        Phase::Tell => approach(m, c),
        Phase::Charge => charge(m, c),
        Phase::Pivot | Phase::Sweep => {
            brace(m, c, quiet);
            sweep(m, c);
            cue(m, c, quiet);
            if c.phase == Phase::Sweep && c.answered && !c.crossed {
                crossing(m, c, 1.);
            }
        }
        Phase::Recover => missed(m, c, quiet),
        Phase::Bow => salute(m, c, quiet),
        Phase::Complete => {}
    }
}

fn compass(a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    vec3(c, 0., s)
}

// Two folds catch the light differently. Keep the near fold dark enough
// that it is still visible against the other side of the square.
fn leaf(m: &mut Mesh, from: Vec3, to: Vec3, spread: Vec3, color: u32) {
    let root = from.lerp(to, 0.41);
    m.tri(from, root - spread, to, color, 1.35);
    m.tri(from, to, root + spread, PEARL, 1.22);
}

// A lacquer border keeps a motion cue legible over hot paper lanterns.
// The width vector also controls which side of the brush has a gilded lip.
fn stroke(m: &mut Mesh, n: usize, color: u32, path: impl Fn(f32) -> (Vec3, Vec3)) {
    let (mut a, mut v) = path(0.);
    for j in 1..=n {
        let (b, w) = path(j as f32 / n as f32);
        for (lo, hi, ink, light) in [
            (-1., -0.72, INK, 0.13),
            (-0.72, 0.48, color, 1.29),
            (0.48, 0.77, PEARL, 1.62),
            (0.77, 1., INK, 0.13),
        ] {
            m.quad(a + v * lo, b + w * lo, b + w * hi, a + v * hi, ink, light);
        }
        (a, v) = (b, w);
    }
}

// The jade opening times the call, so it obeys the level. Jade on a
// crossed bell and red on a loose one are the bell's own state.
fn opening(c: &Ceremony, mark: Waymark) -> (bool, u32) {
    let call = mark.shown() && c.release_now();
    let color = if c.loose > 0. {
        RED
    } else if call || c.crossed {
        JADE
    } else {
        GOLD
    };
    (call, color)
}

fn invitation(m: &mut Mesh, c: &Ceremony, quiet: bool, mark: Waymark) {
    let (call, color) = opening(c, mark);
    let at = c.target();
    let loose = c.loose > 0.;
    // Open the two outer folds like a crown as the high bell lifts.
    // Leave the jade recall opening entirely in the hands of guidance.
    let raised = if c.double_turn && c.phase == Phase::Charge {
        1.
    } else {
        c.double_plant_age()
            .map_or(0., |age| ((age + 0.38) / 0.38).clamp(0., 1.))
    };
    let radius = if call {
        1.12
    } else {
        1. - 0.15 * c.cord_draw()
    };
    let tip = if loose { -Vec3::Y } else { Vec3::Y };
    // The four cuts belong to the bell, so a change of camera never mirrors
    // the cue or turns its silhouette into a billboard.
    let yaw = c.yaw();
    let left = c.rescue_fraction();
    let tug = if loose && !quiet {
        0.09 * guardian::rattle(left)
    } else {
        0.
    };
    for i in 0..4 {
        let dir = compass(i as f32 * TAU / 4. - yaw);
        if loose {
            // The two halves of each bracket fall together into a sling.
            // The fold draws down towards the knot as rescue time runs out.
            // Even a very late graze gets the complete silhouette.
            stroke(m, 10, RED, |u| {
                let bend = (PI * u).sin();
                let reach = 1.04 + (0.15 + tug) * bend - 0.66 * u.powi(3);
                let pos = at + dir * reach + tip * (1.51 * u - 0.34);
                let width = (dir + tip * (1.24 * u * u)) * (0.015 + 0.124 * bend);
                (pos, width)
            });
            let root = at + dir * (1.07 + tug) + tip * (0.14 + 0.46 * (1. - left));
            leaf(m, root + dir * 0.28, root - dir * 0.17, tip * 0.102, RED);
            continue;
        }
        let knot = at + dir * radius;
        if raised > 0. && i % 2 == 0 {
            let lip = knot + dir * 0.13;
            stroke(m, 9, if call { JADE } else { PEARL }, |u| {
                let bend = (PI * u).sin();
                let pos = lip + dir * (0.38 * bend + u * 0.13) + tip * (1.23 * u - 0.26);
                (pos, (dir - tip * (1. - 2. * u)) * (0.125 * bend * raised))
            });
        }
        for sign in [-1., 1.] {
            stroke(m, 7, color, |u| {
                let tip = tip * sign;
                let curl = (PI * u).sin();
                let pos = knot + dir * (0.063 * curl - 0.41 * u * u) + tip * (0.078 + 0.78 * u);
                let width = (dir * (1. - u * 0.37) + tip * u) * (0.024 + 0.096 * curl);
                (pos, width)
            });
        }
        leaf(m, knot + dir * 0.19, knot - dir * 0.18, tip * 0.079, color);
    }
    let root = at + tip * if loose { 1.29 } else { 1.14 };
    for span in [Vec3::X, Vec3::Z] {
        leaf(m, root + tip * 0.23, root - tip * 0.24, span * 0.145, color);
    }
}

// A bell can ring before the Saint has crossed. Open the space under
// the bell outwards in every direction. The red edge stays live and
// there is no mark directing a departing player back to the middle.
fn crossing(m: &mut Mesh, c: &Ceremony, size: f32) {
    let active = c.phase == Phase::Sweep;
    let height = if active { c.sweep_lift() } else { 0. };
    let middle = c.target().with_y(height + 0.062);
    let ink = if active { GOLD } else { FADED };
    for j in 0..4 {
        let outward = compass(j as f32 * PI / 2. - c.yaw());
        let edge = Vec3::Y.cross(outward);
        let tip = middle + outward * (SWEEP_RADIUS - 0.25);
        for half in [-1., 1.] {
            let back = tip - outward * (0.68 * size) + edge * (0.42 * half * size);
            let seam = tip - outward * (0.42 * size) + edge * (0.13 * half * size);
            let ridge = back + Vec3::Y * (0.13 * size);
            m.tri(tip, seam, ridge, ink, 1.17);
            m.tri(tip, ridge, back, PEARL, 1.04);
        }
    }
}

// Recovery retains the actual two results of the previous pass. Let
// the unfinished marks fold shut in cool paper, without a live red
// edge, a loose knot or the radial gold echo of a scored ring.
fn missed(m: &mut Mesh, c: &Ceremony, quiet: bool) {
    let Some((phase @ (Phase::Charge | Phase::Sweep), ..)) = c.departed() else {
        return;
    };
    let age = c.time / 0.94;
    if age >= 1. {
        return;
    }
    let size = 1. - age * age;
    if phase == Phase::Sweep && !c.crossed {
        crossing(m, c, size);
    }
    if !c.answered {
        let drop = if quiet { 0. } else { 0.26 * age };
        let center = c.target() - Vec3::Y * drop;
        for j in 0..4 {
            let dir = compass(j as f32 * PI / 2. - c.yaw());
            stroke(m, 6, FADED, |u| {
                let fold = (PI * u).sin();
                let y = (u - 0.5) * size;
                let pos = center + dir * (0.84 + 0.17 * size + 0.24 * y.abs()) + Vec3::Y * y;
                (pos, dir * (0.106 * fold * size))
            });
        }
    }
}

fn approach(m: &mut Mesh, c: &Ceremony) {
    let p = c.origin() + Vec3::Y * 0.031;
    // Two wet prints follow the lifting hooves. A folded arrow appears only
    // as the last preparatory step settles, never over the lead bell.
    for sign in [-1., 1.] {
        let lift = c.step_lift(sign);
        if lift > 0.001 {
            let root = p + vec3(1.2 * sign, 0., 1.88);
            stroke(m, 16, GOLD, |u| {
                let d = compass(u * TAU);
                (root + d * (0.41 + 0.27 * lift), d * 0.065 * lift)
            });
        }
    }
    // The sole, sound and print agree even on cooldown. Jade notches
    // belong only to a usable sleeve check (scene/sleeve.rs).
    if let Some(foot) = c.stamping_hoof() {
        if let Some(age) = c.double_plant_age() {
            // Split the lantern reflection around the sole. Two upright
            // folds remain visible at the shallow angle of the play camera.
            let weight = (1. - age / 0.38).max(0.).powi(2);
            for side in [-1., 1.] {
                let outer = Vec3::X * side;
                let base = foot + outer * 0.40 + vec3(0., 0.07, 0.28);
                let height = 0.32 + 0.60 * weight;
                leaf(
                    m,
                    base,
                    base + outer * (0.26 + weight * 0.49) + Vec3::Y * height,
                    (outer - Vec3::Y) * (0.086 + 0.09 * weight),
                    GOLD,
                );
                stroke(m, 9, GOLD, |u| {
                    let curl = (u * PI).sin();
                    let point = base
                        + outer * (0.45 * curl + 0.31 * u)
                        + Vec3::Z * (u * (1.59 + 1.05 * weight));
                    (point, outer * (0.108 * curl))
                });
            }
        }
        for side in [-1., 1.] {
            stroke(m, 7, GOLD, |u| {
                let wave = (PI * u).sin();
                let dir = compass(0.19 + u * (PI - 0.38)) * side;
                let at = foot + dir * 0.57 + Vec3::Y * (0.041 + 0.054 * wave);
                (at, (dir + Vec3::Y * 0.36) * (0.13 * wave))
            });
        }
    }
    if c.cutoff() != 0. {
        committed_lane(m, c);
        return;
    }
    let weight = ((c.time - 0.60) / 0.30).clamp(0., 1.);
    if weight > 0. {
        for i in 0..4 {
            let d = CHARGE_FRONT + (i as f32 + 1.) * 2.;
            for s in [-1., 1.] {
                let root = p + vec3(s * CHARGE_WIDTH, 0., d);
                let across = Vec3::X * s;
                stroke(m, 5, GOLD, |u| {
                    let v = 2. * u - 1.;
                    let pos = root + across * (v * 0.49) - Vec3::Z * v.abs() * 0.52;
                    (pos, Vec3::Z * (1. - v * v) * 0.183 * weight)
                });
            }
        }
    }
}

// Pale dashes run out from under both front hooves as the Ox leans into
// the false line. When the head swings back every dash snaps in two and
// the halves turn away, so the empty line comes apart before the stamp.
fn bluff(m: &mut Mesh, c: &Ceremony, age: f32) {
    let ease = |u: f32| {
        let u = u.clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let reach = 4. * ease((c.time - 0.38) / 0.62);
    let snap = ease((age + 0.6) / 0.6);
    let heading = c.charge_heading();
    let direction = heading * Vec3::Z;
    let across = heading * Vec3::X;
    for side in [-1., 1.] {
        let hoof = c.origin() + vec3(1.2 * side, 0.045, 1.88);
        for i in 0..4 {
            let shown = (reach - i as f32).clamp(0., 1.);
            if shown <= 0. {
                break;
            }
            for half in [-1., 1.] {
                let along = 1.45 + 2.35 * i as f32 + half * (0.41 + 0.26 * snap);
                let middle = hoof + direction * along + across * (half * side * 0.31 * snap);
                let turn = Quat::from_rotation_y(half * side * 0.72 * snap);
                let (axis, width) = (turn * direction, turn * across);
                stroke(m, 3, ASH, |v| {
                    let taper = 1. - 0.45 * (half * (2. * v - 1.)).max(0.);
                    (
                        middle + axis * ((v - 0.5) * 0.82 * shown),
                        width * (0.19 * taper * shown * (1. - 0.7 * snap)),
                    )
                });
            }
        }
    }
}

// These paired chevrons mark where each front corner will pass. A feint
// and a read of the retreat are equally dangerous once the head turns.
// Keep them fixed on the wet paving until the real crest overtakes them.
fn committed_lane(m: &mut Mesh, c: &Ceremony) {
    // Only a line the Ox will really take gets gold points and a red spine.
    if let Some(age) = c.double_plant_age()
        && c.phase == Phase::Tell
        && age < 0.
    {
        return bluff(m, c, age);
    }
    let direction = c.charge_heading() * Vec3::Z;
    let across = Vec3::Y.cross(direction);
    let seen = (c.cutoff_age() / 0.18).clamp(0., 1.);
    for u in [0.29, 0.45, 0.59, 0.74, 1.] {
        let center = c.charge_path(u);
        let left = ((center.z - c.origin().z) / 1.25).clamp(0., 1.);
        if left <= 0. {
            continue;
        }
        for side in [-1., 1.] {
            let root = center + vec3(side * CHARGE_WIDTH, 0.042, charge_front(CHARGE_WIDTH));
            stroke(m, 6, GOLD, |v| {
                let span = v * 2. - 1.;
                let at = root + across * (span * 0.46) - direction * (span.abs() * 0.52);
                (at, direction * ((1. - span * span) * 0.16 * seen * left))
            });
            let tail = root - direction * 0.32;
            leaf(
                m,
                tail - direction * 0.53,
                tail,
                across * (0.115 * seen * left),
                RED,
            );
        }
    }
}

fn charge(m: &mut Mesh, c: &Ceremony) {
    if c.cutoff() != 0. {
        committed_lane(m, c);
    }
    let p = c.origin();
    let front = |x: f32| p + Vec3::Z * charge_front(x);
    let hit = c.hit_age() < 0.32;
    let edge = if hit { GOLD } else { RED };
    for s in [-1., 1.] {
        let across = Vec3::X * s;
        let point = front(CHARGE_WIDTH) + across * CHARGE_WIDTH;
        // A breaking crest curves up from the front of the yoke. The gold
        // fold twists inwards as it rises, leaving the hanging bell clear.
        stroke(m, 18, edge, |u| {
            let curl = (PI * u).sin();
            let lift = 0.26 * u.powi(4);
            let pos =
                front(CHARGE_WIDTH * u) + across * (CHARGE_WIDTH * u) + Vec3::Y * (0.085 + lift);
            let flare = Vec3::Y * (0.063 + 0.042 * curl) - Vec3::Z * (0.19 * curl);
            (pos, flare * (0.53 + 0.47 * (u * TAU * 1.5).sin().abs()))
        });
        stroke(m, 11, edge, |u| {
            let back = u * (charge_front(CHARGE_WIDTH) + charge_back(CHARGE_WIDTH));
            let base = point + vec3(0., 0.045, -back);
            (base, across * (0.068 + 0.11 * (PI * u).sin()) * (1. - u))
        });
        stroke(m, 11, edge, |u| {
            let x = CHARGE_WIDTH * u;
            let pos = p + across * x + vec3(0., 0.064, -charge_back(x));
            (pos, Vec3::Z * (0.021 + 0.043 * (PI * u).sin()))
        });
        // Two tapering wakes reach the height of the high route. Keep a
        // gap in their centres so they never draw a box around the Ox.
        for (bottom, top) in [(0., 0.47), (0.54, 1.)] {
            stroke(m, 12, edge, |u| {
                let v = bottom + (top - bottom) * u;
                let curl = (PI * v).sin();
                let wave = 0.055 * (c.stride() + v * TAU).sin();
                let inset = (0.39 + wave - 0.31 * (v * TAU).cos()) * curl;
                let root = point + vec3(0., v * CHARGE_HEIGHT, -2.19 * v * v);
                let twist = across * (0.103 * (v * TAU).cos()) + Vec3::Z * 0.145;
                (root - across * inset, twist * (PI * u).sin())
            });
        }
        for i in 0..4 {
            let u = (i as f32 + 0.5) * 0.25;
            let beat = (c.stride() - u * 5. + s * PI * 0.5).sin();
            let at = point + vec3(0., 0.076, -u * 3.4);
            let end = at + vec3(0., 0.47 + 0.23 * beat, -0.73);
            leaf(
                m,
                at,
                end,
                (Vec3::Z * 0.15 + across * 0.063) * (1. - u),
                edge,
            );
        }
    }
}

// The active halo belongs to a scorable bell. During the pivot a
// separate glint counts in at the *future* waist of the moving bronze.
// When the audible pulse sounds the same glint breaks into an open flower.
fn cue(m: &mut Mesh, c: &Ceremony, quiet: bool) {
    let opening = c.phase == Phase::Sweep;
    if opening && (c.time >= 0.29 || quiet || c.answered) {
        return;
    }
    let at = c.sweep_point(0.);
    let t = if opening { c.time / 0.29 } else { c.progress() };
    let radius = if opening {
        0.93 + 1.34 * t * (2. - t)
    } else {
        1.96 - 1.03 * t * t
    };
    let edge = if opening { JADE } else { GOLD };
    // Four broken arcs travel along a horizontal plane so the high bell
    // reads from below and keeps its dark silhouette from the front.
    for i in 0..4 {
        let spin = i as f32 * 0.25 * TAU;
        let alpha = if opening { 1. - t } else { 0.49 + t * 0.51 };
        stroke(m, 9, edge, |u| {
            let dir = compass(spin + u * 1.08 + if opening { 0.51 + t * 0.64 } else { t * 0.51 });
            let tilt = (u - 0.5) * 0.39;
            let pos = at + dir * radius + Vec3::Y * tilt;
            let thick = (Vec3::Y + dir * 0.59) * alpha * (0.015 + 0.073 * (u * PI).sin());
            (pos, thick)
        });
    }
}

// The middle hoof stamps two broken crescents into the paving. The long
// tip unwinds towards the coming sweep. The inlay is legible even with
// sparks disabled, and never shares the solid red edge of a live hit.
fn brace(m: &mut Mesh, o: &Ceremony, quiet: bool) {
    use cf_gameplay::flight::ceremony::PLANT_AT;
    let (stamp, fade) = match o.phase {
        Phase::Pivot if o.progress() >= PLANT_AT => {
            ((o.progress() - PLANT_AT) / (1. - PLANT_AT), 1.)
        }
        Phase::Sweep if o.progress() < 0.8 => (1., ((0.8 - o.progress()) * 4.).min(1.)),
        _ => return,
    };
    let center = o.planted_hoof() + Vec3::Y * 0.047;
    // Positive yaw rotates +X towards -Z, opposite compass().
    let dir = -o.pivot_side();
    let color = if o.interrupted { JADE } else { GOLD };
    let radius = 0.44 + 0.53 * stamp * (2. - stamp);
    // Enclose the split hoof without touching the other two legs.
    for offset in [0., PI] {
        stroke(m, 11, color, |u| {
            let theta = offset - o.yaw() + dir * (2.6 * u - 0.74);
            let n = compass(theta);
            let at = center + n * (radius + 0.17 * u * u);
            let width = (PI * u).sin() * (0.035 + 0.075 * u) * fade;
            (at, n * width)
        });
    }
    if quiet || stamp >= 1. {
        return;
    }
    for k in 0..14 {
        let a = k as f32 * 2.4;
        let n = compass(a);
        let t = (stamp * (1.13 + 0.13 * a.cos())).min(1.);
        let reach = n * (0.3 + 1.19 * t);
        let curl = n.cross(Vec3::Y) * (-dir * t);
        let at = center + reach + curl * 0.3 + Vec3::Y * ((1.76 + a.cos()) * t * (1. - t));
        let size = (1. - t) * (1. - (2. * t - 1.).powi(2));
        let tip = at + (n + Vec3::Y * (1. - 2. * t)) * (0.19 * size);
        leaf(m, at, tip, n.cross(Vec3::Y) * (0.058 * size), color);
    }
}

fn sweep(m: &mut Mesh, c: &Ceremony) {
    let from = if c.phase == Phase::Sweep {
        c.progress()
    } else {
        0.
    };
    let mut prev = c.sweep_point(from).with_y(0.044);
    for i in 1..=12 {
        let next = c
            .sweep_point(from + (1. - from) * i as f32 / 12.)
            .with_y(0.044);
        let wide = Vec3::Y.cross(next - prev).normalize_or_zero() * 0.096;
        leaf(
            m,
            prev,
            prev.lerp(next, 0.78),
            wide,
            if c.interrupted { JADE } else { GOLD },
        );
        prev = next;
    }
    if c.phase != Phase::Sweep {
        return;
    }
    // The clearance under a raised sweep is safe. Put the red band
    // at the damaging height and retain the gold path on the ground.
    let center = c.target().with_y(c.sweep_lift() + 0.042);
    // Crossing grants brief exit grace. The sweep stays live underneath it.
    for i in 0..8 {
        let angle = i as f32 * TAU / 8.;
        stroke(m, 7, RED, |u| {
            let dir = compass(angle + u * 0.75);
            let top = center + dir * SWEEP_RADIUS;
            (top, dir * (0.033 + 0.125 * (PI * u).sin()))
        });
    }
    for side in [-1., 1.] {
        let out = compass(-c.yaw()) * side;
        let side = out.cross(Vec3::Y);
        let foot = center + out * SWEEP_RADIUS;
        stroke(m, 12, RED, |u| {
            let at = foot.with_y(c.sweep_lift() + 0.05 + (SWEEP_HEIGHT - 0.05) * u);
            let sway = (PI * u).sin();
            (
                at + side * (0.194 * sway),
                (side - out * 0.5) * (0.011 + 0.092 * sway),
            )
        });
    }
}

// A checked hoof has no returning group, just like a sleeve rescue.
// Both encore stops earn the same jade seal, centred on the part that hit.
fn seal(m: &mut Mesh, at: Vec3, seconds: f32, quiet: bool) {
    let t = seconds / 0.53;
    if t >= 1. {
        return;
    }
    let fade = 1. - t;
    let open = 1. - fade.powi(3);
    for side in [-1., 1.] {
        // Leave the middle clear for the Saint. The arcs roll away from
        // the contact like two halves of the raised bell's ivory border.
        stroke(m, 14, JADE, |u| {
            let a = (u - 0.5) * 2.53 + 0.24 * open;
            let dir = vec3(a.cos(), a.sin(), 0.) * side;
            let radius = 0.58 + open * if quiet { 0.61 } else { 1.56 };
            (at + dir * radius, dir * (0.17 * fade * (PI * u).sin()))
        });
    }
    if quiet {
        return;
    }
    // Ride the outer crest in world.wgsl::water_marks. Leave the gaps wet.
    let floor = at.with_y(0.055);
    for i in 0..8 {
        stroke(m, 6, JADE, |u| {
            let dir = compass((i as f32 + u * 0.85) * TAU / 8.);
            let r = 0.36 + 12.4 * seconds;
            (
                floor + dir * r,
                (dir + Vec3::Y * 0.51) * (0.105 * fade * (PI * u).sin()),
            )
        });
    }
}

pub(super) fn contact(m: &mut Mesh, c: &Ceremony, quiet: bool) {
    if c.double_turn
        && c.interrupted
        && let Some(hit) = c.last
    {
        seal(
            m,
            if c.low_stop { hit.at } else { hit.target },
            c.ring_age(),
            quiet,
        );
        return;
    }
    if let Some(hit) = c.last
        && c.ring_age() < 0.5
    {
        let f = c.ring_age() / 0.5;
        let rescue = hit.group.is_none();
        // Face the echo towards the flock at the instant of contact. A
        // moving bell, turn or replay cannot pull it onto a different line.
        let normal = (hit.at - hit.target).normalize_or(Vec3::Z);
        let x = Vec3::Y.cross(normal).normalize_or(Vec3::X);
        let y = normal.cross(x);
        let duration = if rescue { 0.48 } else { 0.27 };
        if f < duration {
            let shrink = 1. - f / duration;
            let color = if rescue { RED } else { GOLD };
            stroke(m, 10, color, |u| {
                let v = 1. - (1. - u) * shrink;
                let arc = (PI * v).sin() * if rescue { 0.34 } else { 0.12 };
                let center = hit.at.lerp(hit.target, v) + y * arc;
                let width = (0.021 + 0.11 * (PI * u).sin()) * shrink;
                (center, y * width)
            });
        }
        resonance::answer(m, hit.target, [x, y], c.ring_age(), rescue, quiet);
    }
    let f = c.interrupt_age() / 0.62;
    if f < 1. {
        let n = if quiet { 8 } else { 24 };
        for i in 0..n {
            let d = compass(i as f32 * TAU / n as f32);
            let r = c.origin() + d * (3.5 - f) + Vec3::Y * (0.08 + f * f * 0.49);
            let v = Vec3::Y * if i % 2 == 0 { 1.18 } else { 0.7 };
            leaf(
                m,
                r,
                r + (v - d * 0.49) * (1. - f),
                d.cross(Vec3::Y) * (0.145 * (1. - f)),
                JADE,
            );
        }
    }
}

fn salute(m: &mut Mesh, c: &Ceremony, quiet: bool) {
    let age = (c.time - 1.1) / 1.48;
    if !(0.0..1.0).contains(&age) {
        return;
    }
    let at = (c.bell(-1.) + c.bell(1.)) * 0.5;
    let fade = 1. - age * age;
    let glow = age * (2. - age);
    for j in 0..2 {
        let k = j as f32;
        let radius = 0.8 + 5.8 * glow - 0.77 * k;
        if radius > 0.21 {
            stroke(m, 64, if j == 0 { GOLD } else { JADE }, |u| {
                let dir = compass(u * TAU);
                let p = at.with_y(0.041 + 0.018 * k) + dir * radius;
                (p, dir * ((0.081 + (TAU * u * 12.).cos() * 0.027) * fade))
            });
        }
    }
    if !quiet {
        // The bells bloom outwards in two fans. Leave the bowed face visible
        // between the fans during the brief moment of contact.
        let spread = 1. - (1. - age).powi(4);
        for side in [-1., 1.] {
            let across = Vec3::X * side;
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let lift = (i % 4) as f32 / 3.;
                let out = 0.45 + spread * (1.13 + 1.61 * (1. - lift) + 0.31 * a.cos());
                let p = at
                    + across * out
                    + Vec3::Y * glow * (1.11 + 3.71 * lift)
                    + Vec3::Z * spread * a.sin() * 1.37;
                let stalk = Vec3::Y + across * (0.76 - 0.55 * lift);
                leaf(
                    m,
                    p,
                    p + stalk * fade * 0.43,
                    (across - Vec3::Y * 0.44 + Vec3::Z * a.sin()) * fade * 0.089,
                    GOLD,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_turn_jade_waits_for_a_scoring_recall() {
        use crate::flight::guidance::Level;
        use cf_gameplay::flight::{Flight, Input, journey::Place};
        let guide = Waymark::new(Level::Light, false, 0.);
        for side in [-1., 1.] {
            let mut c = Ceremony::double_turn(side);
            let mut game = Flight::at(vec3(3.4 * side, 0., 2.), 0., Place::Square.court());
            let mut samples = 0;
            for tick in 0..225 {
                c.prepare(&mut game);
                let before = game.pose;
                let events = game.step(Input {
                    launch: tick == 115,
                    held: tick >= 115,
                    movement: if tick >= 115 {
                        glam::Vec2::Y
                    } else {
                        glam::Vec2::ZERO
                    },
                    lift: f32::from((115..131).contains(&tick)),
                    ..Default::default()
                });
                c.step(&mut game, before, events, false);
                if tick < 146 {
                    continue;
                }
                let mut mesh = Mesh::default();
                invitation(&mut mesh, &c, true, guide);
                let jade = mesh
                    .vertices
                    .iter()
                    .any(|v| v.color[..3] == JADE.to_be_bytes()[1..]);
                if !c.planted() {
                    assert!(!jade, "early jade at {tick}");
                } else if jade {
                    samples += 1;
                }
            }
            assert!(samples > 0);
        }
    }

    #[test]
    fn double_turn_high_bell_opens_its_outer_folds_during_the_lift() {
        for side in [-1., 1.] {
            let mut c = Ceremony::double_turn(side);
            for time in [1., 2.] {
                c.time = time;
                let mut mesh = Mesh::default();
                invitation(&mut mesh, &c, true, Waymark::default());
                let crown = mesh.vertices.iter().any(|v| {
                    let delta = Vec3::from(v.position) - c.target();
                    delta.x.abs() > 1.42 && delta.y > 0.25
                });
                assert_eq!(crown, c.planted());
            }
        }
    }

    #[test]
    fn double_turn_reserves_solid_gold_for_the_committed_lane() {
        for side in [-1., 1.] {
            let mut c = Ceremony::double_turn(side);
            for time in [1., 2.] {
                c.time = time;
                let mut lane = Mesh::default();
                committed_lane(&mut lane, &c);
                assert!(!lane.vertices.is_empty());
                let gold = lane
                    .vertices
                    .iter()
                    .any(|v| v.color[..3] == GOLD.to_be_bytes()[1..]);
                assert_eq!(gold, c.planted());
                assert_eq!(c.cutoff().signum(), if gold { side } else { -side });
            }
        }
    }

    #[test]
    fn double_turn_bluff_follows_the_hooves_and_breaks_before_the_stamp() {
        // Bounds of the pale dashes: farthest reach and longest single piece.
        let dashes = |c: &Ceremony| {
            let mut mesh = Mesh::default();
            committed_lane(&mut mesh, c);
            let spots: Vec<Vec3> = mesh
                .vertices
                .iter()
                .filter(|v| v.color[..3] == ASH.to_be_bytes()[1..])
                .map(|v| Vec3::from(v.position))
                .collect();
            let widest = spots
                .chunks_exact(3)
                .map(|t| (t[1] - t[0]).cross(t[2] - t[0]).length())
                .fold(0., f32::max);
            (spots, widest)
        };
        for lead in [-1., 1.] {
            let mut c = Ceremony::double_turn(lead);
            c.time = 0.3;
            assert!(dashes(&c).0.is_empty(), "marks before the lean");
            c.time = 1.;
            let (full, wide) = dashes(&c);
            let hoof = c.origin().z + 1.88;
            let near = full.iter().map(|v| v.z).fold(f32::MAX, f32::min);
            let far = full.iter().max_by(|a, b| a.z.total_cmp(&b.z));
            assert!((near - hoof).abs() < 1., "dashes start at the hooves");
            // The far end lies on the false side, away from the raised bell.
            assert!(far.is_some_and(|v| v.z > hoof + 8. && v.x * lead < 0.));
            let plant = c.time - c.double_plant_age().unwrap_or(0.);
            c.time = plant - 0.01;
            let (_, thin) = dashes(&c);
            assert!(thin > 0. && thin < wide * 0.5, "{thin} of {wide}");
            c.time = plant + 0.01;
            assert!(dashes(&c).0.is_empty(), "the bluff outlived the stamp");
        }
    }

    #[test]
    fn a_loosening_bell_drops_the_upper_cuts_even_in_silhouette() {
        for lead in [-1., 1.] {
            let mut c = Ceremony::new(cf_gameplay::flight::ceremony::Lesson::Charge, lead);
            c.time = 1.;
            let at = c.target();
            for quiet in [false, true] {
                let height = |c: &Ceremony| {
                    let mut m = Mesh::default();
                    invitation(&mut m, c, quiet, Waymark::default());
                    m.vertices
                        .iter()
                        .map(|v| Vec3::from(v.position) - at)
                        .filter(|p| p.with_y(0.).length() > 0.49)
                        .map(|p| p.y)
                        .fold(f32::NEG_INFINITY, f32::max)
                };
                c.loose = 0.;
                assert!(height(&c) > 0.77);
                c.loose = 0.5;
                assert!(height(&c) < 0.49);
            }
        }
    }

    #[test]
    fn the_print_remains_on_the_sounding_hoof_during_a_sleeve_cooldown() -> Result<(), &'static str>
    {
        use cf_gameplay::flight::{Court, Flight, Input, ceremony::Lesson};
        for lead in [-1., 1.] {
            let mut c = Ceremony::new(Lesson::Charge, lead);
            let mut game = Flight::at(Vec3::Z * 18., 0., Court { solids: vec![] });
            let mut plants = 0;
            for i in 0..110 {
                let before = game.pose;
                let events = game.step(Input::default());
                let outcome = c.step(&mut game, before, events, matches!(i, 22 | 70));
                if outcome.step {
                    assert!(c.check_point().is_none());
                    let foot = c.stamping_hoof().ok_or("Sounding hoof was absent")?;
                    let mut m = Mesh::default();
                    approach(&mut m, &c);
                    assert!(m.vertices.iter().any(|v| {
                        let p = Vec3::from(v.position);
                        p.distance(foot) < 0.82 && p.y > 0.06
                    }));
                    plants += 1;
                }
            }
            assert_eq!(plants, 2);
        }
        Ok(())
    }

    #[test]
    fn an_unfinished_sweep_recalls_only_the_part_that_was_missed() {
        use cf_gameplay::flight::{Court, Flight, Input, ceremony::Lesson};
        for lead in [-1., 1.] {
            let mut c = Ceremony::new(Lesson::Sweep, lead);
            let mut game = Flight::at(Vec3::Z * 18., 0., Court { solids: vec![] });
            for _ in 0..800 {
                let before = game.pose;
                let events = game.step(Input::default());
                if c.step(&mut game, before, events, false).missed {
                    break;
                }
            }
            assert_eq!(c.phase, Phase::Recover);
            for quiet in [false, true] {
                for (answered, crossed) in
                    [(true, false), (false, true), (false, false), (true, true)]
                {
                    c.answered = answered;
                    c.crossed = crossed;
                    c.time = 0.15;
                    let mut m = Mesh::default();
                    draw(&mut m, &c, quiet, Waymark::default());
                    let high = m.vertices.iter().any(|v| v.position[1] > 1.);
                    let low = m.vertices.iter().any(|v| v.position[1] < 0.4);
                    assert_eq!((high, low), (!answered, !crossed));
                    c.time = 1.5;
                    m.vertices.clear();
                    draw(&mut m, &c, quiet, Waymark::default());
                    assert!(m.vertices.is_empty());
                }
            }
        }
    }

    #[test]
    fn both_facing_directions_can_read_the_committed_lane_before_the_rush() {
        use cf_gameplay::flight::{Court, Flight, Input};
        for side in [-1., 1.] {
            let mut c = Ceremony::default();
            let mut game = Flight::at(vec3(3.3 * side, 0., -1.), 0., Court { solids: vec![] });
            for tick in 0..72 {
                let before = game.pose;
                let flight = game.step(Input {
                    held: true,
                    launch: tick == 0,
                    feint: tick == 0,
                    hover: true,
                    ..Input::default()
                });
                c.step(&mut game, before, flight, false);
            }
            assert!(c.phase == Phase::Tell && c.cutoff() * side > 3.);
            let mut mesh = Mesh::default();
            committed_lane(&mut mesh, &c);
            let finish = c.charge_path(1.);
            for edge in [-1., 1.] {
                let corner = finish + vec3(edge * CHARGE_WIDTH, 0.042, charge_front(CHARGE_WIDTH));
                assert!(
                    mesh.vertices
                        .iter()
                        .any(|v| Vec3::from(v.position).distance(corner) < 0.08)
                );
            }
        }
    }

    #[test]
    fn charging_and_turning_brushes_mark_the_gameplay_hull() {
        let mut m = Mesh::default();
        let mut c = Ceremony::default();
        c.phase = Phase::Charge;
        c.time = 0.84;
        charge(&mut m, &c);
        let mut high = 0_f32;
        let mut front = false;
        let mut back = false;
        for vertex in &m.vertices {
            let p = Vec3::from(vertex.position) - c.origin();
            high = high.max(p.y);
            if (p.x.abs() - CHARGE_WIDTH).abs() < 0.001 {
                front |= (p.z - charge_front(p.x)).abs() < 0.001;
                back |= (p.z + charge_back(p.x)).abs() < 0.001;
            }
        }
        assert!(front && back);
        assert!((high - CHARGE_HEIGHT).abs() < 0.001);
        c.phase = Phase::Sweep;
        for lead in [-1., 1.] {
            c.lead = lead;
            for t in [0., 1.3, 3.62] {
                m.vertices.clear();
                c.time = t;
                sweep(&mut m, &c);
                let center = c.target().with_y(0.);
                let mut tops = 0;
                for vertex in &m.vertices {
                    let p = Vec3::from(vertex.position);
                    if (p.y - SWEEP_HEIGHT).abs() <= 0.001 {
                        tops += 1;
                        assert!(((p.with_y(0.) - center).length() - SWEEP_RADIUS).abs() < 0.01);
                    }
                }
                assert!(tops > 0);
            }
        }
    }

    #[test]
    fn the_first_gold_cut_starts_on_the_animal_that_rang_the_bell() {
        use cf_gameplay::flight::ceremony::Contact;
        let mut c = Ceremony::default();
        let target = c.target();
        let at = target + vec3(0.78, 0.13, -0.39);
        c.last = Some(Contact {
            at,
            target,
            side: c.side(),
            group: Some(1),
            exposed: true,
            tick: 0,
        });
        for quiet in [false, true] {
            let mut m = Mesh::default();
            contact(&mut m, &c, quiet);
            assert!(
                m.vertices
                    .iter()
                    .any(|v| Vec3::from(v.position).distance(at) < 0.03)
            );
        }
    }

    #[test]
    fn double_turn_stops_print_jade_at_the_scored_point_on_both_routes() {
        use cf_gameplay::flight::ceremony::Contact;
        for low in [false, true] {
            let mut c = Ceremony::double_turn(1.);
            c.time = 2.;
            let target = c.target();
            let at = target - Vec3::Y * 2.;
            c.phase = Phase::Bow;
            c.interrupted = true;
            c.low_stop = low;
            c.last = Some(Contact {
                at,
                target,
                side: c.side(),
                group: (!low).then_some(0),
                exposed: true,
                tick: 0,
            });
            for quiet in [false, true] {
                let mut mesh = Mesh::default();
                contact(&mut mesh, &c, quiet);
                let crest = mesh.vertices.iter().any(|v| v.position[1] < 0.1);
                assert_eq!(crest, !quiet);
                let center = if low { at } else { target };
                assert!(
                    mesh.vertices
                        .iter()
                        .any(|v| v.color[..3] == JADE.to_be_bytes()[1..]
                            && Vec3::from(v.position).distance(center) < 1.)
                );
                assert!(
                    !mesh
                        .vertices
                        .iter()
                        .any(|v| v.color[..3] == RED.to_be_bytes()[1..])
                );
                c.ticks = 90;
                let mut after = Mesh::default();
                contact(&mut after, &c, quiet);
                assert!(after.vertices.is_empty());
                c.ticks = 0;
            }
        }
    }

    #[test]
    fn a_strike_begins_at_the_real_contact_and_does_not_follow_the_next_target() {
        use cf_gameplay::flight::ceremony::Contact;
        let mut c = Ceremony::default();
        let mut m = Mesh::default();
        let target = c.target();
        let at = target + vec3(1., -0.52, 0.4);
        c.last = Some(Contact {
            at,
            target,
            side: c.side(),
            group: None,
            exposed: false,
            tick: 0,
        });
        c.phase = Phase::Pivot;
        contact(&mut m, &c, true);
        let near = |pos: Vec3| {
            m.vertices
                .iter()
                .any(|v| Vec3::from(v.position).distance(pos) < 0.06)
        };
        assert!(near(at) && near(target) && !near(c.target()));
        c.ticks = 61;
        m.vertices.clear();
        contact(&mut m, &c, true);
        assert!(m.vertices.is_empty());
    }
}

#[test]
fn a_braced_hoof_breaks_the_water_only_after_planting() {
    use cf_gameplay::flight::ceremony::{Lesson, PLANT_AT};
    for side in [-1., 1.] {
        for inside in [true, false] {
            let mut o = Ceremony::new(Lesson::Sweep, side);
            o.interrupted = inside;
            let mut m = Mesh::default();
            o.time = (PLANT_AT - 0.001) * o.duration();
            brace(&mut m, &o, false);
            assert!(m.vertices.is_empty());
            o.time = (PLANT_AT + 0.083) * o.duration();
            brace(&mut m, &o, false);
            let center = o.planted_hoof();
            assert_eq!(center.x.signum(), if inside { -side } else { side });
            assert!(m.vertices.len() > 80);
            assert!(m.vertices.iter().all(|v| {
                let p = Vec3::from(v.position);
                p.distance(center) < 2. && (0.01..0.82).contains(&p.y)
            }));
            let detailed = m.vertices.len();
            m.vertices.clear();
            brace(&mut m, &o, true);
            assert!(!m.vertices.is_empty() && m.vertices.len() < detailed);
            m.vertices.clear();
            o.phase = Phase::Sweep;
            o.time = o.duration() * 0.91;
            brace(&mut m, &o, false);
            assert!(m.vertices.is_empty());
        }
    }
}

#[test]
fn only_the_call_opening_leaves_the_brackets_with_guidance_off() -> Result<(), &'static str> {
    use crate::flight::session::Session;
    use cf_gameplay::flight::{
        HZ,
        journey::{Place, Progress},
    };
    use winit::keyboard::KeyCode as Key;
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        ..Progress::default()
    });
    let bytes = |c: &Ceremony, guide: bool| {
        use crate::flight::guidance::Level;
        let level = if guide { Level::Light } else { Level::Off };
        let mut m = Mesh::default();
        draw(&mut m, c, true, Waymark::new(level, false, 0.));
        bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
    };
    let mut before = false;
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    for _ in 0..360 {
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        let Some(c) = s.night.as_ref().and_then(|n| n.ox.clone()) else {
            continue;
        };
        if c.release_now() {
            // The call is guidance. The live bracket itself stays.
            assert_ne!(bytes(&c, true), bytes(&c, false));
            assert!(!bytes(&c, false).is_empty());
            assert!(before);
            return Ok(());
        }
        if c.active() && !c.answered {
            assert_eq!(bytes(&c, true), bytes(&c, false));
            before = true;
        }
    }
    Err("No call prompt")
}

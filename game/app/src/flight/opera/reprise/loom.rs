//! The three stations share the same hanging ornament. Only the one
//! asking for the next action opens its two gold leaves.
use super::*;
use crate::flight::wayfinding;

pub(super) fn draw(
    m: &mut Mesh,
    n: &Journey,
    g: &Flight,
    p: Pose,
    clock: f32,
    motion: Motion,
    mark: Waymark,
) {
    let h = &n.hall;
    let k = h.keeper;
    let held = matches!(h.act, Act::Braced | Act::Reel);
    let invited = matches!(h.act, Act::Challenge | Act::Cast);
    let earned = n.progress.outing.silk;
    let close = p.center().distance(CRADLE) < 8.;
    let recovery = h.last_result(clock) == Some(Beat::Slipped);
    let show = held || invited || recovery || n.progress.outing.pin == Lead::Silk || close;
    let steady = motion == Motion::Reduced;
    let t = if steady { 0. } else { clock };
    let mark = mark.timed(clock).stilled(steady);
    let response = |beat, duration| {
        if steady {
            1.
        } else {
            h.beat_age(beat, clock)
                .map_or(1., |age| ease(age / duration))
        }
    };
    // The unlocked colony survives a miss. Leave the practice sash
    // open until a real crossing, even after the slip notice expires.
    let joined = if !earned || held || k.slip.is_some() {
        0.
    } else if invited {
        1. - response(Beat::Challenge, 0.20)
    } else {
        response(Beat::Mended, 0.58)
    };
    let tension = if held {
        k.tension()
    } else if recovery {
        k.tension() * (1. - response(Beat::Slipped, 0.30))
    } else {
        f32::from(earned && !invited && k.slip.is_none())
    };
    let center = if held {
        k.seam()
    } else if recovery {
        k.seam().lerp(SEAM, response(Beat::Slipped, 0.43))
    } else {
        SEAM
    };
    let old = m.material;
    m.guardian(|m| {
        // The pearl is fixed at the real target. The keeper works the two
        // ends of the sash, one in each paw, around that point.
        let (hook, paws) = silk::keeper(m, EYE, t, tension, joined);
        filament(m, hook, hook.with_y(20.4), t, false);
        if held || joined > 0. {
            for (paw, sign) in paws.into_iter().zip([-1., 1.]) {
                let hem = center + Vec3::Y * sign * (1.36 - 1.28 * joined);
                filament(m, paw, hem, t, held || joined > 0.85);
                if joined > 0. {
                    filament(m, hem, hem.lerp(TURN, joined), t, true);
                }
            }
        }
    });
    if earned || show {
        m.hoop(|m| sash::draw(m, center, t, joined, h.seam_lit(), mark));
    }
    m.hoop(|m| {
        if held {
            tassel(m, p, t, h.seam_lit(), g.homing(2), mark);
        } else {
            cradle(m, p, t, show, earned, invited);
            if show && (invited || at_cradle(p) && !earned) {
                aim(m, mark);
            }
        }
    });
    if h.act == Act::Braced && !across(p) {
        wayfinding::trail(m, CRADLE, TURN, Vec3::NEG_Z, mark);
    }
    m.material = old;
}

// The tassel turns jade when a stitch would hold. With guidance off it
// keeps its gold.
fn stitch(ready: bool, mark: Waymark) -> u32 {
    mark.dye(ready, MINT, HONEY)
}

// A pair of brackets outside the keeper's paws, never an opening to fly
// through. They aim the scout along the line between them, so they are
// guidance: hidden at Off and still under Steady camera.
fn aim(m: &mut Mesh, mark: Waymark) {
    if !mark.shown() {
        return;
    }
    for sign in [-1., 1.] {
        let side = Vec3::X * sign;
        let at = EYE + side * 1.44;
        let draw = (mark.clock() * 3.7).sin() * 0.06;
        let tip = at - side * (0.33 + draw);
        for y in [-1., 1.] {
            let tail = at + Vec3::Y * (y * 0.42);
            m.tri(tail, tip, at + side * 0.18, INK, 0.11);
            m.tri(tail, tip, at - side * 0.05 + Vec3::Z * 0.06, HONEY, 1.43);
        }
    }
}

fn cradle(m: &mut Mesh, p: Pose, t: f32, show: bool, earned: bool, invited: bool) {
    let floor = CRADLE.with_y(4.77);
    let here = at_cradle(p);
    let waiting = earned && !invited;
    let glow = if here || waiting { MINT } else { HONEY };
    m.material = Material::Silk;
    // The low outline allows a return visit without a tracked quest.
    for i in 0..32 {
        let point = |u: f32| {
            let a = u * TAU / 32.;
            floor + vec3(a.sin(), 0., a.cos()) * 1.23
        };
        let a = point(i as f32);
        let b = point(i as f32 + 1.);
        stripe(
            m,
            a,
            b,
            (a - floor) * 0.028,
            if earned { MINT } else { CORAL },
            0.85,
        );
    }
    if !show {
        return;
    }
    for sign in [-1., 1.] {
        let x = Vec3::X * sign;
        let knot = CRADLE + x * 1.72;
        filament(m, floor + x * 1.2, knot, t, false);
        bobbin(m, knot, x, glow, t);
    }
    // An invitation shows the aiming brackets from `aim` instead.
    if !(invited || here && !earned) && !waiting {
        let normal = (CRADLE - START).with_y(0.).normalize_or(Vec3::NEG_Z);
        leaves(m, CRADLE, normal, HONEY, t);
    }
}

/// Two crescent leaves of folded gold paper. The dark backing extends
/// beyond both edges so the rim reads against the moon as well as velvet.
fn leaves(m: &mut Mesh, at: Vec3, normal: Vec3, dye: u32, t: f32) {
    let across = normal.cross(Vec3::Y);
    m.material = Material::Silk;
    for sign in [-1., 1.] {
        let cut = |j: usize| {
            let u = j as f32 / 20.;
            let a = (u - 0.5) * PI * 0.89;
            let radial = across * (sign * a.cos()) + Vec3::Y * a.sin();
            let bulge = (PI * u).sin();
            let inner = at + radial * 1.76;
            let w = radial * (0.066 + bulge * 0.225);
            [
                inner,
                inner + w * 0.23,
                inner + w * 0.45 - normal * 0.093,
                inner + w * 0.79,
                inner + w,
            ]
        };
        let mut last = cut(0);
        for j in 1..=20 {
            let next = cut(j);
            let sheen = (j as f32 * 0.41 + t * 2.8).cos() * 0.21;
            for (l, (ink, glow)) in [(INK, 0.14), (PEARL, 1.15), (dye, 1.39 + sheen), (INK, 0.17)]
                .into_iter()
                .enumerate()
            {
                m.quad(last[l], next[l], next[l + 1], last[l + 1], ink, glow);
            }
            last = next;
        }
        // Inward points at the equator mark the required height.
        let root = at + across * (sign * 2.42);
        let tip = at + across * (sign * 1.8) - normal * 0.16;
        for side in [-1., 1.] {
            let barb = root + Vec3::Y * (side * 0.26);
            m.tri(root, barb, tip, if side < 0. { dye } else { PEARL }, 1.32);
            m.tri(barb, root, root + across * (sign * 0.25), INK, 0.28);
        }
    }
}

/// A lacquered spindle, two contrasting caps and three cut silk tails.
fn bobbin(m: &mut Mesh, at: Vec3, across: Vec3, dye: u32, t: f32) {
    let y = Vec3::Y;
    let normal = across.cross(y);
    m.material = Material::Bronze;
    m.tube(at - y * 0.16, at + y * 0.16, 0.143, 0.143, 6, dye, 1.32);
    for side in [-1., 1.] {
        m.tube(
            at + y * (side * 0.16),
            at + y * (side * 0.215),
            0.18,
            0.08,
            6,
            INK,
            0.24,
        );
        m.tube(
            at + y * (side * 0.214),
            at + y * (side * 0.28),
            0.083,
            0.034,
            6,
            PEARL,
            1.18,
        );
    }
    m.material = Material::Silk;
    for j in [-1., 0., 1.] {
        let root = at - y * 0.23 + across * (j * 0.043);
        let tail = root - y * (0.75 - j * j * 0.19)
            + across * (0.1 * j + 0.091 * (3.1 * t + j).sin())
            + normal * (0.047 * j);
        let width = across * 0.059;
        let ridge = root.lerp(tail, 0.69) + normal * 0.039;
        m.quad(
            root - width,
            root,
            ridge,
            tail - width * 0.88,
            MULBERRY,
            0.53,
        );
        m.quad(root, root + width, tail + width * 0.88, ridge, CORAL, 0.97);
        m.tri(tail - width * 0.88, ridge, tail + width * 0.88, dye, 1.35);
    }
}

// The tassel and the scout's ply. Jade when a stitch would hold times the
// stitch, so it is guidance. With guidance off they keep their gold.
fn tassel(m: &mut Mesh, p: Pose, t: f32, seam_lit: bool, homing: bool, mark: Waymark) {
    let ready = seam_lit && mark.shown();
    let dye = stitch(ready, mark);
    let forward = (TURN - CRADLE).normalize_or(Vec3::NEG_Z);
    let top = TURN + Vec3::Y * 2.32;
    leaves(m, TURN, forward, dye, t);
    bobbin(m, top, forward.cross(Vec3::Y), dye, t);
    filament(m, top + Vec3::Y * 0.28, top.with_y(20.3), t, true);

    // The silk leaves the real third group after its normal delay.
    // A bright double ply makes the direction visible against the scenery.
    let scout = p.flock[2];
    let span = scout - p.center();
    if !p.home[2] && span.length_squared() > 0.81 {
        let aim = span.normalize_or(Vec3::X);
        let tip = p.center() + aim * 0.48;
        let up = aim.cross(Vec3::Y).cross(aim).normalize_or(Vec3::Z);
        let cross = up.cross(aim);
        for w in [up, cross] {
            stripe(m, scout, tip, w * 0.047, dye, 1.21);
        }
        filament(m, scout + up * 0.056, tip, t, homing || ready);
    }
}

#[test]
fn the_aiming_brackets_leave_with_guidance_off_and_hold_still_when_steady() {
    use crate::flight::guidance::Level;
    let brackets = |level, steady, time| {
        let mut m = Mesh::default();
        aim(&mut m, Waymark::new(level, steady, time));
        bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
    };
    assert!(brackets(Level::Off, false, 0.3).is_empty());
    assert_ne!(
        brackets(Level::Light, false, 0.3),
        brackets(Level::Light, false, 0.7)
    );
    assert_eq!(
        brackets(Level::Light, true, 0.3),
        brackets(Level::Light, true, 0.7)
    );
    assert_eq!(stitch(true, Waymark::new(Level::Off, false, 0.)), HONEY);
    assert_eq!(stitch(true, Waymark::new(Level::Light, false, 0.)), MINT);
}

#[cfg(test)]
fn off() -> Waymark {
    Waymark::new(crate::flight::guidance::Level::Off, false, 0.)
}

#[test]
fn a_missed_rematch_leaves_the_practice_sash_torn_even_after_the_notice() {
    use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
    let reel = OutingReel::MovingSeam;
    let (mut n, mut g) = reel.start();
    let mut m = Mesh::default();
    for i in 0..600 {
        let (input, invite) = reel.input(i, &n, &g);
        n.step(&mut g, input, invite);
    }
    assert!(n.progress.outing.silk && n.hall.keeper.slip == Some(Slip::Timing));
    for motion in [Motion::Full, Motion::Reduced] {
        for age in [0., 2.9] {
            m.vertices.clear();
            draw(
                &mut m,
                &n,
                &g,
                g.pose,
                n.age + age,
                motion,
                Waymark::default(),
            );
            assert!(
                !m.vertices
                    .iter()
                    .any(|v| Vec3::from_array(v.position).distance(SEAM) < 0.64),
                "a miss should leave the space between the hems clear"
            );
        }
    }
}

#[test]
fn the_keeper_moves_the_real_sash_and_keeps_the_tassel_in_quiet_play() {
    use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
    let reel = OutingReel::MovingSeam;
    let (mut n, mut g) = reel.start();
    let mut m = Mesh::default();
    let mut checked = [false; 3];
    for i in 0..reel.ticks() {
        let (input, invite) = reel.input(i, &n, &g);
        n.step(&mut g, input, invite);
        if n.hall.act != Act::Braced {
            continue;
        }
        let center = n.hall.keeper.seam();
        let stage = if center.y > SEAM.y + 2.1 {
            0
        } else if center.y < SEAM.y - 2.1 {
            1
        } else if n.hall.stitch_ready {
            2
        } else {
            continue;
        };
        if checked[stage] {
            continue;
        }
        for motion in [Motion::Full, Motion::NoParticles, Motion::Reduced] {
            m.vertices.clear();
            draw(&mut m, &n, &g, g.pose, n.age, motion, off());
            assert!(m.material == Material::Timber);
            assert!(
                m.vertices
                    .iter()
                    .all(|v| Vec3::from_array(v.position).is_finite())
            );
            let near = |at: Vec3, r: f32| {
                m.vertices
                    .iter()
                    .filter(|v| Vec3::from_array(v.position).distance(at) < r)
                    .count()
            };
            // Both raised bars and the suspended red tassel survive
            // with route hints off, including on a veteran save.
            for sign in [-1., 1.] {
                assert!(near(center + Vec3::Y * sign * 2.62, 1.1) > 45);
            }
            assert!(near(TURN + Vec3::Y * 2.32, 0.34) > 70);
            assert!(near(TURN - Vec3::Y * 1.72, 1.05) > 20);
            if motion == Motion::Reduced {
                let first = bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec();
                m.vertices.clear();
                draw(&mut m, &n, &g, g.pose, n.age + 0.33, motion, off());
                assert!(bytemuck::cast_slice::<_, u8>(&m.vertices) == first);
            }
        }
        checked[stage] = true;
    }
    assert_eq!(checked, [true; 3]);
}

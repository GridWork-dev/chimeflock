//! The tailor's illustrations. Each is one continuous cut with a common
//! scale for the marks of the flock, the porcelain mask and its red tie.
mod figures;
mod lessons;
#[cfg(test)]
mod tests;

use crate::flight::hud::{DARK, GOLD, Hud, RED, WHITE, atlas::Print, paper::JADE};
use cf_gameplay::flight::Species;
use figures::{beetle, mask, starling};
use glam::{Vec2, vec2};
use std::f32::consts::{PI, TAU};

const COOL: u32 = 0x447e93;
const BRASS: u32 = 0xae672b;
const LACQUER: u32 = 0x8b2332;

fn page(h: &mut Hud, origin: Vec2, size: Vec2) -> Print<'_> {
    let mut b = Print {
        hud: h,
        origin: origin + size * 0.5,
        unit: (size.x / 464.).min(size.y / 264.),
    };
    b.glow(Vec2::ZERO, vec2(231., 126.), 0x326076, 0.56);
    for i in 0..67 {
        let angle = 2.4 * i as f32;
        let radius = 0.46 + 0.52 * ((i * 17 % 67) as f32 / 67.);
        let p = Vec2::from_angle(angle) * vec2(223., 118.) * radius;
        b.gem(
            p,
            0.78 + (i % 4) as f32 * 0.39,
            if i % 5 == 0 { GOLD } else { JADE },
            0.51,
        );
    }
    b
}

// The pinpricks are skipped where the gilt rim is broken.
fn aureole(b: &mut Print<'_>, at: Vec2, r: f32, ink: u32) {
    b.glow(at, Vec2::splat(r * 1.18), ink, 0.15);
    b.ellipse(at, Vec2::splat(r * 0.93), DARK, [0.46, 0.76], 46);
    for i in 0..48 {
        let ray = |t| Vec2::from_angle(TAU * t / 48.);
        let dir = ray(i as f32);
        let normal = dir.perp();
        if i % 12 == 0 {
            let mid = at + dir * r;
            b.slab(
                [
                    mid + dir * 6.,
                    mid + normal * 2.4,
                    mid - dir * 6.,
                    mid - normal * 2.4,
                ],
                ink,
                1.,
            );
        } else if (2..11).contains(&(i % 12)) {
            let next = ray(i as f32 + 1.);
            b.stroke(&[at + dir * r, at + next * r], 1.36, ink, 0.9);
            b.stroke(
                &[at + dir * (r - 4.), at + next * (r - 4.)],
                0.87,
                ink,
                0.66,
            );
            b.gem(at + dir * (r + 3.6), 0.93, ink, 0.82);
        }
    }
}

fn point([a, b, c, d]: [Vec2; 4], t: f32) -> Vec2 {
    let m = b.lerp(c, t);
    a.lerp(b, t).lerp(m, t).lerp(m.lerp(c.lerp(d, t), t), t)
}

// A tapered brush stroke edged in a second thread. The short strokes
// along the arc describe the direction even at the lowest scale.
fn ribbon(b: &mut Print<'_>, line: [Vec2; 4], color: u32, width: f32) {
    let mut prev = line[0];
    let mut edge = Vec2::ZERO;
    for i in 1..=32 {
        let t = i as f32 / 32.;
        let p = point(line, t);
        let dir = (p - prev).normalize_or_zero();
        let n = dir.perp();
        let next = n * width * (PI * t).sin();
        b.slab([prev - edge, prev + edge, p + next, p - next], color, 0.76);
        b.stroke(&[prev + edge, p + next], 1., WHITE, 0.81);
        b.stroke(&[prev - edge * 2., p - next * 2.], 1.13, color, 0.61);
        if i % 4 == 0 && (7..28).contains(&i) {
            let q = p + next + n * 4.;
            b.triangle(
                [q + dir * 5., q - dir * 5., q - dir * 9. + n * 3.],
                color,
                0.91,
            );
        }
        prev = p;
        edge = next;
    }
}

// The same six bent legs, two holding hands and ribbed lantern as
// the pearl keeper. Leave the silk loop open around the route mark.
fn spider(b: &mut Print<'_>) {
    let red = 0xe53d35;
    for s in [-1., 1.] {
        let p = |x: f32, y| vec2(x * s, y);
        for (root, knee, toe) in [
            (-5., p(19., -23.), p(27., -11.)),
            (-1., p(31., -14.), p(37., 2.)),
            (4., p(29., 2.), p(32., 19.)),
            (8., p(20., 13.), p(10., 25.)),
        ] {
            let hip = p(7., root);
            let ankle = knee.lerp(toe, 0.72);
            b.stroke(&[hip, knee, ankle, toe], 4.2, DARK, 1.);
            b.stroke(&[hip, knee], 2.9, red, 1.);
            b.stroke(&[knee, ankle], 1.75, GOLD, 1.);
            b.stroke(&[ankle, toe], 2.35, WHITE, 1.);
            b.gem(knee, 2.8, GOLD, 1.);
            b.gem(ankle, 2.3, red, 1.);
        }
        b.stroke(&[p(10., 25.), p(6., 31.), p(0., 33.)], 1.4, GOLD, 1.);
    }
    let lantern = vec2(0., -11.);
    b.ellipse(lantern, vec2(15., 14.), LACQUER, [1.; 2], 16);
    b.ellipse(lantern, vec2(13., 13.), red, [1.; 2], 14);
    b.gem(vec2(0., -25.), 4., GOLD, 1.);
    b.stroke(&[vec2(0., -24.), Vec2::ZERO], 1.65, GOLD, 1.);
    b.ellipse(vec2(0., 4.), vec2(15., 12.), WHITE, [1.; 2], 16);
    for s in [-1., 1.] {
        let p = |x: f32, y| vec2(x * s, y);
        b.stroke(
            &[p(2., -24.), p(7., -19.), p(9., -10.), p(7., -4.)],
            1.65,
            GOLD,
            1.,
        );
        b.triangle([p(0.8, 0.), p(17., -9.), p(12., 1.)], LACQUER, 1.);
        b.ellipse(p(6.6, 5.), Vec2::splat(5.6), DARK, [1.; 2], 10);
        b.gem(p(5., 4.), 2., WHITE, 1.);
        b.gem(p(8., 7.), 1.7, JADE, 1.);
    }
    b.gem(vec2(0., -3.), 2.4, red, 1.);
    b.ellipse(vec2(0., 25.), Vec2::splat(4.8), WHITE, [1.; 2], 10);
}

pub(super) fn colony(h: &mut Hud, origin: Vec2, size: Vec2, groups: [Species; 3], selected: usize) {
    let mut b = page(h, origin, size);
    let anchors = [vec2(-153., -28.), vec2(0., -72.), vec2(153., -28.)];
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(side * x, y);
        ribbon(
            &mut b,
            [p(33., 48.), p(88., 126.), p(118., 40.), p(201., 92.)],
            RED,
            3.,
        );
        ribbon(
            &mut b,
            [p(33., 47.), p(114., 116.), p(163., 85.), p(192., 41.)],
            LACQUER,
            1.5,
        );
    }
    mask(&mut b.inset(vec2(0., 57.), 1.03), false);
    for (i, (&a, &species)) in anchors.iter().zip(&groups).enumerate() {
        let active = i == selected;
        let shell = species == Species::Beetle;
        let ink = match species {
            Species::Starling => GOLD,
            Species::Beetle => JADE,
            Species::Spider => 0xff9b87,
        };
        let side = i as f32 - 1.;
        let path = if species == Species::Spider {
            let hem = vec2(35. * side, 41.);
            [a, a.lerp(hem, 0.33), a.lerp(hem, 0.67), hem]
        } else if i == 1 {
            let bend = if shell { 87. } else { 27. };
            [a, vec2(bend, -51.), vec2(-bend, -15.), vec2(0., 20.)]
        } else if shell {
            [
                a,
                vec2(207. * side, 47.),
                vec2(76. * side, 87.),
                vec2(35. * side, 45.),
            ]
        } else {
            [
                a,
                vec2(79. * side, -23.),
                vec2(88. * side, 27.),
                vec2(35. * side, 45.),
            ]
        };
        ribbon(&mut b, path, ink, if active { 3.2 } else { 1.35 });
        for j in 0..3 {
            let t = 0.55 + 0.1 * j as f32;
            let v = point(path, t);
            if species == Species::Spider {
                b.gem(v, 3.4, WHITE, 1.);
                b.gem(v, 1.7, RED, 1.);
            } else if shell {
                b.gem(v, 5.2, DARK, 1.);
                b.gem(v, 3.65, JADE, 1.);
                b.stroke(&[v - Vec2::Y * 3.5, v + Vec2::Y * 3.5], 1.05, DARK, 1.);
            } else {
                let tangent = point(path, t + 0.08) - v;
                b.bird(
                    v + vec2(0., -6.),
                    6.5,
                    tangent.y.atan2(tangent.x) - PI * 0.5,
                    WHITE,
                );
            }
        }
        if active {
            aureole(&mut b, a, 47., GOLD);
        } else {
            b.glow(a, vec2(45., 35.), ink, 0.12);
        }
        let mut group = b.inset(a, if active { 0.98 } else { 0.74 });
        if species == Species::Spider {
            spider(&mut group);
        } else if shell {
            beetle(&mut group);
        } else {
            starling(&mut group, if i == 2 { -1. } else { 1. });
        }
    }
}

pub(super) fn technique(h: &mut Hud, origin: Vec2, size: Vec2, index: usize, tight: bool) {
    let mut b = page(h, origin, size);
    match index {
        0 => lessons::launch(&mut b),
        1 => lessons::recall(&mut b),
        2 => lessons::check(&mut b),
        3 => lessons::send(&mut b, None),
        4 => lessons::send(&mut b, Some(tight)),
        _ => lessons::mend(&mut b),
    }
}

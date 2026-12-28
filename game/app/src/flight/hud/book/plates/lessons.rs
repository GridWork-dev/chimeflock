//! Movement studies. A single mark is the moment of contact. Gold traces
//! the flock, jade the river lesson and red the Saint's own change of line.
use super::{
    BRASS, COOL, DARK, GOLD, JADE, LACQUER, Print, RED, WHITE, aureole, mask, point, ribbon,
    starling,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

fn gleam(b: &mut Print<'_>, at: Vec2, r: f32) {
    b.glow(at, Vec2::splat(r * 1.2), GOLD, 0.44);
    for i in 0..8 {
        let dir = Vec2::from_angle(i as f32 * TAU / 8.);
        let tip = at + dir * r * if i % 2 == 0 { 1. } else { 0.54 };
        b.triangle(
            [at + dir.perp() * r * 0.12, at - dir.perp() * r * 0.12, tip],
            WHITE,
            1.,
        );
    }
}

pub(super) fn launch(b: &mut Print<'_>) {
    let foot = vec2(-152., 83.);
    let head = vec2(121., -45.);
    b.ellipse(foot, vec2(70., 7.), COOL, [0.51, 0.], 18);
    b.stroke(
        &[foot - Vec2::X * 59., foot + Vec2::X * 88.],
        1.54,
        GOLD,
        0.92,
    );
    for i in 0..14 {
        let angle = -0.28 - i as f32 * 0.181;
        let ray = Vec2::from_angle(angle);
        let tip = foot + ray * if i % 3 == 0 { 44. } else { 28. };
        b.facet(
            [foot, tip, tip + ray.perp() * 3.],
            [WHITE, GOLD, BRASS],
            [1., 0.92, 0.68],
        );
    }
    for i in 0..3 {
        let t = i as f32;
        let line = [
            foot,
            vec2(-100., -42. + t * 95.),
            vec2(-15., -105. + t * 89.),
            head,
        ];
        ribbon(b, line, [GOLD, JADE, RED][i], if i == 1 { 6. } else { 3. });
        for j in 0..4 {
            let k = 0.15 + 0.17 * j as f32 + t * 0.042;
            let q = point(line, k);
            let r = 6. + k * 12.;
            let body = q + vec2(-4., -9.);
            b.bird(body + Vec2::Y * 1.7, r + 1., -0.34, DARK);
            b.bird(body, r, -0.34, WHITE);
        }
    }
    for i in 0..9 {
        let angle = 0.12 * i as f32;
        let tip = head + Vec2::from_angle(angle) * vec2(-130. + (i % 3) as f32 * 22., 113.);
        b.facet(
            [head + vec2(0., -31.), head + vec2(26., 24.), tip],
            [DARK, 0x1a3048, COOL],
            [1.; 3],
        );
        b.triangle([tip, tip.lerp(head, 0.21), tip + vec2(13., 0.)], JADE, 0.81);
    }
    gleam(b, foot, 21.);
    mask(&mut b.inset(head, 0.94), false);
    starling(&mut b.inset(vec2(-22., -31.), 0.94), 1.);
}

fn bronze(b: &mut Print<'_>) {
    b.stroke(&[vec2(0., -121.), vec2(0., -62.)], 9., LACQUER, 1.);
    for y in [-116., -105., -94., -83.] {
        b.stroke(&[vec2(-5., y), vec2(5., y + 4.)], 1.72, GOLD, 1.);
    }
    b.ellipse(vec2(0., -63.), vec2(13., 14.), BRASS, [1.; 2], 18);
    b.ellipse(vec2(0., -63.), vec2(7., 9.), DARK, [1.; 2], 16);
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        let rim = [
            p(0., -59.),
            p(18., -56.),
            p(32., -43.),
            p(41., 21.),
            p(53., 39.),
            p(54., 49.),
            p(0., 48.),
        ];
        for pair in rim.windows(2) {
            b.facet(
                [p(0., -8.), pair[0], pair[1]],
                [if side > 0. { BRASS } else { GOLD }, BRASS, 0x78492a],
                [1.; 3],
            );
        }
        b.stroke(&rim, 2.2, GOLD, 1.);
        for y in [-37., -32., -17., 21., 35., 40.] {
            let end = if y < 0. {
                31.
            } else if y == 21. {
                41.
            } else {
                49.
            };
            b.stroke(
                &[p(0., y - 2.), p(end * 0.55, y - 1.), p(end, y)],
                1.7,
                GOLD,
                0.94,
            );
        }
        for j in 0..4 {
            let x = 4. + j as f32 * 7.5;
            b.gem(p(x, -25.), 3.3, LACQUER, 1.);
            b.gem(p(x, -26.), 2.2, WHITE, 0.92);
            b.gem(p(x + 3., 26.), 2.5, GOLD, 1.);
        }
    }
    b.ellipse(vec2(0., 49.), vec2(54., 9.), DARK, [1.; 2], 26);
    b.ellipse(vec2(0., 47.), vec2(50., 5.), LACQUER, [0.75; 2], 24);
    b.gem(vec2(0., 53.), 12., GOLD, 1.);
}

pub(super) fn recall(b: &mut Print<'_>) {
    let bell = vec2(-18., 0.);
    aureole(b, bell, 85., GOLD);
    bronze(&mut b.inset(bell, 1.));
    for i in 0..3 {
        let y = (i as f32 - 1.) * 76.;
        let line = [
            vec2(-195., y),
            vec2(-21., y * 0.44),
            vec2(-11., -y * 0.35),
            vec2(128., 6. + y * 0.17),
        ];
        ribbon(b, line, if i == 2 { JADE } else { WHITE }, 3.);
        starling(&mut b.inset(vec2(-169., y * 0.86), 0.62), 1.);
        b.bird(point(line, 0.68), 11., 0.18, WHITE);
    }
    gleam(b, bell, 28.);
    mask(&mut b.inset(vec2(145., 8.), 1.14), false);
}

fn hoof(b: &mut Print<'_>, hit: Vec2) {
    let back = vec2(152., -119.);
    for i in 0..14 {
        let t = i as f32 / 13.;
        let top = back
            + vec2(
                -68. + 104. * t,
                (t - 0.45).abs() * 28. + (i % 3) as f32 * 3.,
            );
        let root = vec2(56. + t * 79., 23.);
        b.facet(
            [top, top + vec2(12., 4.), root],
            [0x241e27, BRASS, LACQUER],
            [0.66, 1., 1.],
        );
        b.stroke(&[top + vec2(10., 3.), top.lerp(root, 0.37)], 1., GOLD, 0.52);
    }
    // Bronze ankle bands wrap around the far side, catching light on
    // the same raised stud as the rim of the planted foot.
    for i in 0..3 {
        let center = vec2(113. - i as f32 * 6., -49. + i as f32 * 20.);
        let ring = |x: f32| center + vec2(x * 54., x * 7. - x * x * 6.);
        let edge = vec2(-3., 14.);
        for j in -4..4 {
            let a = ring(j as f32 * 0.25);
            let c = ring((j + 1) as f32 * 0.25);
            b.fade(
                [a, c, c + edge, a + edge],
                [GOLD, BRASS, LACQUER, BRASS],
                [1.; 4],
            );
            b.stroke(&[a, c], 1.82, GOLD, 1.);
            b.stroke(&[a + edge, c + edge], 1.26, BRASS, 1.);
            b.gem(a.lerp(c, 0.5) + edge * 0.46, 2.37, WHITE, 0.93);
        }
    }
    let sole = [
        hit,
        vec2(52., 11.),
        vec2(95., 18.),
        vec2(136., 23.),
        vec2(148., 49.),
        vec2(141., 75.),
        vec2(109., 79.),
        vec2(100., 72.),
        vec2(97., 44.),
        vec2(81., 75.),
        vec2(59., 80.),
        vec2(21., 77.),
        vec2(16., 65.),
        vec2(22., 42.),
        hit,
    ];
    for (i, pair) in sole.windows(2).enumerate() {
        let center = if (2..8).contains(&i) {
            vec2(119., 38.)
        } else {
            vec2(72., 33.)
        };
        b.facet(
            [center, pair[0], pair[1]],
            [0x406476, 0x0d2634, DARK],
            [1.; 3],
        );
    }
    b.triangle(
        [vec2(72., 33.), vec2(95., 18.), vec2(97., 44.)],
        0x406476,
        1.,
    );
    b.triangle(
        [vec2(97., 44.), vec2(95., 18.), vec2(119., 38.)],
        0x315268,
        1.,
    );
    b.stroke(&sole, 2., GOLD, 0.91);
    b.stroke(
        &[vec2(18., 64.), vec2(61., 68.), vec2(84., 64.)],
        2.,
        BRASS,
        0.85,
    );
    b.stroke(
        &[vec2(103., 65.), vec2(124., 68.), vec2(144., 62.)],
        2.,
        BRASS,
        0.85,
    );
    for i in 0..6 {
        let x = i as f32 * 6.;
        b.triangle(
            [vec2(49. + x, 35.), vec2(36. + x, 61.), vec2(41. + x, 54.)],
            COOL,
            0.82,
        );
    }
}

pub(super) fn check(b: &mut Print<'_>) {
    let hit = vec2(33., 25.);
    b.ellipse(vec2(4., 83.), vec2(221., 10.), COOL, [0.62, 0.], 18);
    b.stroke(&[vec2(-203., 81.), vec2(196., 81.)], 1.7, BRASS, 1.);
    hoof(b, hit);

    // The sleeve ends just short of the hand so contact reads as a
    // planted palm first, with the turn around the hoof still to come.
    for foot in [vec2(-151., 79.), vec2(-45., 79.)] {
        let knee = foot + vec2(-7., -34.);
        b.stroke(&[vec2(-98., 22.), knee, foot], 16., 0x192f44, 1.);
        b.stroke(&[knee, foot], 2., COOL, 1.);
        b.stroke(&[foot - Vec2::X * 7., foot + Vec2::X * 17.], 4., GOLD, 1.);
    }
    for i in 0..11 {
        let t = i as f32 / 10.;
        let tip = vec2(-187. + 143. * t, 48. + 16. * t * t + (i % 2) as f32 * 5.);
        let root = vec2(-111. + 40. * t, -9.);
        b.facet(
            [root, root + vec2(21., -4.), tip],
            [DARK, 0x285478, COOL],
            [1.; 3],
        );
        b.triangle(
            [tip, tip.lerp(root, 0.23), tip + vec2(10., -8.)],
            if i % 2 == 0 { GOLD } else { JADE },
            0.77,
        );
    }
    for (y, width) in [(19., 6.), (-6., 2.4)] {
        ribbon(
            b,
            [
                vec2(-76., 18.),
                vec2(-146., 23.),
                vec2(-178., -62.),
                vec2(-210., y),
            ],
            RED,
            width,
        );
    }
    let shoulder = vec2(-79., -7.);
    let elbow = vec2(-39., 9.);
    let cuff = vec2(5., 13.);
    let lower = vec2(-1., 43.);
    b.fade(
        [shoulder, elbow, vec2(-23., 67.), vec2(-65., 48.)],
        [DARK, COOL, DARK, 0x17364a],
        [1.; 4],
    );
    b.fade(
        [elbow, cuff, lower, vec2(-23., 67.)],
        [COOL, 0x214764, DARK, 0x182d44],
        [1.; 4],
    );
    b.stroke(
        &[
            shoulder,
            elbow,
            cuff,
            lower,
            vec2(-23., 67.),
            vec2(-65., 48.),
        ],
        1.9,
        GOLD,
        1.,
    );
    for j in 0..5 {
        let x = j as f32 * 6.;
        b.stroke(
            &[vec2(-55. + x, 18.), vec2(-50. + x, 43. + x * 0.55)],
            1.45,
            COOL,
            0.72,
        );
    }
    b.slab([vec2(-16., 11.), cuff, lower, vec2(-18., 60.)], LACQUER, 1.);
    b.stroke(&[vec2(-13., 13.), vec2(-14., 54.)], 1.7, GOLD, 1.);
    b.stroke(&[cuff, lower], 3.2, GOLD, 1.);
    b.gem(vec2(-7., 31.), 4.1, GOLD, 1.);
    b.gem(vec2(-7., 31.), 2.18, RED, 1.);
    b.slab(
        [vec2(5., 19.), vec2(18., 15.), hit, vec2(4., 35.)],
        WHITE,
        1.,
    );
    for i in 0..4 {
        let wrist = vec2(17. + i as f32 * 3., 19.);
        let tip = wrist + vec2(1. - i as f32, -14. + (i as f32 - 1.).abs() * 3.);
        b.stroke(&[wrist, tip], 2.53, WHITE, 1.);
    }
    mask(&mut b.inset(vec2(-81., -32.), 0.79), false);
    gleam(b, hit, 21.);
    ribbon(
        b,
        [hit, vec2(-61., 95.), vec2(189., 144.), vec2(176., 49.)],
        JADE,
        2.9,
    );
}

fn carp(b: &mut Print<'_>) {
    // The canal fish has a high shoulder, forked silk fins, a lacquer
    // forehead, gold cheek and a collar that narrows into the tail.
    let fin = |b: &mut Print<'_>, root: Vec2, panel: [Vec2; 4]| {
        for (j, pair) in panel.windows(2).enumerate() {
            let silk = if j == 1 { COOL } else { 0x217979 };
            b.facet([root, pair[0], pair[1]], [DARK, silk, JADE], [1.; 3]);
            b.stroke(&[root, pair[0]], 1.28, JADE, 0.98);
        }
        b.stroke(&panel, 1.5, GOLD, 1.);
    };
    let fork = vec2(-64., 15.);
    fin(
        b,
        fork,
        [
            vec2(-76., 1.),
            vec2(-99., -12.),
            vec2(-127., -13.),
            vec2(-94., 10.),
        ],
    );
    fin(
        b,
        fork,
        [
            vec2(-94., 10.),
            vec2(-117., 26.),
            vec2(-125., 42.),
            vec2(-89., 31.),
        ],
    );
    fin(
        b,
        vec2(16., -12.),
        [
            vec2(2., -32.),
            vec2(-13., -39.),
            vec2(-47., -32.),
            vec2(-24., -7.),
        ],
    );
    let body = [
        (-76., 10., 20.),
        (-57., 5., 22.),
        (-37., -8., 21.),
        (-10., -20., 22.),
        (14., -24., 27.),
        (35., -21., 28.),
        (58., -12., 24.),
        (70., 0., 19.),
        (78., 8., 14.),
    ];
    for (i, pair) in body.windows(2).enumerate() {
        let [a, c] = [pair[0], pair[1]]
            .map(|(x, y, z)| [vec2(x, y), vec2(x, y + (z - y) * 0.57), vec2(x, z)]);
        let ink = match i {
            0 => GOLD,
            1..=4 => JADE,
            _ => WHITE,
        };
        let back = if i >= 5 { RED } else { 0x126683 };
        b.fade([a[0], c[0], c[1], a[1]], [back, back, ink, ink], [1.; 4]);
        b.fade([a[1], c[1], c[2], a[2]], [ink, ink, COOL, COOL], [1.; 4]);
        b.stroke(&[a[0], c[0]], 1.65, if i == 2 { RED } else { WHITE }, 1.);
        b.stroke(&[a[2], c[2]], 1.55, JADE, 0.95);
    }
    for i in 0..9 {
        let x = 26. - 10. * i as f32;
        for j in 0..(if i >= 7 { 1 } else { 3 }) {
            let q = vec2(
                x,
                -10. + j as f32 * 11. + (i % 2) as f32 * 4. + (i as f32 - 4.).max(0.) * 3.3,
            );
            b.stroke(
                &[q + vec2(0., -4.), q + vec2(3., 0.), q + vec2(-1., 5.)],
                1.42,
                if i % 4 == 0 { GOLD } else { COOL },
                0.92,
            );
        }
    }
    b.stroke(
        &[
            vec2(39., -19.),
            vec2(30., 0.),
            vec2(33., 17.),
            vec2(39., 25.),
        ],
        3.,
        GOLD,
        1.,
    );
    b.slab(
        [
            vec2(41., -18.),
            vec2(61., -10.),
            vec2(69., 1.),
            vec2(37., -5.),
        ],
        RED,
        1.,
    );
    for (r, c) in [(9., DARK), (7., GOLD), (4.8, DARK)] {
        b.ellipse(vec2(56., 1.), Vec2::splat(r), c, [1.; 2], 16);
    }
    b.gem(vec2(58., -1.), 2.25, WHITE, 1.);
    b.stroke(
        &[vec2(67., 10.), vec2(78., 10.), vec2(79., 12.)],
        2.37,
        LACQUER,
        1.,
    );
    for (i, y) in [7., 21.].into_iter().enumerate() {
        let rise = if i == 0 { -14. } else { 17. };
        let whisker = [
            vec2(75., 13.),
            vec2(117., y + rise),
            vec2(94., y + rise * 1.73),
            vec2(85., y + rise * 1.11),
        ];
        for j in 0..12 {
            let t = j as f32 / 12.;
            b.stroke(
                &[point(whisker, t), point(whisker, t + 1. / 12.)],
                1.8 - t * 0.72,
                GOLD,
                0.99,
            );
        }
    }
    fin(
        b,
        vec2(28., 9.),
        [
            vec2(4., 12.),
            vec2(-16., 27.),
            vec2(-40., 35.),
            vec2(-6., 39.),
        ],
    );
}

pub(super) fn send(b: &mut Print<'_>, bend: Option<bool>) {
    let origin = vec2(-169., 23.);
    let end = vec2(173., 23.);
    let (head, bank) = if let Some(tight) = bend {
        // Compare to the reach of the ordinary tap. The held send turns
        // only after the opening straight. Tight trades reach for angle.
        let (reach, across) = if tight { (0.66, 0.31) } else { (0.8, 0.2) };
        let tip = origin.lerp(end, reach) - Vec2::Y * (end.x - origin.x) * across;
        let hinge = origin.lerp(end, 0.45);
        let control = origin.lerp(end, reach - 0.06);
        for j in 0..14 {
            b.rect(hinge + vec2(j as f32 * 13., -1.), vec2(6., 2.), WHITE, 0.64);
        }
        b.gem(end, 6., GOLD, 1.);
        b.gem(end, 4., DARK, 1.);
        ribbon(b, [origin, origin, hinge, hinge], GOLD, 2.6);
        // Degree elevation keeps the quadratic arc of the scout intact.
        ribbon(
            b,
            [
                hinge,
                hinge.lerp(control, 2. / 3.),
                tip.lerp(control, 2. / 3.),
                tip,
            ],
            JADE,
            4.2,
        );
        carp(&mut b.inset(vec2(34., 71.), 0.86));
        (tip, if tight { -0.72 } else { -0.48 })
    } else {
        ribbon(
            b,
            [origin, origin.lerp(end, 0.32), origin.lerp(end, 0.64), end],
            GOLD,
            3.8,
        );
        ribbon(
            b,
            [origin, vec2(-78., 119.), vec2(85., 107.), vec2(69., 58.)],
            RED,
            4.,
        );
        for i in 0..4 {
            let x = -72. + i as f32 * 46.;
            b.bird(vec2(x, 10.), 11., -0.24, WHITE);
        }
        for i in 0..2 {
            b.bird(
                vec2(-133. + i as f32 * 32., -39. - i as f32 * 22.),
                14.,
                -0.1,
                JADE,
            );
        }
        (end, 0.)
    };
    mask(&mut b.inset(origin, 0.8), false);
    super::figures::bank(&mut b.inset(head, 0.97), 1., bank);
}

pub(super) fn mend(b: &mut Print<'_>) {
    let at = vec2(0., 27.);
    aureole(b, vec2(0., 3.), 105., GOLD);
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(side * x, y);
        ribbon(
            b,
            [p(51., 19.), p(91., 113.), p(171., -13.), p(215., 64.)],
            RED,
            4.,
        );
        ribbon(
            b,
            [p(51., 19.), p(96., 102.), p(138., 91.), p(179., 49.)],
            GOLD,
            1.45,
        );
        starling(&mut b.inset(p(156., -25.), 0.9), -side);
        for i in 0..7 {
            let loc = p(82. + (i * 23 % 81) as f32, -2. - (i * 37 % 87) as f32);
            b.facet(
                [loc, loc + p(5., 12.), loc + p(15., 6.)],
                [GOLD, WHITE, COOL],
                [1.; 3],
            );
        }
    }
    mask(&mut b.inset(at, 1.93), true);
    gleam(b, at + vec2(13., -43.), 11.);
    gleam(b, at + vec2(-24., 21.), 10.);
    gleam(b, at + vec2(29., 23.), 7.);
}

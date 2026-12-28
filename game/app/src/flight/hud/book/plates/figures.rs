//! Close-up cuts of the two living groups and the face they return to.
use super::{BRASS, COOL, DARK, GOLD, JADE, LACQUER, Print, RED, WHITE};
use glam::{Vec2, vec2};

pub(super) fn starling(b: &mut Print<'_>, facing: f32) {
    bank(b, facing, 0.);
}

pub(super) fn bank(b: &mut Print<'_>, facing: f32, angle: f32) {
    let axis = Vec2::from_angle(angle);
    let p = |x, y| axis.rotate(vec2(x * facing, y));
    // Far wing and fork of the tail.
    b.slab(
        [p(-11., 3.), p(15., 6.), p(-11., 28.), p(-36., 31.)],
        0x24405d,
        1.,
    );
    for i in 0..6 {
        let t = i as f32;
        let tip = p(-35. + 4. * t, 33. - 1.32 * t);
        b.triangle(
            [p(-15. + 4. * t, 10.), p(1. + 3. * t, 8.), tip],
            if i % 2 == 0 { COOL } else { 0x396478 },
            1.,
        );
    }
    for (x, y) in [(-48., 20.), (-47., 26.), (-43., 28.)] {
        b.facet(
            [p(-7., 4.), p(-7., 16.), p(x, y)],
            [0x16263f, COOL, GOLD],
            [1.; 3],
        );
    }
    let body = [
        p(-28., 15.),
        p(-13., 4.),
        p(12., -9.),
        p(20., -19.),
        p(32., -18.),
        p(38., -12.),
        p(32., -3.),
        p(17., 10.),
        p(2., 14.),
        p(-28., 15.),
    ];
    for pair in body.windows(2) {
        b.facet(
            [p(14., 0.), pair[0], pair[1]],
            [DARK, 0x274558, 0x1a3555],
            [1.; 3],
        );
    }
    b.stroke(&body, 1.7, JADE, 0.83);
    b.triangle([p(30., -16.), p(48., -14.), p(32., -10.)], GOLD, 1.);
    b.ellipse(p(26., -11.), vec2(3.5, 3.5), GOLD, [1.; 2], 9);
    b.ellipse(p(26., -11.), vec2(2., 2.), DARK, [1.; 2], 8);
    b.gem(p(27., -12.), 1.1, WHITE, 1.);
    b.stroke(&[p(32., -4.), p(21., 1.), p(8., 10.)], 1.9, GOLD, 0.9);

    // Raised primaries. Each carries its own engraved light edge.
    b.slab(
        [p(-16., 4.), p(-30., -34.), p(-5., -23.), p(15., -3.)],
        0x285978,
        1.,
    );
    for i in 0..8 {
        let t = i as f32 / 7.;
        let tip = p(-45. + 16. * t, -5. - 32. * t);
        let joint = p(-13. + 14. * t, 8. - 23. * t);
        let root = p(2. + 12. * t, 9. - 12. * t);
        b.facet(
            [root, tip, joint + p(0., 6.)],
            [0x142941, 0x599cb2, 0x21465b],
            [1.; 3],
        );
        b.triangle([tip, joint, joint + p(0., 4.)], 0x142636, 1.);
        b.stroke(
            &[tip, joint],
            1.08,
            if i % 3 == 1 { GOLD } else { JADE },
            0.92,
        );
        b.triangle(
            [
                tip,
                tip.lerp(joint, 0.28),
                tip.lerp(joint, 0.19) + p(0., 3.),
            ],
            WHITE,
            0.82,
        );
    }
    b.stroke(&[p(-29., -37.), p(-5., -24.), p(14., -5.)], 2.2, GOLD, 1.);
    for i in 0..6 {
        let x = i as f32 * 3.;
        b.gem(p(x - 3., -7. + (i % 2) as f32 * 4.), 1.26, WHITE, 0.92);
    }
}

pub(super) fn beetle(b: &mut Print<'_>) {
    b.ellipse(Vec2::ZERO, vec2(19., 30.), DARK, [1.; 2], 20);
    b.ellipse(vec2(0., -22.), vec2(11., 10.), COOL, [1.; 2], 12);
    b.gem(vec2(0., -24.), 7., DARK, 1.);
    b.gem(vec2(0., -26.), 3., GOLD, 1.);
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        for i in 0..3 {
            let t = i as f32 - 1.;
            let knee = p(26. + 4. * (1. - t.abs()), t * 13.);
            b.stroke(&[p(13., t * 9.), knee, p(34., t * 24. - 2.)], 1.9, GOLD, 1.);
            b.gem(knee, 2.4, JADE, 1.);
        }
        b.stroke(&[p(5., -25.), p(10., -32.), p(19., -36.)], 1.8, JADE, 1.);
        b.gem(p(19., -36.), 2.8, GOLD, 1.);
        let tip = p(47., -24.);
        let shoulder = p(9., -9.);
        b.fade(
            [shoulder, p(28., -23.), tip, p(30., 1.)],
            [JADE, WHITE, JADE, COOL],
            [0.95, 0.92, 0.69, 0.85],
        );
        for i in 0..6 {
            b.stroke(
                &[shoulder, tip.lerp(p(29., 1.), i as f32 / 6.)],
                1.,
                COOL,
                0.96,
            );
        }
        let shell = [
            p(1.4, -10.),
            p(14., -10.),
            p(22., 1.),
            p(18., 17.),
            p(8., 27.),
            p(1.4, 30.),
            p(1.4, -10.),
        ];
        for pair in shell.windows(2) {
            b.facet(
                [p(10., 4.), pair[0], pair[1]],
                [WHITE, JADE, 0x518ea2],
                [1.; 3],
            );
        }
        b.stroke(&shell, 1.85, WHITE, 1.);
        b.slab(
            [p(1., -22.), p(11., -22.), p(15., -12.), p(1., -10.)],
            JADE,
            1.,
        );
        b.stroke(&[p(2., -22.), p(11., -22.), p(15., -12.)], 1.6, GOLD, 1.);
        b.stroke(
            &[p(3., -8.), p(9., 0.), p(6., 11.), p(13., 17.)],
            1.3,
            BRASS,
            1.,
        );
        b.gem(p(12., 7.), 4.28, COOL, 1.);
        b.gem(p(12., 7.), 2.8, WHITE, 1.);
        b.gem(p(7., 17.), 2.7, BRASS, 1.);
    }
}

pub(super) fn mask(b: &mut Print<'_>, mended: bool) {
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        // Swept combs and cinnabar drops match the larger break print.
        for (x, y) in [(40., -68.), (58., -44.)] {
            let root = p(x * 0.48, y * 0.24);
            let tip = p(x, y);
            let joint = p(x * 0.87, y * 0.49);
            b.facet(
                [root, p(x * 0.65, y * 0.6), tip],
                [BRASS, WHITE, WHITE],
                [1.; 3],
            );
            b.facet([root, joint, tip], [LACQUER, COOL, GOLD], [1.; 3]);
            b.stroke(&[root, joint, tip], 1.24, GOLD, 1.);
            b.triangle(
                [root, p(x * 0.73, y * 0.55), p(x * 0.84, y * 0.44)],
                DARK,
                1.,
            );
        }
        b.stroke(&[p(35., -10.), p(41., 23.)], 2.8, LACQUER, 1.);
        for bead in [p(36., -9.), p(41., 24.)] {
            b.gem(bead, 6.8, GOLD, 1.);
            b.gem(bead, 4.9, LACQUER, 1.);
            b.gem(bead, 2.25, WHITE, 1.);
        }
        let rim = [
            p(0., -37.),
            p(14., -34.),
            p(25., -25.),
            p(32., -13.),
            p(31., 5.),
            p(26., 19.),
            p(15., 32.),
            p(0., 41.),
        ];
        let glaze = if side > 0. { 0xc9dedc } else { 0xfffbeb };
        for pair in rim.windows(2) {
            b.facet(
                [p(0., -3.), pair[0], pair[1]],
                [glaze, glaze, 0x9cb3be],
                [1.; 3],
            );
        }
        b.stroke(&rim, 2.4, DARK, 1.);
        b.stroke(&rim, 1., GOLD, 1.);
        let eye = [
            p(4., -1.),
            p(12., -10.),
            p(29., -12.),
            p(21., -3.),
            p(13., 0.),
            p(4., -1.),
        ];
        for pair in eye.windows(2) {
            b.triangle([p(16., -6.), pair[0], pair[1]], DARK, 1.);
        }
        b.stroke(&eye, 0.92, BRASS, 0.95);
        b.gem(p(15., -6.), 2.18, GOLD, 1.);
        b.triangle([p(7., -11.), p(17., -22.), p(25., -18.)], LACQUER, 1.);
        b.triangle([p(25., 4.), p(21., 10.), p(9., 12.)], LACQUER, 1.);
        for i in 0..4 {
            let x = 24. - i as f32 * 2.8;
            let y = 14. + i as f32 * 2.5;
            b.stroke(&[p(x, y), p(x - 4., y - 0.8)], 1., BRASS, 0.9);
        }
    }
    b.gem(vec2(0., -22.), 5.7, RED, 1.);
    b.gem(vec2(0., -22.), 2.3, GOLD, 1.);
    b.gem(vec2(0., 17.), 3.5, RED, 1.);
    if mended {
        let seam = [
            vec2(13., -34.),
            vec2(6., -24.),
            vec2(10., -18.),
            vec2(2., -7.),
            vec2(-3., 4.),
            vec2(-13., 11.),
            vec2(-9., 18.),
            vec2(-17., 29.),
        ];
        for (width, ink) in [(3.8, BRASS), (2.25, GOLD)] {
            b.stroke(&seam, width, ink, 1.);
            b.stroke(
                &[seam[4], vec2(9., 12.), vec2(16., 12.), vec2(22., 21.)],
                width,
                ink,
                1.,
            );
        }
    }
}

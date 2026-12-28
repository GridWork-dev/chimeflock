//! Six woodcuts, each built up from its own waterline. The roofs share a
//! pair of sweeping eaves, even on the tiny houses along Lantern Street.
use super::{DARK, GOLD, Place, Print, RED, WHITE};
use glam::{Vec2, vec2};
use std::f32::consts::{PI, TAU};

const BLUE: u32 = 0x377e87;
const TILE: u32 = 0x173946;
const JADE: u32 = 0x81d9c3;
const BRONZE: u32 = 0xc47b3d;
const LACQUER: u32 = 0x942f23;
const CHERRY: u32 = 0xf9ab8f;

pub(super) fn draw(b: &mut Print<'_>, place: Place, hidden: bool) {
    b.glow(vec2(0., -32.), vec2(86., 47.), DARK, 0.84);
    b.ellipse(vec2(0., -2.), vec2(64., 6.), DARK, [0.95, 0.76], 16);
    match place {
        Place::Aviary => aviary(b),
        Place::Street => street(b),
        Place::Square => square(b),
        Place::Garden => garden(b),
        Place::Canal => canal(b),
        Place::Opera => theatre(b, hidden),
    }
}

// A dark undercut, three upper planes and a narrow, lifted gold lip.
fn eaves(b: &mut Print<'_>, y: f32, width: f32, rise: f32, edge: u32) {
    for side in [-1.0_f32, 1.] {
        let p = |x, h| vec2(x * width * side, y + h * rise);
        let top = p(0., -1.);
        let ridge = p(0.19, -1.);
        let bend = p(0.56, -0.32);
        let tip = p(1., -0.34);
        let hem = [p(0., 0.), p(0.53, -0.025), p(0.83, -0.14), tip];
        b.slab([top, ridge, bend, hem[0]], TILE, 1.);
        b.triangle([hem[0], bend, tip], BLUE, 1.);
        b.slab([hem[0], tip, p(0.76, 0.19), p(0., 0.28)], DARK, 1.);
        b.stroke(&[top, ridge, bend, tip], 1.24, edge, 0.62);
        for i in 1..7 {
            let t = i as f32 / 7.;
            b.stroke(&[p(0.23 * t, -0.88), p(t * 0.78, -0.08)], 0.92, JADE, 0.34);
        }
        b.stroke(&hem, 2., edge, 0.98);
        b.triangle([tip, p(0.89, -0.32), p(1.04, -0.61)], edge, 1.);
        for i in 1..8 {
            let x = i as f32 * 0.096;
            b.gem(p(x, 0.14 - x * x * 0.16), 0.9, edge, 0.92);
        }
    }
}

fn lattice(b: &mut Print<'_>, top: Vec2, width: f32, height: f32, light: u32) {
    b.rect(
        top - Vec2::splat(1.6),
        vec2(width, height) + Vec2::splat(3.2),
        DARK,
        1.,
    );
    b.rect(top, vec2(width, height), light, 1.);
    for i in 1..4 {
        b.rect(
            top + vec2(width * i as f32 * 0.25 - 0.56, 0.),
            vec2(1.12, height),
            LACQUER,
            0.99,
        );
    }
    b.rect(top + vec2(0., height * 0.38), vec2(width, 1.), DARK, 0.97);
}

fn aviary(b: &mut Print<'_>) {
    b.glow(vec2(0., -51.), vec2(55., 46.), GOLD, 0.13);
    b.rect(vec2(-1., -101.), vec2(2., 32.), GOLD, 1.);
    for (y, r) in [(-100., 1.7), (-96., 2.6), (-91., 3.6)] {
        b.gem(vec2(0., y), r, GOLD, 1.);
    }
    for (x, y, len) in [(0., -90., 32.), (7., -85., 23.)] {
        let a = vec2(x, y);
        b.slab(
            [
                a,
                a + vec2(len * 0.63, -4.),
                a + vec2(len, 1.),
                a + vec2(0., 4.),
            ],
            RED,
            1.,
        );
        b.triangle(
            [
                a + vec2(len * 0.66, -4.),
                a + vec2(len * 1.42, -2.),
                a + vec2(len, 1.),
            ],
            GOLD,
            0.92,
        );
    }
    for (x, y, r, a) in [
        (-42., -75., 10., -0.25),
        (-27., -90., 6., 0.45),
        (-23., -71., 4., -0.2),
        (42., -70., 7., 0.33),
        (52., -79., 4., 0.07),
    ] {
        b.bird(vec2(x, y), r, a, WHITE);
    }
    for (i, (y, w)) in [(-65., 27.), (-44., 37.), (-24., 48.)]
        .into_iter()
        .enumerate()
    {
        let body = w * 0.68;
        b.rect(vec2(-body, y), vec2(body * 2., 23.), LACQUER, 1.);
        for side in [-1.0_f32, 1.] {
            let post = side * body;
            b.rect(vec2(post - 2., y), vec2(4., 22.), RED, 1.);
            b.rect(vec2(post + 1., y), vec2(1., 22.), GOLD, 0.87);
            if i > 0 {
                b.lantern(
                    vec2(w * 0.88 * side, y + 5.),
                    if i == 2 { 3.6 } else { 2.4 },
                );
            }
        }
        lattice(
            b,
            vec2(-body + 4., y + 5.),
            2. * body - 8.,
            12.,
            if i == 1 { WHITE } else { GOLD },
        );
        if i == 2 {
            b.rect(vec2(-9., y + 5.), vec2(18., 18.), DARK, 1.);
            b.rect(vec2(-7., y + 6.), vec2(14., 17.), BLUE, 1.);
            b.bird(vec2(0., y + 13.), 6., -0.08, WHITE);
        }
        eaves(b, y, w, if i == 0 { 19. } else { 11. }, GOLD);
        b.rect(
            vec2(-body - 4., y + 18.),
            vec2(body * 2. + 8., 2.),
            BRONZE,
            1.,
        );
    }
    for i in 0..3 {
        b.rect(
            vec2(-39. - i as f32 * 6., -5. + i as f32 * 2.6),
            vec2(78. + i as f32 * 12., 1.2),
            GOLD,
            0.85,
        );
    }
}

fn street(b: &mut Print<'_>) {
    b.glow(vec2(0., -32.), vec2(65., 46.), 0xff982f, 0.19);
    b.slab(
        [
            vec2(-1., -24.),
            vec2(1., -24.),
            vec2(29., 0.),
            vec2(-29., 0.),
        ],
        BRONZE,
        1.,
    );
    for i in 1..7 {
        let t = (i as f32 / 7.).powi(2);
        b.rect(
            vec2(-25. * t, -22. + 22. * t),
            vec2(50. * t, 0.8 + t),
            GOLD,
            1.,
        );
    }
    for side in [-1.0_f32, 1.] {
        for i in 0..2 {
            let x = side * (21. + 22. * i as f32);
            let height = if i == 0 {
                33.
            } else if side > 0. {
                54.
            } else {
                47.
            };
            let y = if i == 0 { -18. } else { -2. };
            let mut house = b.inset(vec2(x, y), if i == 0 { 0.69 } else { 1. });
            let w = 16.;
            house.rect(vec2(-w, -height), vec2(2. * w, height), LACQUER, 1.);
            lattice(&mut house, vec2(-12., -height + 5.), 24., 13., GOLD);
            lattice(&mut house, vec2(-12., -16.), 24., 13., BRONZE);
            eaves(&mut house, -height, 22., 12., JADE);
            eaves(&mut house, -20., 21., 7., GOLD);
            let panel_x = -side * 14. - 3.;
            house.rect(vec2(panel_x, -height + 9.), vec2(7., 24.), DARK, 1.);
            house.rect(vec2(panel_x + 1., -height + 10.), vec2(5., 22.), RED, 1.);
            for j in 0..3 {
                house.gem(
                    vec2(panel_x + 3.5, -height + 15. + 6. * j as f32),
                    1.92,
                    WHITE,
                    1.,
                );
            }
        }
    }
    for (y, dip, slant, r, n) in [(-63., 17., -5., 3.55, 6), (-47., 14., 3., 3.6, 4)] {
        let at = |x: f32| vec2(x * 43., y + dip * (1. - x * x) + x * slant);
        for i in 0..n {
            let t = -1. + i as f32 * 2. / n as f32;
            b.stroke(&[at(t), at(t + 2. / n as f32)], 1.4, DARK, 1.);
        }
        for i in 0..=n {
            let t = -0.91 + i as f32 * 1.82 / n as f32;
            b.lantern(
                at(t) + vec2(0., 1.4 * r),
                if i == n / 2 { r * 1.41 } else { r },
            );
        }
    }
    for side in [-1.0_f32, 1.] {
        b.lantern(vec2(21. * side, -12.), 4.8);
    }
}

fn square(b: &mut Print<'_>) {
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        // Standards and timber posts.
        b.stroke(&[p(46., -59.), p(46., 0.)], 2., GOLD, 1.);
        b.slab(
            [p(46., -54.), p(59., -54.), p(58., -19.), p(46., -23.)],
            RED,
            1.,
        );
        b.gem(p(52., -43.), 4., GOLD, 1.);
        b.gem(p(52., -43.), 2., LACQUER, 1.);
        b.slab(
            [p(26., -69.), p(32., -69.), p(34., -4.), p(25., -4.)],
            LACQUER,
            1.,
        );
        b.stroke(&[p(26., -66.), p(25., -4.)], 1.6, GOLD, 0.95);
        b.stroke(&[p(31., -66.), p(33., -4.)], 2.4, RED, 1.);
        for y in [-46., -16., -12.] {
            b.stroke(&[p(25., y), p(34., y)], 1.65, GOLD, 0.9);
        }
        b.stroke(&[p(21., -6.), p(39., -6.)], 6., TILE, 1.);
        b.lantern(p(38., -46.), 3.45);
    }
    b.rect(vec2(-40., -55.), vec2(80., 6.), RED, 1.);
    b.rect(vec2(-40., -55.), vec2(80., 1.22), GOLD, 1.);
    b.rect(vec2(-39., -66.), vec2(78., 7.5), LACQUER, 1.);
    b.rect(vec2(-4., -65.), vec2(8., 22.), GOLD, 1.);
    eaves(b, -65., 49., 14., GOLD);
    b.gem(vec2(0., -59.), 5., GOLD, 1.);
    b.gem(vec2(0., -59.), 3., RED, 1.);

    // The suspended bronze has a heavy flared lip and a pair of ox horns.
    b.glow(vec2(0., -29.), vec2(31., 33.), 0xff8626, 0.38);
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        b.slab(
            [p(0., -44.), p(9., -41.), p(15., -16.), p(0., -16.)],
            GOLD,
            1.,
        );
        b.triangle([p(6., -42.), p(14., -16.), p(5., -16.)], BRONZE, 1.);
        b.slab(
            [p(8., -32.), p(17., -35.), p(23., -43.), p(17., -30.)],
            WHITE,
            1.,
        );
        b.triangle([p(10., -28.), p(18., -31.), p(9., -33.)], GOLD, 1.);
        b.stroke(&[p(12., -20.), p(17., -13.), p(0., -13.)], 3., GOLD, 1.);
        b.stroke(&[p(13., -25.), p(0., -25.)], 1.5, LACQUER, 1.);
        b.stroke(&[p(12., -32.), p(0., -32.)], 1.7, LACQUER, 1.);
    }
    b.gem(vec2(0., -29.), 5., LACQUER, 1.);
    b.gem(vec2(0., -29.), 2.8, WHITE, 1.);
    b.ellipse(vec2(0., -12.), vec2(18., 3.), DARK, [1.; 2], 14);
    b.gem(vec2(0., -11.), 4., GOLD, 1.);
    b.rect(vec2(-51., -4.), vec2(102., 2.), BRONZE, 1.);
}

fn garden(b: &mut Print<'_>) {
    b.ellipse(vec2(0., -4.), vec2(62., 9.), 0x285753, [1.; 2], 20);
    b.ellipse(vec2(0., -4.), vec2(47., 6.), JADE, [0.52; 2], 18);
    let center = vec2(5., -26.);
    b.ellipse(center, vec2(25., 25.), 0x154049, [1.; 2], 28);
    b.glow(center, vec2(22., 22.), JADE, 0.62);
    for i in 0..32 {
        let at = |i, r| center + Vec2::from_angle(TAU * i / 32.) * r;
        let t = i as f32;
        b.slab(
            [at(t, 21.), at(t, 26.5), at(t + 1., 26.5), at(t + 1., 21.)],
            if i % 4 == 0 { JADE } else { WHITE },
            1.,
        );
        b.stroke(&[at(t, 19.), at(t + 1., 19.)], 1., GOLD, 0.95);
    }
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        for (x, y, h) in [(32., -4., 9.), (44., 0., 15.), (54., -6., 6.)] {
            b.triangle([p(x - 11., y), p(x, y - h), p(x + 10., y)], BLUE, 1.);
            b.triangle([p(x - 10., y), p(x, y - h), p(x - 2., y - 2.)], JADE, 1.);
        }
    }
    // A flowering branch turns back across the porcelain opening.
    let trunk = [
        vec2(-35., -7.),
        vec2(-25., -33.),
        vec2(-33., -48.),
        vec2(-10., -63.),
        vec2(9., -62.),
        vec2(32., -72.),
    ];
    for (i, pair) in trunk.windows(2).enumerate() {
        let width = 8.5 - i as f32 * 1.6;
        b.stroke(pair, width, DARK, 1.);
        b.stroke(pair, 1.76, BRONZE, 0.9);
    }
    for (x, y, r) in [
        (-46., -43., 8.),
        (-37., -59., 11.),
        (-22., -55., 8.),
        (-9., -67., 13.),
        (8., -61., 9.),
        (26., -67., 9.),
        (38., -71., 6.),
        (25., -54., 7.),
    ] {
        let at = vec2(x, y);
        b.ellipse(at, vec2(1.4, 0.69) * r, 0x9e463c, [1.; 2], 8);
        for j in 0..8 {
            let point = at + Vec2::from_angle(j as f32 * 2.4) * vec2(r, r * 0.6);
            b.ellipse(
                point,
                vec2(0.69, 0.48) * r,
                if j % 3 == 1 { CHERRY } else { 0xe57e62 },
                [1.; 2],
                6,
            );
            b.gem(point - Vec2::Y * 1.8, 1.86, WHITE, 0.86);
        }
    }
    // A low stone lantern is a counterweight to the tree.
    b.rect(vec2(38., -29.), vec2(6., 24.), TILE, 1.);
    b.rect(vec2(36., -29.), vec2(10., 10.), GOLD, 1.);
    b.rect(vec2(40., -29.), vec2(2., 10.), BRONZE, 1.);
    b.triangle(
        [vec2(28., -29.), vec2(41., -39.), vec2(54., -29.)],
        JADE,
        1.,
    );
    b.gem(vec2(41., -39.), 2.8, WHITE, 1.);
    for i in 0..8 {
        let tip = vec2(-15. + (11 * i % 39) as f32, -43. + i as f32 * 4.);
        b.triangle([tip, tip + vec2(3., -3.), tip + vec2(4., 0.)], CHERRY, 1.);
    }
}

fn canal(b: &mut Print<'_>) {
    b.glow(vec2(0., -15.), vec2(64., 29.), BLUE, 0.6);
    let span = |i: f32, h| {
        let x = i / 10.;
        vec2(x * 59., -4. - (1. - x * x) * 26. + h)
    };
    for i in -10..10 {
        let t = i as f32;
        b.slab(
            [
                span(t, 0.),
                span(t + 1., 0.),
                span(t + 1., 10.),
                span(t, 10.),
            ],
            LACQUER,
            1.,
        );
        for (y, width, color) in [
            (-10., 2.9, RED),
            (-5., 1.8, GOLD),
            (0., 3., GOLD),
            (9., 1.4, BRONZE),
        ] {
            b.stroke(&[span(t, y), span(t + 1., y)], width, color, 1.);
        }
        if i % 2 == 0 {
            b.stroke(&[span(t, -13.), span(t, 7.)], 2.6, RED, 1.);
            b.gem(span(t, -13.), 2.5, GOLD, 1.);
        }
        b.stroke(&[span(t, 13.), span(t + 1., 13.)], 1.17, JADE, 0.86);
    }
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        b.stroke(&[p(46., -6.), p(46., -53.), p(35., -53.)], 2.7, DARK, 1.);
        b.stroke(&[p(47., -6.), p(47., -53.), p(35., -53.)], 1.14, GOLD, 1.);
        b.lantern(p(37., -45.), 5.);
        for i in 0..4 {
            b.stroke(
                &[
                    p(12. + 8. * i as f32, -9. + 3. * i as f32),
                    p(25. + 8. * i as f32, -9. + 3. * i as f32),
                ],
                1.23,
                JADE,
                0.7,
            );
        }
    }
    b.slab(
        [
            vec2(-33., -8.),
            vec2(15., -4.),
            vec2(4., 1.),
            vec2(-26., -1.),
        ],
        DARK,
        1.,
    );
    b.stroke(
        &[vec2(-33., -8.), vec2(-16., -4.), vec2(15., -5.)],
        1.34,
        GOLD,
        1.,
    );
    b.rect(vec2(-21., -17.), vec2(8., 9.), GOLD, 1.);
    b.rect(vec2(-20., -16.), vec2(6., 7.), WHITE, 1.);
    b.glow(vec2(-17., -12.), vec2(16., 14.), GOLD, 0.27);
}

fn theatre(b: &mut Print<'_>, hidden: bool) {
    let edge = if hidden { 0x71969b } else { JADE };
    let light = if hidden { BLUE } else { GOLD };
    let silk = if hidden { TILE } else { 0xb43730 };
    b.rect(vec2(-46., -49.), vec2(92., 46.), DARK, 1.);
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y| vec2(x * side, y);
        b.slab(
            [p(19., -53.), p(36., -52.), p(36., -3.), p(26., -6.)],
            silk,
            1.,
        );
        b.triangle([p(3., -48.), p(28., -48.), p(30., -17.)], silk, 1.);
        b.stroke(&[p(2., -49.), p(15., -37.), p(29., -23.)], 1.78, light, 1.);
        b.stroke(&[p(30., -23.), p(24., -5.)], 1.78, edge, 1.);
        b.stroke(&[p(36., -45.), p(36., -3.)], 2.68, light, 1.);
        let mut tower = b.inset(p(46., -2.), 0.75);
        tower.rect(vec2(-13., -43.), vec2(26., 43.), TILE, 1.);
        for y in [-35., -20.] {
            lattice(&mut tower, vec2(-10., y), 20., 10., light);
        }
        eaves(&mut tower, -43., 23., 20., edge);
        b.stroke(&[p(50., -37.), p(50., -64.)], 1.8, edge, 1.);
        b.gem(p(50., -64.), 2.8, light, 1.);
    }
    eaves(b, -49., 53., 19., edge);
    b.stroke(
        &[vec2(-26., -54.), vec2(0., -73.), vec2(26., -54.)],
        2.28,
        light,
        1.,
    );
    b.gem(vec2(0., -72.), 3., light, 1.);
    b.rect(vec2(-62., -5.), vec2(124., 2.), edge, 0.81);
    if hidden {
        b.glow(vec2(0., -21.), vec2(62., 33.), DARK, 0.85);
    } else {
        let axis = vec2(0., -18.);
        b.glow(axis, vec2(27., 27.), GOLD, 0.39);
        for i in 0..16 {
            let at = |i| axis - Vec2::from_angle(PI * i / 16.) * 15.;
            b.triangle([axis, at(i as f32), at(i as f32 + 1.)], WHITE, 1.);
        }
        for i in 1..6 {
            let y = i as f32 * 2.4;
            let r = (225. - y * y).sqrt();
            b.rect(axis + vec2(-r, y), vec2(r * 2., 1.48), GOLD, 0.92);
        }
    }
}

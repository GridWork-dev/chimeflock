//! A broken opera mask caught on its red ties. The face is printed
//! on three independent plates, so the gilt edges still meet before the break.
use super::{DARK, GOLD, H, Hud, RED, WHITE};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const GLAZE: u32 = 0xfffff1;
const COOL: u32 = 0x99b4c9;
const BRASS: u32 = 0xa5622a;
const LACQUER: u32 = 0xab2130;
const NIGHT: u32 = 0x070e22;

fn ease(age: f32, start: f32, end: f32) -> f32 {
    let t = ((age - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Local paper coordinates, y down. Mirroring a plate also mirrors its painted
// features. All distances and stroke widths scale together on narrow screens.
struct Plate<'a> {
    hud: &'a mut Hud,
    origin: Vec2,
    axis: Vec2,
    side: f32,
    opacity: f32,
}

impl Plate<'_> {
    fn at(&self, p: Vec2) -> Vec2 {
        self.origin + self.axis.rotate(vec2(self.side * p.x, p.y))
    }
    fn facet(&mut self, points: [Vec2; 3], inks: [u32; 3]) {
        let uv = vec2(1., H as f32 - 2.);
        for (v, ink) in points.into_iter().zip(inks) {
            self.hud
                .vertices
                .push(self.hud.vertex(self.at(v), uv, ink, self.opacity));
        }
    }
    fn fan(&mut self, root: Vec2, path: &[Vec2], color: u32) {
        for pair in path.windows(2) {
            self.facet([root, pair[0], pair[1]], [color; 3]);
        }
    }
    fn line(&mut self, points: &[Vec2], width: f32, color: u32) {
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let d = (b - a).normalize_or_zero().perp() * (0.5 * width);
            self.fan(a - d, &[a + d, b + d, b - d], color);
        }
    }
    fn gem(&mut self, at: Vec2, w: f32, h: f32, high: u32, low: u32) {
        let both = [at - Vec2::X * w, at + Vec2::X * w];
        self.fan(at - Vec2::Y * h, &both, high);
        self.fan(at + Vec2::Y * h, &both, low);
    }
    fn crest(&mut self, pull: f32) {
        // The two swept combs and cinnabar earring echo the Saint's silhouette.
        for (foot, elbow, knee, tip) in [
            (
                vec2(32., -68.),
                vec2(74., -127.),
                vec2(105., -88.),
                vec2(123., -205.),
            ),
            (
                vec2(67., -28.),
                vec2(102., -88.),
                vec2(124., -58.),
                vec2(173., -137.),
            ),
        ] {
            let mid = elbow.lerp(knee, 0.54);
            let edge = knee.lerp(mid, 0.33);
            self.facet([foot, elbow, mid], [BRASS, WHITE, GLAZE]);
            self.facet([elbow, tip, mid], [COOL, GLAZE, WHITE]);
            self.facet([mid, tip, edge], [COOL, GLAZE, 0x54708c]);
            self.facet([foot, mid, knee], [LACQUER, BRASS, GOLD]);
            self.facet([edge, knee, tip], [GOLD, BRASS, WHITE]);
            self.line(&[elbow, tip, knee], 1.3, GOLD);
            self.fan(elbow.lerp(tip, 0.36), &[mid, foot], NIGHT);
        }
        let stud = vec2(102., -32.);
        let bead = vec2(111. + pull * 14., 56. - pull * 6.);
        self.line(&[stud, bead], 7., LACQUER);
        self.line(&[stud + Vec2::X, bead + Vec2::X], 1.8, RED);
        self.gem(bead, 10., 22., GOLD, BRASS);
        self.gem(bead, 5., 14., WHITE, GOLD);
        self.gem(stud, 20., 23., GOLD, BRASS);
        self.gem(stud, 16., 19., LACQUER, NIGHT);
        for j in 0..8 {
            let ray = Vec2::from_angle(j as f32 * TAU / 8.);
            self.fan(
                stud + ray * 13.,
                &[stud + ray.perp() * 2.9, stud - ray.perp() * 2.9],
                GOLD,
            );
        }
        self.gem(stud, 3.5, 5., GLAZE, WHITE);
    }
    fn brow(&mut self, split: f32, pull: f32) {
        self.crest(pull);
        let seam = [
            vec2(12., -114.),
            vec2(0., -89.),
            vec2(6., -73.),
            vec2(-4., -54.),
            vec2(0., -33.),
            vec2(-7., -24.),
            vec2(2., -8.),
            vec2(-4., 8.),
        ]
        .map(|v| vec2(v.x * self.side, v.y));
        let rim = [
            seam[0],
            vec2(39., -106.),
            vec2(62., -91.),
            vec2(78., -70.),
            vec2(90., -47.),
            vec2(94., -18.),
            vec2(93., -6.),
        ];
        let pivot = vec2(36., -44.);
        let shade = if self.side > 0. { 0xdee4df } else { GLAZE };
        self.fan(pivot, &seam, shade);
        self.fan(pivot, &cheek(self.side), shade);
        for (i, pair) in rim.windows(2).enumerate() {
            let edge = if i < 2 { WHITE } else { COOL };
            self.facet([pivot, pair[0], pair[1]], [shade, edge, edge]);
        }
        // A strip of gold hatching catches the edge of the glaze.
        for i in 0..6 {
            let k = i as f32;
            let p = vec2(39. + k * 4.6, -99. + k * 3.4);
            self.line(&[p, p + vec2(-5. + k * 0.55, 7.)], 1.3, 0xd3a760);
        }
        self.line(&rim, 3.4, NIGHT);
        self.line(&rim, 1.6, GOLD);
        // The centre jewel cleaves on the same contour as the face.
        self.fan(
            vec2(14., -60.),
            &seam[1..5],
            if self.side > 0. { LACQUER } else { RED },
        );
        self.facet(
            [vec2(0., -89.), vec2(14., -60.), vec2(10., -60.)],
            [WHITE, GOLD, BRASS],
        );
        let inner = vec2(14., -5.);
        let tip = vec2(92., -42.);
        let socket = [
            inner,
            vec2(26., -23.),
            vec2(47., -34.),
            vec2(68., -34.),
            tip,
            vec2(78., -21.),
            vec2(61., -9.),
            vec2(41., -3.),
            inner,
        ];
        self.fan(vec2(50., -16.), &socket, NIGHT);
        self.line(&socket[4..], 1.65, BRASS);
        self.facet(
            [inner, vec2(48., -38.), vec2(63., -34.)],
            [NIGHT, 0x253758, NIGHT],
        );
        self.facet(
            [vec2(21., -31.), vec2(51., -59.), vec2(77., -54.)],
            [RED, LACQUER, RED],
        );
        self.facet(
            [vec2(21., -31.), vec2(53., -51.), vec2(77., -54.)],
            [BRASS, WHITE, GOLD],
        );
        let iris = vec2(43., -16.);
        self.gem(iris, 4.5, 11., WHITE, GOLD);
        self.gem(iris, 1.5, 5., GLAZE, GLAZE);
        self.opacity *= split;
        // Foil on the broken edge, with a dark bevel behind it.
        self.line(&seam, 7., NIGHT);
        self.line(&seam, 4.5, BRASS);
        self.line(&seam, 1.7, WHITE);
        self.line(&cheek(self.side), 2.4, GOLD);
        self.line(
            &[seam[4], vec2(9., -21.), vec2(8., -14.), inner],
            1.6,
            BRASS,
        );
    }
    fn jaw(&mut self, split: f32) {
        let top = cheek(self.side);
        let rim = [
            top[6],
            vec2(91., 18.),
            vec2(83., 42.),
            vec2(69., 69.),
            vec2(45., 93.),
            vec2(22., 111.),
            vec2(0., 117.),
        ];
        let pivot = vec2(35., 44.);
        let shade = if self.side > 0. { 0xcad6d9 } else { WHITE };
        self.fan(pivot, &top, shade);
        self.fan(pivot, &[top[0], vec2(0., 117.)], shade);
        for pair in rim.windows(2) {
            self.facet([pivot, pair[0], pair[1]], [shade, COOL, 0x8aa4b6]);
        }
        for i in 0..6 {
            let k = i as f32;
            let p = vec2(44. + k * 4.4, 87. - k * 5.);
            self.line(&[p, p - vec2(8., 0.9 + k * 0.62)], 1.3, 0xc5a164);
        }
        self.line(&rim, 3., NIGHT);
        self.line(&rim, 1.3, GOLD);
        self.facet(
            [top[0], vec2(16., 38.), vec2(0., 36.)],
            [shade, COOL, WHITE],
        );
        self.facet(
            [vec2(0., 55.), vec2(14., 51.), vec2(0., 64.)],
            [RED, LACQUER, LACQUER],
        );
        self.fan(
            vec2(37., 19.),
            &[vec2(75., 7.), vec2(62., 22.), vec2(29., 38.)],
            LACQUER,
        );
        self.facet(
            [vec2(31., 33.), vec2(52., 25.), vec2(24., 59.)],
            [RED, LACQUER, RED],
        );
        self.facet(
            [vec2(71., 18.), vec2(66., 34.), vec2(47., 45.)],
            [GOLD, BRASS, WHITE],
        );
        self.opacity *= split;
        self.line(&top, 6., NIGHT);
        self.line(&top, 3.9, BRASS);
        self.line(&top, 1.6, WHITE);
        self.line(
            &[top[2], vec2(25., 25.), vec2(12., 39.), vec2(20., 48.)],
            1.6,
            BRASS,
        );
        if self.side > 0. {
            self.line(
                &[rim[3], vec2(42., 72.), vec2(39., 81.), vec2(13., 89.)],
                2.,
                BRASS,
            );
        }
    }
}

fn cheek(side: f32) -> [Vec2; 7] {
    [
        vec2(-4. * side, 8.),
        vec2(13., 18.),
        vec2(24., 12.),
        vec2(39., 15.),
        vec2(58., 1.),
        vec2(69., 4.),
        vec2(93., -6.),
    ]
}

// A gilt circle with a gap at each cardinal point. Light shivers run around
// it once at impact. Red threads catch the plates as the ringing dies.
impl Plate<'_> {
    fn halo(&mut self, age: f32) {
        let opacity = self.opacity;
        let center = vec2(0., -22.);
        let pulse = ease(age, 0.15, 0.69);
        for i in 0..96 {
            let ray = |j: f32| Vec2::from_angle((i as f32 + j) * TAU / 96.);
            let point = |j: f32, r: f32| center + ray(j) * r;
            if i % 24 == 0 {
                self.opacity = opacity;
                self.gem(point(0., 190.), 5., 7., WHITE, GOLD);
                self.gem(point(0., 190.), 3., 4., LACQUER, DARK);
            }
            if i % 24 != 0 && i % 24 != 23 {
                self.opacity = opacity * 0.5;
                self.line(&[point(0., 190.), point(1., 190.)], 1.4, GOLD);
            }
            let k = (i % 24).min(24 - i % 24) as f32;
            self.opacity = opacity * (0.6 - 0.032 * k);
            self.line(
                &[
                    point(0., 177.),
                    point(0., if i % 3 == 0 { 167. } else { 173. }),
                ],
                1.7,
                GOLD,
            );
            if pulse < 1. {
                self.opacity = opacity * (1. - pulse);
                let radius = 142. + 55. * pulse;
                self.line(&[point(0., radius), point(1., radius)], 2., WHITE);
            }
        }
        self.opacity = opacity;
    }
    fn thread(&mut self, knot: Vec2, pull: f32) {
        let mut prev = knot;
        for i in 1..=32 {
            let t = i as f32 / 32.;
            let sag = 4. * t * (1. - t);
            let p = knot.lerp(vec2(-18., 113.), t)
                + vec2(125. - 150. * t + pull * 34., 119. - 26. * pull) * sag;
            self.line(&[prev, p], 4.7, LACQUER);
            self.line(&[prev, p], 1.5, RED);
            prev = p;
        }
    }
    fn cut(&mut self, flash: f32) {
        let crack = [
            vec2(-4., 2.),
            vec2(31., -22.),
            vec2(49., -10.),
            vec2(61., -24.),
            vec2(89. + flash * 46., -41.),
        ];
        self.line(&crack, 6., DARK);
        self.line(&crack, 4.4, RED);
        self.line(&crack, 1.9, WHITE);
        let chip = crack[2] + vec2(12. + flash * 8., 25.);
        self.facet(
            [crack[1], vec2(44., -28.), vec2(64., -66.)],
            [RED, GOLD, WHITE],
        );
        self.facet(
            [crack[2], chip, chip + vec2(26., 11.)],
            [GOLD, WHITE, BRASS],
        );
        self.facet(
            [
                chip + vec2(9., -5.),
                chip + vec2(39., -8.),
                chip + vec2(16., -12.),
            ],
            [GOLD, RED, WHITE],
        );
    }
    fn splinters(&mut self, age: f32) {
        let opacity = self.opacity;
        for i in 0..36 {
            let k = i as f32;
            let t = ease(age, 0.16 + 0.007 * (k % 6.), 0.82 + 0.11 * (k % 5.));
            let ray = Vec2::from_angle(2.4 * k);
            let center = vec2(0., -21.)
                + ray * (74. + (97. + 31. * (k % 4.)) * t)
                + Vec2::Y * (219. * t * t - 110. * t);
            let axis = Vec2::from_angle(k * 17. + t * (4. + k % 4.)) * (3. + k % 7.);
            self.opacity = opacity * t.min(0.1) * 10. * (1. - t);
            if i % 4 == 0 {
                let foot = center - axis * 3.;
                let tip = center + axis * 3.;
                self.facet([foot, tip, center - axis.perp()], [DARK, COOL, 0x295781]);
                self.facet([foot, tip, center + axis.perp()], [NIGHT, COOL, NIGHT]);
                self.line(&[foot, tip], 1.3, GOLD);
            } else {
                self.facet(
                    [center + axis, center - axis, center + axis.perp()],
                    [WHITE, GOLD, BRASS],
                );
            }
        }
        self.opacity = opacity;
    }
}

fn brow_motion(side: f32, open: f32) -> (Vec2, f32) {
    let lean = if side > 0. { 0.135 } else { -0.092 };
    (vec2(18. * side, -7. + side * 5.) * open, lean * open)
}

impl Hud {
    pub(super) fn fracture(&mut self, elapsed: f32, steady: bool) {
        let age = if steady { 2. } else { elapsed.clamp(0., 2.) };
        let show = ease(age, 0., 0.12);
        let settle = ease(age, 0.21, 0.92);
        let split = ease(age, 0.10, 0.17);
        let pull = ease(age, 0.16, 0.38) * (1. - ease(age, 0.38, 0.97));
        let open = 0.86 * ease(age, 0.16, 0.46) + 0.67 * pull;
        let (w, h) = (self.size.x, self.size.y);
        let scale = ((w - 542.) / 502.).min(1.25);
        let at = vec2(w * 0.62, h * 0.5).lerp(vec2((w + 550.) * 0.5, h * 0.5), settle)
            + Vec2::Y * (28. * scale);
        self.wash(Vec2::ZERO, self.size, [0.88 * ease(age, 0., 0.34); 4]);

        let axis = Vec2::X * (scale * (0.88 + 0.12 * show));
        let mut plate = Plate {
            hud: self,
            origin: at,
            axis,
            side: 1.,
            opacity: show,
        };
        plate.halo(age);
        for side in [-1., 1.] {
            plate.side = side;
            let (delta, angle) = brow_motion(side, open);
            let stud = delta + Vec2::from_angle(angle).rotate(vec2(102. * side, -32.));
            plate.thread(vec2(stud.x * side, stud.y), pull);
        }
        for side in [-1., 1.] {
            let (delta, angle) = brow_motion(side, open);
            Plate {
                hud: self,
                origin: at + delta * scale,
                axis: axis.rotate(Vec2::from_angle(angle)),
                side,
                opacity: show,
            }
            .brow(split, pull);
            Plate {
                hud: self,
                origin: at + vec2(-5., 28.) * open * scale,
                axis: axis.rotate(Vec2::from_angle(-0.095 * open)),
                side,
                opacity: show,
            }
            .jaw(split);
        }
        if (0.16..1.3).contains(&age) {
            Plate {
                hud: self,
                origin: at,
                axis,
                side: 1.,
                opacity: show,
            }
            .splinters(age);
        }
    }

    // Rejoin the two porcelain leaves at the repaired pip. The split closes
    // from the brow down. Steady mode shows just the finished gold seam.
    pub(super) fn mend(&mut self, at: Vec2, age: f32, steady: bool) {
        if !(0.0..0.88).contains(&age) {
            return;
        }
        let opacity = 1. - ease(age, 0.57, 0.88);
        let gap = if steady { 0. } else { 1. - ease(age, 0., 0.34) };
        self.diamond(at, 9., DARK, opacity);
        for side in [-1., 1.] {
            let mut half = Plate {
                hud: self,
                origin: at + vec2(side * gap * 5., gap * gap * 4.),
                axis: Vec2::X,
                side,
                opacity,
            };
            half.facet(
                [vec2(0., -8.), vec2(8., 0.), vec2(0., 8.)],
                [GLAZE, WHITE, COOL],
            );
        }
        let mut trace = Plate {
            hud: self,
            origin: at,
            axis: Vec2::X,
            side: 1.,
            opacity: opacity * (1. - gap),
        };
        trace.line(
            &[vec2(0., -8.), vec2(-1.7, -1.), vec2(1.4, 1.), vec2(0., 8.)],
            2.3,
            BRASS,
        );
        trace.line(
            &[vec2(0., -8.), vec2(-1.7, -1.), vec2(1.4, 1.), vec2(0., 8.)],
            1.1,
            GOLD,
        );
    }

    pub(super) fn chip(&mut self, hurt: f32, mask: u8, steady: bool) {
        if hurt <= 0. || !(1..=2).contains(&mask) {
            return;
        }
        let age = 1.7 - hurt;
        let flash = if steady { 0. } else { 1. - ease(age, 0., 0.38) };
        let opacity = ease(hurt, 0., 0.68);
        let (w, h) = (self.size.x, self.size.y);
        // Shatter the diamond that just went dark. Keep the objective, the
        // return line and the centre of the screen free for the next move.
        let hit = vec2(w - 38. - 27. * f32::from(2 - mask), 66.);
        self.diamond(hit, 8. + flash * 7., GOLD, opacity * (0.6 + 0.35 * flash));
        self.diamond(hit, 6. + flash * 4., DARK, opacity);
        self.diamond(hit, 4., RED, opacity);
        for side in [-1., 1.] {
            let start = vec2(if side > 0. { 0. } else { w }, 0.);
            // Thin veil at the perimeter, drawn with the shader's linear alpha.
            let veil = |x: f32, y: f32, a: f32| {
                self.vertex(
                    start + vec2(x * side, y * h),
                    vec2(1., H as f32 - 2.),
                    LACQUER,
                    a * opacity,
                )
            };
            let span = 54. + 62. * flash;
            let middle = veil(0., 0.5, 0.41 + flash * 0.42);
            let edge = [
                veil(0., 0.12, 0.),
                veil(span, 0.12, 0.),
                veil(span, 0.88, 0.),
                veil(0., 0.88, 0.),
            ];
            for pair in edge.windows(2) {
                self.vertices.extend_from_slice(&[middle, pair[0], pair[1]]);
            }
            let y = if side > 0. { 0.46 } else { 0.52 };
            let mut edge = Plate {
                hud: self,
                origin: start + Vec2::Y * (h * y),
                axis: Vec2::X,
                side,
                opacity,
            };
            edge.cut(flash);
            if mask == 1 {
                edge.origin.y += h * 0.16 * side;
                edge.axis = Vec2::from_angle(0.34 * side) * 0.68;
                edge.cut(flash);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // The effect uses no font or device. Compare the geometry the HUD actually sends to the GPU.
    fn canvas(size: Vec2) -> Hud {
        Hud {
            fonts: super::super::Fonts {
                pixels: Vec::new(),
                advances: [0.; 192],
            },
            vertices: Vec::new(),
            size,
        }
    }
    fn ink(hud: &Hud) -> impl Iterator<Item = ([f32; 2], [u8; 4])> + '_ {
        hud.vertices.iter().map(|v| (v.p, v.rgba))
    }
    #[test]
    fn a_break_opens_then_holds_the_same_pose_as_steady_mode() {
        for size in [vec2(960., 1024.), vec2(1280., 720.), vec2(1920., 720.)] {
            let mut still = canvas(size);
            still.fracture(0., true);
            let mut moving = canvas(size);
            moving.fracture(0.13, false);
            assert!(!ink(&moving).eq(ink(&still)));
            moving.vertices.clear();
            moving.fracture(3., false);
            assert!(ink(&moving).eq(ink(&still)));
            let ivory = moving.vertices.iter().filter(|v| {
                v.rgba[0] > 230 && v.rgba[1] > 210 && v.rgba[2] > 180 && v.rgba[3] > 235
            });
            assert!(ivory.clone().count() > 20);
            // Keep the face clear of the retry panel, including on narrow screens.
            for v in ivory {
                assert!((v.p[0] + 1.) * 0.5 * size.x > 484.);
                assert!(v.p[0] < 1. && v.p[1].abs() < 1.);
            }
            for i in 0..=60 {
                moving.vertices.clear();
                moving.fracture(i as f32 / 30., false);
                assert!(moving.vertices.len() < 10_000);
                assert!(moving.vertices.iter().all(|v| Vec2::from(v.p).is_finite()));
            }
        }
    }
    #[test]
    fn only_the_damaged_pip_moves_and_the_steady_mend_is_already_closed() {
        let size = vec2(960., 720.);
        let mut a = canvas(size);
        let mut b = canvas(size);
        let at = vec2(922., 66.);
        a.mend(at, 0., true);
        b.mend(at, 0., false);
        assert!(!ink(&a).eq(ink(&b)));
        assert!(
            b.vertices
                .iter()
                .all(|v| ((v.p[0] + 1.) * 0.5 * size.x - at.x).abs() < 14.)
        );
        b.vertices.clear();
        b.mend(at, 0.44, false);
        assert!(ink(&a).eq(ink(&b)));
        b.vertices.clear();
        b.mend(at, 0.89, false);
        assert!(b.vertices.is_empty());
    }

    #[test]
    fn damage_keeps_the_aim_clear_and_fades_completely() {
        let mut hud = canvas(vec2(960., 720.));
        for mask in [1, 2] {
            for steady in [true, false] {
                hud.vertices.clear();
                hud.chip(0., mask, steady);
                assert!(hud.vertices.is_empty());
                for remaining in [1.7, 1.5, 1., 0.5] {
                    hud.vertices.clear();
                    hud.chip(remaining, mask, steady);
                    assert!(!hud.vertices.is_empty());
                    for v in &hud.vertices {
                        assert!(v.p[0].abs() > 0.58 || v.p[1].abs() > 0.7);
                    }
                }
            }
        }
    }
}

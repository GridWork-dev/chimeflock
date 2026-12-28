//! A silk spider over the west walk. Its front pair touch the soles that
//! score the check. Both banks can see the loaded thread straighten.
use super::*;
use cf_gameplay::flight::journey::waters::Weaver;

// Four points aim the sent scout at the loose post. They are guidance:
// hidden with guidance off.
fn reticle(m: &mut Mesh, q: Vec3, mark: Waymark) {
    if !mark.shown() {
        return;
    }
    for k in 0..4 {
        let (s, c) = (k as f32 * FRAC_PI_2).sin_cos();
        let r = vec3(s, c, 0.);
        let x = vec3(c, -s, 0.);
        let at = q + r * 0.77 - Vec3::Z * 0.59;
        m.tri(at + x * 0.142, at - x * 0.142, at - r * 0.29, MINT, 1.98);
    }
}

/// The loose-post reticle while a sent scout can still catch it.
pub(super) fn aim(m: &mut Mesh, n: &Journey, g: &Flight, mark: Waymark) {
    let w = &n.waters.weaver;
    let tap = w.time();
    let active = !n.progress.outing.weaver && tap > 0.;
    if active && tap < 1. && !w.drawn() && g.slipping() {
        m.material = Material::Silk;
        reticle(m, w.loose_post(), mark);
    }
}

#[test]
fn the_loose_post_reticle_leaves_with_guidance_off() {
    use crate::flight::guidance::Level;
    for level in Level::ALL {
        let mut m = Mesh::default();
        reticle(&mut m, LOOM, Waymark::new(level, false, 0.));
        assert_eq!(m.vertices.is_empty(), level == Level::Off, "{level:?}");
    }
}

pub(super) fn fold(m: &mut Mesh, n: &Journey, p: Pose, quiet: bool, mark: Waymark) {
    let w = &n.waters.weaver;
    let free = n.progress.outing.weaver;
    let age = n.waters.release.unwrap_or(if free { 7. } else { 0. });
    let released = ease(age * 2.6);
    let time = if quiet { 0. } else { p.time };
    let tap = w.time();
    let lift = w.lift().max(released);
    let tension = ease(tap) * ease((2.9 - tap) * 3.) * (1. - released);
    let active = !free && tap > 0.;
    let bright = w.through() || w.checked() || w.drawn();
    let side = w.side();
    walk(m);
    for s in [-1., 1.] {
        let post = LOOM.with_y(0.) + Vec3::X * (3.94 * s);
        let tip = post + Vec3::Y * 5.13;
        let loose = side != s;
        let pulling = if loose { 0. } else { tension };
        let rise = if loose { lift } else { released };
        let glow = if loose { MINT } else { FLAME };
        m.material = Material::Timber;
        m.tube(post, tip, 0.117, 0.077, 7, MULBERRY, 0.32);
        m.tube(
            tip - Vec3::Y * 0.19,
            tip + Vec3::Y * 0.09,
            0.23,
            0.068,
            7,
            YELLOW,
            0.74,
        );
        for k in 0..5 {
            let v = tip - Vec3::Y * (k as f32 * 0.78 + 0.46);
            m.tube(
                v - Vec3::Y * 0.06,
                v + Vec3::Y * 0.06,
                0.15,
                0.144,
                5,
                if active { glow } else { OCHRE },
                0.86 + pulling,
            );
        }
        let hem = move |i: usize| {
            let u = i as f32 / 10.;
            let v = 1. - u;
            let wave = (time * 2.7 + s + u * 5.8).sin() * 0.109;
            let ripple = (i % 2) as f32 * 0.123;
            let drop = if w.spilled() {
                1.32
            } else {
                0.74 * pulling * lift
            };
            let y =
                1.68 + 0.76 * u + rise * (2.32 - u * 0.65) - drop + wave * (1. - pulling) - ripple;
            vec3(post.x - s * 3.94 * v, y, post.z - 0.13 - ripple * 1.7)
        };
        m.material = Material::Silk;
        let top = |i: usize| {
            let a = hem(i);
            vec3(a.x, 4.06 + 0.41 * (a.x - LOOM.x).abs() / 4., a.z + 1.1)
        };
        for i in 0..10 {
            let a = hem(i);
            let b = hem(i + 1);
            let color = if i % 2 == 0 { 0x4b2350 } else { 0x872f5d };
            m.letter(
                [a, b, top(i + 1), top(i)],
                color,
                0.36 + 0.1 * rise,
                b'/',
                [0, 255],
            );
            let ribbon = Vec3::Y * 0.112 - Vec3::Z * 0.012;
            m.quad(
                a,
                b,
                b + ribbon,
                a + ribbon,
                if active { glow } else { YELLOW },
                0.88 + pulling,
            );
            let cusp = (a + b) * 0.5 - Vec3::Y * (0.16 + 0.157 * (i % 2) as f32);
            m.tri(a, b, cusp, if i % 2 == 0 { RED } else { OCHRE }, 0.59);
            // As the loose stitches pull straight, a second set of
            // fine ivory stitches appears underneath the hem.
            let point = |u: f32| a.lerp(b, u) + vec3(0., 0.23, 0.028);
            let d = vec3(0., 0.078, 0.011);
            m.quad(
                point(0.12),
                point(0.67),
                point(0.8) + d,
                point(0.25) + d,
                IVORY,
                0.76,
            );
        }
        let anchor = LOOM + vec3(0., 1.05 + rise * 0.66, -0.41);
        let stitch = |u: f32| {
            let droop = (PI * u).sin() * (1. - pulling);
            tip.lerp(anchor, u) - vec3(0., droop * 1.21, 0.56 + droop * 0.12)
        };
        for i in 0..8 {
            let u = i as f32 / 8.;
            cord(
                m,
                stitch(u),
                stitch(u + 0.125),
                0.036 + pulling * 0.016,
                if pulling > 0. { FLAME } else { YELLOW },
                0.69 + pulling * 1.12,
            );
        }
    }
    m.guardian(|m| spider(m, w, time, released, tension));
    let q = w.knot();
    let lamp = q
        + Vec3::Y * 0.99
        + vec3(-1.63, 4.28, 1.81) * ease(age * 0.62)
        + vec3(0.24 * (time * 1.2).sin(), 0.19 * (time * 1.93).cos(), 0.) * released;
    lantern(m, lamp, released, tension);
    if released < 1. {
        // A visible cord through the ribs, an open loop under the hem.
        // Only this lower opening participates in the return.
        let size = 1. - released;
        let color = if w.through() {
            IVORY
        } else if bright {
            MINT
        } else {
            YELLOW
        };
        let glow = if w.exposed() { 2.09 } else { 0.41 };
        let point = |i: usize, r: f32| {
            let (s, c) = (TAU * i as f32 / 20.).sin_cos();
            q + vec3(s * r * 0.69, c * r * 0.779, 0.13 * s * c - 0.21) * size
        };
        for i in 0..20 {
            m.quad(
                point(i, 1.),
                point(i + 1, 1.),
                point(i + 1, 0.79),
                point(i, 0.79),
                color,
                glow,
            );
        }
        for s in [-1., 1.] {
            let a = q + vec3(0., 0.63, -0.21) * size;
            let b = a + vec3(0.42 * s, 0.26, 0.);
            diamond(
                m,
                b,
                vec3(0.461 * s, 0.26, 0.),
                vec3(-0.162 * s, 0.17, 0.),
                RED,
                1.08,
            );
        }
    }
    if active && !w.spilled() && (w.planted() || tap < 1.) {
        check(m, w, tap, mark);
    }
}

// Jade on the planted sole times the answer, like the Meet step notches,
// so it is guidance. With guidance off the ring stays yellow.
fn opened(open: bool, mark: Waymark) -> (u32, f32) {
    if open && mark.shown() {
        (MINT, 2.4)
    } else {
        (YELLOW, 1.09)
    }
}

// The wait contracts into the Weaver's braced sole: the creature's own
// check, a telegraph drawn at every level. The check remains readable
// with all incidental motion disabled.
fn check(m: &mut Mesh, w: &Weaver, tap: f32, mark: Waymark) {
    let open = w.planted();
    let (dye, glow) = opened(open, mark);
    let radius = if open { 0.7 } else { 0.75 + (1. - tap) * 0.71 };
    let center = w.foot() + Vec3::Y * 0.12;
    for i in 0..12 {
        let (s, c) = (i as f32 * TAU / 12.).sin_cos();
        let r = vec3(s, 0., c);
        let x = vec3(c, 0., -s);
        diamond(m, center + r * radius, x * 0.118, r * 0.14, dye, glow);
    }
}

#[test]
fn the_weaver_check_ring_stays_and_only_its_jade_obeys_the_level() {
    use crate::flight::guidance::Level;
    assert_eq!(
        opened(true, Waymark::new(Level::Light, false, 0.)),
        (MINT, 2.4)
    );
    assert_eq!(
        opened(true, Waymark::new(Level::Off, false, 0.)),
        (YELLOW, 1.09)
    );
    assert_eq!(
        opened(false, Waymark::new(Level::Light, false, 0.)),
        (YELLOW, 1.09)
    );
}

fn walk(m: &mut Mesh) {
    let center = LOOM.with_y(0.068) - Vec3::Z * 0.91;
    m.material = Material::Timber;
    for i in 0..16 {
        let edge = center + Vec3::Z * (i as f32 - 7.5) * 0.36;
        let x = Vec3::X * (4.24 + 0.063 * (i as f32 * 5.41).cos());
        let z = Vec3::Z * 0.169;
        m.quad(
            edge - x - z,
            edge - x + z,
            edge + x + z,
            edge + x - z,
            if i % 3 == 0 { 0x522e46 } else { 0x42233d },
            0.25,
        );
        for s in [-1., 1.] {
            diamond(
                m,
                edge + x * 0.95 * s + Vec3::Y * 0.009,
                Vec3::X * 0.12,
                z * 0.61,
                OCHRE,
                0.74,
            );
        }
    }
    for s in [-1., 1.] {
        let start = center + Vec3::X * 4.14 * s;
        cord(
            m,
            start - Vec3::Z * 2.92,
            start + Vec3::Z * 2.92,
            0.053,
            OAK,
            0.38,
        );
    }
}

fn spider(m: &mut Mesh, w: &Weaver, t: f32, released: f32, tension: f32) {
    let side = w.side();
    let age = w.time();
    let press = (1. - ((age - 1.) * 5.2).abs()).max(0.);
    let fold = if w.spilled() { 1. } else { 0. };
    let lean = side * (0.39 + tension * 0.76);
    let body = LOOM
        + vec3(
            lean,
            2.63 + 0.08 * (t * 3.7).sin() - 0.32 * press + released * 0.57,
            0.15,
        );
    m.material = Material::Feather;
    // Eight independent legs. The front pair are long needles, the
    // spinnerets trail from a pale, segmented shuttle at the back.
    for s in [-1., 1.] {
        for i in 0..4 {
            let sweep = i as f32;
            let beat = (t * 4.6 + 2.7 * sweep + s).sin();
            let reach = if i == 0 || i == 3 { 1.84 } else { 3.23 };
            let root = body + vec3(0.39 * s, 0., sweep * 0.414 - 0.77);
            let knee = body
                + vec3(
                    s * (reach * 0.68 + 0.14 * beat),
                    0.91 + 0.28 * beat,
                    sweep * 1.21 - 1.86,
                );
            let mut end = LOOM + vec3(reach * s, 1.93 + 0.11 * beat, 1.51 * sweep - 1.32);
            if i == 0 {
                let lift = if s == side {
                    0.55 * ease(age) * ease((0.98 - age) * 21.) + ease((age - 1.33) * 2.) * 3.
                } else {
                    2.5 + w.lift()
                };
                end = w.foot().with_x(LOOM.x + 1.93 * s)
                    + Vec3::Y * (0.085 + lift.max(released * 3.67));
            }
            let shin = knee.lerp(end, 0.65) + vec3(s * 0.47, 0.03, -0.23);
            m.tube(root, knee, 0.173, 0.103, 5, DEEP, 0.28);
            m.tube(knee, shin, 0.127, 0.081, 5, INK, 0.21);
            m.tube(
                shin,
                end,
                0.099,
                0.021,
                5,
                if i == 0 { HONEY } else { TEAL },
                0.57,
            );
            m.band(
                knee.lerp(shin, 0.05),
                knee.lerp(shin, 0.18),
                0.145,
                0.147,
                5,
                if i == 0 { FLAME } else { YELLOW },
                0.75,
                b"|",
            );
            cord(
                m,
                root + Vec3::Y * 0.132,
                knee + Vec3::Y * 0.092,
                0.036,
                HONEY,
                0.8,
            );
        }
    }
    let head = body - vec3(0., 0.12, 0.77);
    let abdomen = body + vec3(-lean * 0.24, 0.26, 0.61);
    m.oval(body, vec3(0.89, 0.73, 1.01), 10, 6, DEEP, 0.23);
    m.oval(head, vec3(0.72, 0.597, 0.59), 10, 5, NIGHT, 0.28);
    // A shuttle of overlapping printed scales, tapering to a gilt point.
    let skin = |j: usize, i: usize| {
        let (s, c) = (TAU * i as f32 / 12.).sin_cos();
        let u = j as f32 / 6.;
        let r = (u * PI).sin().max(0.).sqrt();
        abdomen + vec3(1.03 * r * c, r * s + u * 0.32, 1.95 * u - 0.51)
    };
    m.material = Material::Porcelain;
    for i in 0..12 {
        for j in 0..6 {
            let c = if j == 3 || j == 5 {
                YELLOW
            } else if i % 3 == 0 {
                TEAL
            } else {
                IVORY
            };
            m.letter(
                [
                    skin(j, i),
                    skin(j + 1, i),
                    skin(j + 1, i + 1),
                    skin(j, i + 1),
                ],
                c,
                0.43,
                b')',
                [0, 255],
            );
        }
    }
    for s in [-1., 1.] {
        let eye = head + vec3(s * 0.277, 0.025, -0.522);
        m.oval(
            eye,
            vec3(0.187, 0.19 - 0.113 * fold, 0.103),
            7,
            4,
            HONEY,
            1.17,
        );
        m.oval(
            eye - Vec3::Z * 0.066 + Vec3::X * side * 0.047,
            vec3(0.089, 0.147 - 0.089 * fold, 0.058),
            6,
            3,
            INK,
            0.14,
        );
        for i in 0..3 {
            let f = i as f32;
            let a = head + vec3(s * (0.18 + 0.155 * f), 0.329 - 0.058 * f, -0.49 + 0.068 * f);
            diamond(m, a, Vec3::X * 0.068, Vec3::Y * 0.081, MINT, 0.91 + tension);
        }
        let mandible = head + vec3(0.24 * s, -0.257, -0.38);
        m.tube(
            mandible,
            mandible + vec3(-0.11 * s, -0.4, -0.24),
            0.152,
            0.01,
            6,
            YELLOW,
            0.58,
        );
    }
}

fn lantern(m: &mut Mesh, at: Vec3, released: f32, tension: f32) {
    m.material = Material::Silk;
    let skin = |i: usize, j: usize| {
        let (s, c) = (TAU * i as f32 / 12.).sin_cos();
        let (y, r) = ((j as f32 / 6. - 0.5) * 2.46).sin_cos();
        let crease = (j % 2) as f32 * 0.047;
        let width = 0.542 * r - crease;
        at + vec3(
            width * c * (1. - 0.31 * tension),
            y * (0.434 + 0.19 * released + 0.1 * tension),
            width * s,
        )
    };
    for i in 0..12 {
        for j in 0..6 {
            let c = if i % 3 == 0 { FLAME } else { HONEY };
            m.letter(
                [
                    skin(i, j),
                    skin(i + 1, j),
                    skin(i + 1, j + 1),
                    skin(i, j + 1),
                ],
                c,
                1.23 + 1.18 * released,
                b'~',
                [0, 255],
            );
        }
    }
    // Amber ribs separate the round paper lamp from the gold thread.
    for i in (0..12).step_by(2) {
        for j in 0..6 {
            cord(m, skin(i, j), skin(i, j + 1), 0.018, RED, 0.51);
        }
    }
    for (j, s) in [(0, -1.), (6, 1.)] {
        let p = at.with_y(skin(0, j).y);
        m.tube(p, p + Vec3::Y * 0.078 * s, 0.21, 0.19, 7, MULBERRY, 0.58);
    }
}

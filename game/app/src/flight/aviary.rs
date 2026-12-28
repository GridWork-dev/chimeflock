//! Between the tailor's workshop and the procession.
//!
//! The fixed pieces are built once per district. Timing for the loose starling,
//! paper strips, occupied perch and separating audience comes from the journey.
use super::pageant::{Dance, Guest};
use super::{court::Fitter, garden, guidance::Waymark, ink::Material, mesh::Mesh, wake::Wake};
use cf_gameplay::flight::journey::{GATE, Journey, PERCH, Parade, SIDE_GATE, SILL, STRIPS, TOY};
use cf_gameplay::flight::{FLOAT_HEIGHT, Flight, Pose, Species};
use cf_gameplay::flight::{journey::Place, layout::Layout};
use glam::{Quat, Vec3, vec3};
use std::{
    f32::consts::{FRAC_PI_4, PI, TAU},
    ops::Range,
};

mod fitting;
#[cfg(test)]
mod homecoming_tests;
mod market;
mod pattern;
mod people;
mod post;
mod workshop;

const BOWL: Vec3 = vec3(PERCH.x, 0., PERCH.z);
const WATER_GATE: Vec3 = vec3(SIDE_GATE.x, 0., SIDE_GATE.z);
/// The sewing table stands on the rules' bench.
const TABLE: Vec3 = {
    let [x, _, z] = cf_gameplay::flight::layout::AVIARY.solid.bench.center;
    vec3(x, 0., z)
};
pub(super) const PRACTICE: Vec3 = vec3(0., 0., 8.5);

const NIGHT: u32 = 0x161a33;
const TIMBER: u32 = 0x422033;
const MULBERRY: u32 = 0x622a42;
const OAK: u32 = 0x995344;
const INDIGO: u32 = 0x28345c;
const JADE: u32 = 0x215c62;
const SEA: u32 = 0x4fc1b1;
const GLASS: u32 = 0x92ffed;
const GOLD: u32 = 0xeab25e;
const LEMON: u32 = 0xffdb89;
const PAPER: u32 = 0xffebbd;
const GINGER: u32 = 0xff9b43;
const POPPY: u32 = 0xf55d3c;
const CLAY: u32 = 0xb43539;
const INK: u32 = 0x10132a;

// Foreground cutaways still receive the same mist as the street behind them.
fn scenery(m: &mut Mesh, draw: impl FnOnce(&mut Mesh)) {
    let material = m.material;
    m.scenery(draw);
    m.material = material;
}

/// Bake the aviary for a run's layout. Each part that stands for a solid of
/// the court is drawn for the aviary as built and fitted onto that solid
/// as the layout places it. Returns the vertex ranges drawn for each solid.
pub(super) fn home(m: &mut Mesh, l: &Layout) -> Vec<Vec<Range<usize>>> {
    let mut fit = Fitter::new(Place::Aviary.court(), Place::Aviary.court_in(l));
    scenery(m, |m| workshop::build(m, &mut fit));
    fit.ranges
}

/// Bake the street for a run's layout, as [`home`] does the aviary.
pub(super) fn street(m: &mut Mesh, l: &Layout) -> Vec<Vec<Range<usize>>> {
    let mut fit = Fitter::new(Place::Street.court(), Place::Street.court_in(l));
    scenery(m, |m| market::build(m, &mut fit));
    fit.ranges
}

/// The mask draws attention. The trailing flock can still bend paper and silk
/// after the mask has left, even with particles disabled.
#[derive(Clone, Copy)]
pub(super) struct Visitor<'a> {
    pub(super) mask: Vec3,
    pub(super) wake: &'a Wake,
    pub(super) reply: super::scene::Reply,
}

pub(super) fn fitting(
    m: &mut Mesh,
    t: f32,
    called: f32,
    opened: bool,
    colony: Option<[Species; 3]>,
    flick: [f32; 2],
    visitor: Visitor<'_>,
) {
    let u = called.clamp(0., 1.);
    let called = u * u * (3. - 2. * u);
    scenery(m, |m| {
        people::tailor(m, t, called, visitor);
        fitting::draw(m, t, called, opened, colony, flick, visitor);
    });
}

pub(super) fn streamers(m: &mut Mesh, t: f32, wake: &Wake) {
    scenery(m, |m| {
        for side in [-1., 1.] {
            workshop::streamers(m, side, t, wake);
        }
    });
}

/// Leave the original entrance and exchange routes intact. A restored
/// visit has the same keepsakes even before the first simulation tick.
pub(super) fn homecoming(
    m: &mut Mesh,
    t: f32,
    n: &Journey,
    g: &Flight,
    p: Pose,
    visitor: Visitor<'_>,
) {
    let wake = visitor.wake;
    let earned = n.progress.outing;
    scenery(m, |m| {
        if earned.curve {
            post::draw(m, t, g, p);
            pattern::paper(m, t, earned.tight, wake);
        }
        if earned.fish {
            pattern::cord_from_the_child(m, t, wake);
        }
        if n.progress.trusted {
            fitting::cups(m, n, p, visitor.reply.cups);
        }
    });
}

// The two front dancers land on separate beats. The cue comes from the
// sleeve pointing toward the shoulder that will lead the next ceremony.
pub(super) const CHILDREN: [Vec3; 2] = [vec3(-3., 0., 17.), vec3(2.86, 0., 16.74)];

pub(super) fn children(m: &mut Mesh, t: f32, wins: u16, visitor: Visitor<'_>) {
    scenery(m, |m| {
        market::swatches(m, t, visitor.wake);
        people::children(m, t, wins, visitor);
    });
}

pub(super) fn lanterns(m: &mut Mesh, t: f32, wake: &Wake) {
    scenery(m, |m| market::lanterns(m, t, wake));
}

pub(super) fn crossing(
    m: &mut Mesh,
    t: f32,
    n: &cf_gameplay::flight::journey::Journey,
    wake: &Wake,
    mark: Waymark,
) {
    scenery(m, |m| market::crossing(m, t, n, wake, mark));
}

pub(super) fn crowd(
    m: &mut Mesh,
    t: f32,
    opened: f32,
    visitor: Visitor<'_>,
    ring: Option<(Vec3, f32)>,
    parade: Option<Parade>,
    dance: Option<&Dance>,
) {
    scenery(m, |m| {
        people::crowd(m, t, opened.clamp(0., 1.), visitor, ring, parade, dance)
    });
}

/// The row by the north arch comes forward for the last dance.
pub(super) use people::forward;

/// One of the four children of Lantern Street, wherever the square has put
/// them.
pub(super) fn troupe(
    m: &mut Mesh,
    who: usize,
    guest: &Guest,
    rehearsal: f32,
    visitor: Visitor<'_>,
) {
    scenery(m, |m| people::troupe(m, who, guest, rehearsal, visitor));
}

/// The tailor, stitching among the guests.
pub(super) fn seamstress(m: &mut Mesh, guest: &Guest, visitor: Visitor<'_>) {
    scenery(m, |m| people::seamstress(m, guest, visitor));
}
pub(super) use people::count_in;

// Thin cords, ornaments and window frames share a warm painted edge.
fn cord(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, color: u32) {
    // Open triangular sections, since the ends are tucked into a join.
    let direction = (b - a).normalize_or_zero();
    if direction == Vec3::ZERO {
        return;
    }
    let x = direction.any_orthonormal_vector() * r;
    let y = direction.cross(x) * 0.866_025_4;
    let points = [x, y - x * 0.5, -y - x * 0.5];
    for (i, p) in points.iter().enumerate() {
        let q = points[(i + 1) % 3];
        m.quad(a + *p, a + q, b + q, b + *p, color, 0.33);
    }
}

fn diamond(m: &mut Mesh, p: Vec3, size: f32, c: u32, light: f32) {
    m.oriented(
        p,
        vec3(size, size, size * 0.17),
        Quat::from_rotation_z(FRAC_PI_4),
        c,
        light,
    );
}

/// A band on the plane spanned by x and y, with a glint along its outside edge.
fn loop_band(m: &mut Mesh, p: Vec3, x: Vec3, y: Vec3, inner: f32, c: u32, light: f32) {
    let ray = |i: i32| {
        let a = TAU * i as f32 / 40.;
        x * a.cos() + y * a.sin()
    };
    for i in 0..40 {
        let a = ray(i);
        let b = ray(i + 1);
        m.quad(p + a, p + b, p + b * inner, p + a * inner, c, light);
    }
}

/// A ribbed silk lantern with a two-tone knot. The thin base ends in a tassel.
fn lamp(m: &mut Mesh, center: Vec3, radius: f32, height: f32, paper: u32) {
    hanging_lamp(m, center, radius, height, paper, None);
}

fn hanging_lamp(
    m: &mut Mesh,
    center: Vec3,
    radius: f32,
    height: f32,
    paper: u32,
    swing: Option<Quat>,
) {
    let tilt = swing.unwrap_or(Quat::IDENTITY);
    let ribs = if swing.is_some() { 6 } else { 8 };
    let y = tilt * Vec3::Y * height;
    let (x, z) = (tilt * Vec3::X * radius, tilt * Vec3::Z * radius);
    let point = |i: i32, h: f32, r: f32| {
        let a = i as f32 * TAU / ribs as f32;
        center + y * h + (x * a.cos() + z * a.sin()) * r
    };
    for j in 0..ribs {
        let ray = |h: f32, r: f32| point(j, h, r);
        let near = |h: f32, r: f32| point(j + 1, h, r);
        let tint = if j % 2 == 0 { 1.8 } else { 1.3 };
        m.quad(
            ray(-0.35, 1.),
            near(-0.35, 1.),
            near(0.35, 1.),
            ray(0.35, 1.),
            paper,
            tint,
        );
        for s in [-1., 1.] {
            m.quad(
                ray(s * 0.35, 1.),
                near(s * 0.35, 1.),
                near(s * 0.51, 0.67),
                ray(s * 0.51, 0.67),
                paper,
                1.,
            );
            m.quad(
                ray(s * 0.51, 0.67),
                near(s * 0.51, 0.67),
                near(s * 0.58, 0.68),
                ray(s * 0.58, 0.68),
                NIGHT,
                0.12,
            );
            m.tri(
                center + y * (0.58 * s),
                ray(s * 0.58, 0.68),
                near(s * 0.58, 0.68),
                GOLD,
                0.62,
            );
        }
        let dx = (near(0., 1.) - ray(0., 1.)) * 0.085;
        m.quad(
            ray(-0.35, 1.01),
            ray(-0.35, 1.01) + dx,
            ray(0.35, 1.01) + dx,
            ray(0.35, 1.01),
            OAK,
            0.42,
        );
    }
    if swing.is_some() {
        // A folded streamer catches the light from underneath the crossing.
        let top = center - y * 0.57;
        let tip = center - y * 0.99;
        for edge in [x, z] {
            let middle = top.lerp(tip, 0.34);
            m.tri(top, middle - edge * 0.21, middle + edge * 0.21, GOLD, 0.9);
            m.quad(
                middle - edge * 0.21,
                middle + edge * 0.21,
                tip + edge * 0.29,
                tip - edge * 0.29,
                CLAY,
                0.67,
            );
        }
        return;
    }
    m.tube(
        center - y * 0.57,
        center - y * 0.89,
        radius * 0.07,
        radius * 0.19,
        5,
        CLAY,
        0.6,
    );
    m.tube(
        center - y * 0.62,
        center - y * 0.69,
        radius * 0.15,
        radius * 0.13,
        5,
        GOLD,
        0.88,
    );
}

/// Home and the street frame the same northern seal. The sea-green side gate
/// is smaller and stays dark until the player can come back by water. The
/// posts stand where the layout puts the collision posts: `w` either side of
/// `base`, `h` tall.
fn gate(
    m: &mut Mesh,
    fit: &mut Fitter,
    (deck, piers): (usize, [usize; 2]),
    base: Vec3,
    (w, h): (f32, f32),
    canal: bool,
) {
    let r = if canal { 0.25 } else { 0.36 };
    let accent = if canal { JADE } else { CLAY };
    let trim = if canal { SEA } else { GOLD };
    let upper = base + Vec3::Y * h;
    let width = w * 1.25;
    m.material = Material::Timber;
    for (s, pier) in [-1., 1.].into_iter().zip(piers) {
        fit.part(m, pier, |m| {
            gate_post(m, base, (w, h), s, (r, accent, trim));
        });
        // The lamp hangs from the lintel, so it is the deck's.
        fit.part(m, deck, |m| {
            gate_lamp(m, upper + Vec3::X * (w - 0.98) * s, canal)
        });
    }
    fit.part(m, deck, |m| gate_lintel(m, upper, width, (accent, trim)));
}

/// One post of a gate on the `s` side, with its bands, cap and braces.
fn gate_post(
    m: &mut Mesh,
    base: Vec3,
    (w, h): (f32, f32),
    s: f32,
    (r, accent, trim): (f32, u32, u32),
) {
    let foot = base + Vec3::X * (s * w);
    m.tube(foot, foot + Vec3::Y * h, r, r * 0.81, 12, accent, 0.);
    for (a, b, rad, c) in [
        (0., 0.43, 1.22, INDIGO),
        (0.42, 0.55, 1.22, trim),
        (0.55, 1.15, 1.09, TIMBER),
        (1.13, 1.23, 1.02, trim),
        (h - 0.96, h - 0.82, 0.92, trim),
        (h - 0.52, h - 0.15, 1.16, NIGHT),
        (h - 0.18, h, 1.6, trim),
    ] {
        m.tube(
            foot + Vec3::Y * a,
            foot + Vec3::Y * b,
            r * rad,
            r * rad,
            10,
            c,
            0.34,
        );
    }
    m.block(
        foot + vec3(0., h - 0.17, 0.),
        vec3(1.7, 0.28, 0.84),
        TIMBER,
        0.15,
    );
    for z in [-0.22, 0.22] {
        let a = foot + vec3(0., h - 1.25, z);
        m.beam(a, a + vec3(-s * 1.15, 1.26, 0.), 0.133, accent, 0.);
    }
}

/// The lamp hung inside a gate's opening from `hanger`, on the lintel's
/// underside.
fn gate_lamp(m: &mut Mesh, hanger: Vec3, canal: bool) {
    cord(m, hanger, hanger - Vec3::Y * 1.25, 0.026, TIMBER);
    lamp(
        m,
        hanger - Vec3::Y * 1.65,
        0.41,
        1.07,
        if canal { SEA } else { GINGER },
    );
}

/// A gate's lintel, its tiled ridge, cords and diamonds, and the seal.
fn gate_lintel(m: &mut Mesh, upper: Vec3, width: f32, (accent, trim): (u32, u32)) {
    m.block(
        upper + Vec3::Y * 0.28,
        vec3(width * 2., 0.76, 1.32),
        NIGHT,
        0.04,
    );
    let edge = |i: i32| {
        let f = i as f32 / 12.;
        upper + vec3(width * f, 0.46 + 0.77 * f.powi(6), 0.)
    };
    for i in -12..12 {
        let a = edge(i);
        let b = edge(i + 1);
        for s in [-1., 1.] {
            let lip = vec3(0., -0.12, 1.1 * s);
            let ridge = Vec3::Y * 0.63;
            m.quad(a + lip, b + lip, b + ridge, a + ridge, JADE, 0.);
            cord(m, a + lip, a + ridge, 0.063, SEA);
            cord(m, a + lip, b + lip, 0.085, trim);
            let o = upper + vec3((i as f32 + 0.5) * width / 12., 0.03, 0.685 * s);
            diamond(m, o, 0.15, trim, 0.81);
        }
        cord(m, a + Vec3::Y * 0.65, b + Vec3::Y * 0.65, 0.075, accent);
    }
    let seal = upper + vec3(0., 0.25, 0.89);
    m.material = Material::Bronze;
    m.tube(
        seal - Vec3::Z * 0.15,
        seal + Vec3::Z * 0.15,
        1.,
        1.,
        24,
        accent,
        0.35,
    );
    for s in [-1., 1.] {
        let p = seal + Vec3::Z * (s * 0.155);
        loop_band(m, p, Vec3::X * 0.96, Vec3::Y * 0.96, 0.92, trim, 0.97);
        diamond(m, p, 0.57, NIGHT, 0.11);
        diamond(m, p + Vec3::Z * (s * 0.064), 0.43, trim, 0.88);
        diamond(m, p + Vec3::Z * (s * 0.12), 0.24, accent, 0.28);
        for j in 0..3 {
            let off = j as f32 * 0.224;
            let root = seal + Vec3::X * s * (0.66 + off);
            let tip = root + vec3((1.54 + off * 1.2) * s, 0.78 - off * 1.8, 0.02);
            m.tri(root, tip, root + Vec3::Y * 0.3, trim, 0.75);
        }
    }
}

/// A child's toy floats over the dye yard until the flock lifts it. The same
/// folds turn up on the parade cart after the rescue.
pub(super) fn toy(m: &mut Mesh, p: Vec3, t: f32, wake: &Wake) {
    scenery(m, |m| paper_ox(m, p, t, false, wake.pressure(p, 2.15)));
}

const PLINTH: Vec3 = vec3(-2.93, FLOAT_HEIGHT, 0.35);
const HOOF: f32 = 0.348;

/// Raised on the left house, high enough for all six hooves to clear the
/// sloping tiles. The cart origin is shared by the street and square.
pub(super) fn mascot(m: &mut Mesh, cart: Vec3, t: f32, wake: &Wake) {
    let top = cart + PLINTH;
    scenery(m, |m| {
        m.material = Material::Bronze;
        let at = |y: f32| top + Vec3::Y * y;
        m.tube(at(-0.4), at(-0.089), 0.241, 0.438, 8, CLAY, 0.43);
        m.tube(at(-0.118), at(-0.084), 0.449, 0.487, 8, GOLD, 0.68);
        m.tube(at(-0.086), at(-0.019), 0.492, 0.51, 8, JADE, 0.55);
        m.tube(at(-0.039), at(-0.017), 0.519, 0.511, 8, GOLD, 0.82);
        m.tube(at(-0.018), at(0.), 0.467, 0.463, 8, JADE, 0.36);
        paper_ox(m, at(HOOF), t, true, wake.pressure(at(HOOF), 2.15));
    });
}

fn paper_ox(m: &mut Mesh, p: Vec3, t: f32, mounted: bool, gust: f32) {
    // The same nod before and after rescue. Only the loose toy can lift.
    let bob = if mounted {
        0.
    } else {
        0.061 * (t * 3.).sin() + 0.128 * gust
    };
    let pitch = Quat::from_rotation_y(t.sin() * 0.29 + 0.486)
        * Quat::from_rotation_x(gust * 0.24)
        * Quat::from_rotation_z(0.11 * (t * 3.).sin());
    let point = |x, y, z| p + pitch * vec3(x, y, z) + Vec3::Y * bob;
    m.material = Material::Silk;
    let ridge = point(0., 0.239, 0.274);
    let tail = point(0., 0.15, -0.485);
    let brow = point(0., 0.209, 0.412);
    let nose = point(0., -0.084, 0.574);
    for s in [-1., 1.] {
        let a = point(s * 0.226, -0.016, 0.285);
        let b = point(s * 0.242, -0.039, -0.27);
        m.quad(ridge, a, b, tail, POPPY, 0.71);
        m.tri(a, b, point(0., -0.201, 0.), CLAY, 0.54);
        let cap = point(0., 0.229, -0.037);
        let fold = point(s * 0.197, 0.045, -0.056);
        m.quad(
            cap,
            point(s * 0.124, 0.139, 0.124),
            fold,
            point(s * 0.124, 0.119, -0.209),
            GOLD,
            0.75,
        );
        m.tri(
            point(s * 0.127, 0.147, 0.097),
            fold,
            point(s * 0.129, 0.129, -0.166),
            CLAY,
            0.42,
        );
        let ear = point(s * 0.319, 0.116 + 0.102 * gust, 0.356);
        m.tri(a, ear, ridge, GOLD, 0.81);
        m.tri(ridge, brow, ear, LEMON, 1.);
        m.tri(ear, brow, nose, PAPER, 0.78);
        let cheek = point(s * 0.124, -0.109, 0.471);
        m.tri(ear, cheek, nose, PAPER, 0.57);
        m.tri(ear, a, cheek, GOLD, 0.63);
        m.tri(nose, cheek, point(0., -0.147, 0.552), MULBERRY, 0.21);
        let muzzle = point(s * 0.115, -0.059, 0.607);
        m.quad(
            point(0., -0.016, 0.592),
            muzzle,
            point(s * 0.081, -0.128, 0.607),
            point(0., -0.144, 0.584),
            MULBERRY,
            0.27,
        );
        m.tri(
            point(s * 0.072, -0.057, 0.618),
            point(s * 0.029, -0.076, 0.62),
            point(s * 0.091, -0.103, 0.623),
            NIGHT,
            0.,
        );
        m.tri(
            point(0., 0.14, 0.46),
            point(s * 0.043, 0.208, 0.421),
            point(0., 0.243, 0.367),
            CLAY,
            0.71,
        );
        let eye = point(s * 0.155, 0.096, 0.475);
        m.tri(
            eye + pitch * vec3(s * 0.059, 0.051, -0.024),
            eye + pitch * vec3(-s * 0.068, 0., 0.025),
            eye - Vec3::Y * 0.051,
            NIGHT,
            0.,
        );
        let outside = point(s * 0.586, 0.21, 0.229);
        let bend = point(s * 0.458, 0.249, 0.284);
        let tip = point(s * 0.511, 0.438, 0.369);
        m.tri(ear, ridge, bend, GOLD, 0.81);
        m.tri(ear, bend, outside, GINGER, 0.9);
        m.tri(outside, bend, tip, PAPER, 1.1);
        for j in -1..=1 {
            let k = j as f32;
            let hoof = if mounted {
                let draw = Quat::from_rotation_y(0.486);
                let lift = (t * 7. + k * 1.9 + s).sin().max(0.) * 0.034;
                p + draw * vec3(s * 0.209, -HOOF + lift, 0.218 * k)
            } else {
                point(
                    s * 0.209,
                    -HOOF,
                    0.218 * k + (t * 7. + k * 1.9 + s).sin() * 0.052,
                )
            };
            m.tri(
                point(s * 0.239, -0.021, 0.2 * k - 0.068),
                point(s * 0.147, -0.064, 0.2 * k),
                hoof,
                POPPY,
                0.83,
            );
            m.tri(
                point(s * 0.239, -0.021, 0.2 * k - 0.068),
                point(s * 0.234, -0.019, 0.2 * k + 0.063),
                hoof,
                GINGER,
                0.81,
            );
        }
    }
    m.tri(
        tail,
        point(-0.087, 0.028, -0.565),
        point(
            0.125,
            -0.078 + 0.146 * (t * 5.).sin() + gust * 0.184,
            -0.796,
        ),
        GOLD,
        0.88,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn inspect(draw: impl FnOnce(&mut Mesh), limit: usize) -> Vec<[f32; 3]> {
        let mut m = Mesh::default();
        m.material = Material::Feather;
        draw(&mut m);
        let n = m.vertices.len() / 3;
        assert!(n > 0 && n <= limit, "{n} triangles out of {limit}");
        assert!(m.material == Material::Feather);
        assert!(
            m.vertices
                .iter()
                .all(|v| Vec3::from_array(v.position).is_finite())
        );
        m.vertices.iter().map(|v| v.position).collect()
    }

    #[test]
    fn static_districts_leave_the_street_and_the_gate_throats_open() {
        let home = |m: &mut Mesh| {
            home(m, &cf_gameplay::flight::layout::EMBEDDED);
        };
        let street = |m: &mut Mesh| {
            street(m, &cf_gameplay::flight::layout::EMBEDDED);
        };
        for (build, name) in [(&home as &dyn Fn(&mut Mesh), "home"), (&street, "street")] {
            let mesh = inspect(build, 65_000);
            assert!(mesh == inspect(build, 65_000));
            for [x, y, z] in mesh {
                if name == "street" && z > -23. {
                    assert!(
                        x.abs() > 8. || !(0.04..=5.).contains(&y),
                        "street lane {x} {y} {z}"
                    );
                }
                if (z + 26.).abs() < 1.0 {
                    assert!(
                        x.abs() > 3. || !(0.04..=4.).contains(&y),
                        "gate {x} {y} {z}"
                    );
                }
            }
        }
    }

    #[test]
    fn entering_the_aviary_and_earning_trust_change_the_scene() {
        let visitor = Visitor {
            mask: vec3(0., 1.5, 12.),
            wake: &Wake::default(),
            reply: Default::default(),
        };
        let draw = |called, opened, colony, flick| {
            inspect(
                |m| fitting(m, 0.7, called, opened, colony, flick, visitor),
                12_000,
            )
        };
        let first = draw(0., false, None, [0.; 2]);
        let called = draw(1., false, None, [0.; 2]);
        let empty = draw(1., true, None, [0.; 2]);
        let full = draw(1., true, Some([Species::Starling; 3]), [0.; 2]);
        assert!(first != called);
        assert!(empty != called);
        assert!(full != empty);
        for i in 0..3 {
            let mut groups = [Species::Starling; 3];
            groups[i] = Species::Beetle;
            let plates = draw(1., true, Some(groups), [0.; 2]);
            groups[i] = Species::Spider;
            let lace = draw(1., true, Some(groups), [0.; 2]);
            assert!(lace != full && plates != full && lace != plates);
        }
        for flick in [[1., 0.], [0., 1.]] {
            assert!(draw(1., true, None, flick) != empty);
        }
    }

    #[test]
    fn stray_reaches_the_moving_mask_as_the_sill_draws_up() {
        let mask = vec3(-4.23, 5.7, 4.86);
        let visitor = Visitor {
            mask,
            wake: &Wake::default(),
            reply: Default::default(),
        };
        let close = |u| {
            let mesh = inspect(|m| fitting(m, 1., u, false, None, [0.; 2], visitor), 12_000);
            mesh.into_iter()
                .any(|p| Vec3::from_array(p).distance(mask) < 0.06)
        };
        assert!(!close(0.));
        assert!(close(0.999));
        assert!(!close(1.));
    }

    #[test]
    fn paper_ox_stays_with_its_anchor_as_the_hooves_move() {
        let frame = |t| inspect(|m| toy(m, TOY, t, &Wake::default()), 64);
        let first = frame(0.);
        for t in [0.1, 1., 2., 12., 89.] {
            let folded = frame(t);
            assert!(folded != first);
            assert!(
                folded
                    .iter()
                    .all(|p| Vec3::from_array(*p).distance(TOY) < 1.)
            );
        }
    }

    #[test]
    fn mascot_stands_on_the_float_even_during_a_turn() {
        for (t, gust) in [
            (0., 0.),
            (PI / 6., 1.),
            (PI / 2., 0.45),
            (2.83, 0.),
            (11.3, 1.),
        ] {
            let cart = vec3(-1.3, 0., 5.);
            let mut m = Mesh::default();
            paper_ox(&mut m, cart + PLINTH + Vec3::Y * HOOF, t, true, gust);
            let mut planted = false;
            for v in &m.vertices {
                let p = Vec3::from_array(v.position) - cart - PLINTH;
                assert!(p.y >= -0.0001);
                if p.y < 0.0001 {
                    assert!(p.with_y(0.).length() < 0.47);
                    planted = true;
                }
            }
            assert!(planted);
            let _ = inspect(|m| mascot(m, cart, t, &Wake::default()), 256);
        }
    }

    #[test]
    fn the_front_two_garlands_frame_the_high_street_opening() {
        for t in [0., 0.5, 1.12, 1.68, 2.25] {
            let lights = inspect(|m| lanterns(m, t, &Wake::default()), 4_500);
            for [x, _, z] in lights {
                let clear = if z > 17. {
                    1.9
                } else if z > 12. {
                    2.6
                } else {
                    0.
                };
                assert!(x.abs() >= clear, "street lamp at {x}, {z}");
            }
        }
    }

    #[test]
    fn an_answered_bell_lifts_the_nearer_rows_first() {
        let visitor = Visitor {
            mask: Vec3::ZERO,
            wake: &Wake::default(),
            reply: Default::default(),
        };
        let at = vec3(-10., 2., -10.);
        let frame = |age| {
            inspect(
                |m| crowd(m, 1.73, 0., visitor, Some((at, age)), None, None),
                9_000,
            )
        };
        let waiting = frame(0.);
        let first = frame(0.235);
        assert_eq!(waiting, frame(1.62));
        assert!(
            waiting
                .iter()
                .zip(&first)
                .any(|(still, active)| still[0] < -20. && active[1] - still[1] > 0.15)
        );
        assert!(
            waiting
                .iter()
                .zip(&first)
                .all(|(still, active)| still[0] < 20. || still == active)
        );
        assert!(
            waiting
                .iter()
                .zip(frame(0.58))
                .any(|(still, active)| still[0] > 20. && active[1] - still[1] > 0.1)
        );
    }

    #[test]
    fn the_pinwheel_child_follows_the_parasol_on_the_next_beat() {
        let visitor = Visitor {
            mask: Vec3::ZERO,
            wake: &Wake::default(),
            reply: Default::default(),
        };
        // A bell equidistant from the first pair under the arch.
        let at = vec3(-1.255, 0., -28.525);
        let frame = |age| {
            inspect(
                |m| crowd(m, 1., 0., visitor, Some((at, age)), None, None),
                9_000,
            )
        };
        let idle = frame(0.);
        let rises = |age, x: f32| {
            let moved = frame(age);
            assert_eq!(idle.len(), moved.len());
            // Sample the sleeves, below the canopy that overhangs its neighbor.
            idle.iter().zip(moved).any(|(a, b)| {
                (a[0] - x).abs() < 0.45 && a[1] < 1.55 && a[2] < -27. && b[1] > a[1] + 0.055
            })
        };
        assert!(rises(0.055, -0.62));
        assert!(!rises(0.055, -1.89));
        assert!(rises(0.21, -1.89));
    }

    #[test]
    fn audience_opens_a_lane_and_the_children_change_their_gesture() {
        let visitor = Visitor {
            mask: Vec3::ZERO,
            wake: &Wake::default(),
            reply: Default::default(),
        };
        for t in [0., 0.25, 0.57, 1.35, 3.0, 400.] {
            let seen = |wins| inspect(|m| children(m, t, wins, visitor), 9_000);
            let old = seen(0);
            assert!(old != seen(1));
            assert!(old.iter().all(|v| v[2] > 12. || v[0] < -8.));
            for open in [0., 0.5, 1.] {
                let pts = inspect(|m| crowd(m, t, open, visitor, None, None, None), 9_000);
                assert!(pts.iter().all(|v| v[0].abs() >= 20. || v[2] <= -27.));
                let blocked = pts.iter().any(|v| v[0].abs() < 6.);
                if open == 0. || open == 1. {
                    assert_eq!(blocked, open == 0.);
                }
            }
        }
    }

    #[test]
    fn the_two_banks_turn_to_their_own_part_of_the_procession() {
        let visitor = Visitor {
            mask: Vec3::ZERO,
            wake: &Wake::default(),
            reply: Default::default(),
        };
        let p = Parade {
            ox: vec3(-8.5, 0., -25.),
            cart: vec3(12.75, 0., -20.25),
            yaw: 0.,
            metres: 2.,
            speed: 1.,
        };
        let frame = |p| inspect(|m| crowd(m, 1., 1., visitor, None, Some(p), None), 9_000);
        let first = frame(p);
        for (side, other) in [
            (
                -1.,
                Parade {
                    ox: p.ox + Vec3::Z * 18.,
                    ..p
                },
            ),
            (
                1.,
                Parade {
                    cart: p.cart + Vec3::X * 2.8,
                    ..p
                },
            ),
        ] {
            let moved = frame(other);
            assert_eq!(first.len(), moved.len());
            assert!(
                first
                    .iter()
                    .zip(&moved)
                    .any(|(a, b)| a[0] * side > 20.
                        && Vec3::from(*a).distance(Vec3::from(*b)) > 0.01)
            );
            assert!(
                first
                    .iter()
                    .zip(&moved)
                    .all(|(a, b)| a[0] * side >= 0. || a == b)
            );
        }
    }
}

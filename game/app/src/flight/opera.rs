//! Drowned Opera. A raised half-moon, two waiting sisters and an audience
//! of empty seats. The second half of the moon is the actual wet mirror.
mod house;
mod rain;
pub(super) use rain::finish_lamp;
mod reprise;
mod sisters;
/// Either sister outside the opera house, for the last dance.
pub(super) use sisters::guest as sister;
mod stage;
mod wings;
use super::{court::Fitter, districts::Motion, guidance::Waymark, ink::Material, mesh::Mesh};
use cf_gameplay::flight::{
    DT, Flight, Pose,
    journey::{Chapter, Hall, Journey, Place},
    layout::Layout,
};
use glam::{Quat, Vec3, vec3};
use std::{
    f32::consts::{PI, TAU},
    ops::Range,
};

/// Where each solid stands in the hall's court, in the solver's order
/// (`journey::opera::court_in`). A test checks each against the court.
mod piece {
    pub const BACK_WALL: usize = 0;
    pub const FRONT_WALL: usize = 1;
    pub const FLIES: usize = 3;
    pub const DOOR_STEP: usize = 4;
    /// Each side lists its side wall, two galleries, proscenium, five
    /// columns and the sister's seat.
    const fn side(s: f32) -> usize {
        if s < 0. { 5 } else { 15 }
    }
    pub const fn side_wall(s: f32) -> usize {
        side(s)
    }
    pub const fn low_gallery(s: f32) -> usize {
        side(s) + 1
    }
    pub const fn high_gallery(s: f32) -> usize {
        side(s) + 2
    }
    pub const fn proscenium(s: f32) -> usize {
        side(s) + 3
    }
    pub const fn seat(s: f32) -> usize {
        side(s) + 9
    }
    pub const CASE_LID: usize = 26;
    /// The case post at the `x`-th x and `z`-th z of `case_posts`.
    pub const fn case_post(x: usize, z: usize) -> usize {
        27 + 2 * x + z
    }
}

const INK: u32 = 0x151326;
const WOOD: u32 = 0x472333;
const MULBERRY: u32 = 0x8b1a39;
const BRASS: u32 = 0xd5884d;
const HONEY: u32 = 0xffc276;
const MINT: u32 = 0x78ffdf;
const WATER: f32 = 0.019;

fn ease(u: f32) -> f32 {
    let u = u.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn stripe(m: &mut Mesh, a: Vec3, b: Vec3, width: Vec3, color: u32, glow: f32) {
    m.quad(a - width, b - width, b + width, a + width, color, glow);
}

fn pendant(m: &mut Mesh, center: Vec3, r: f32, light: u32) {
    m.material = Material::Silk;
    let up = Vec3::Y * r;
    m.oval(center, vec3(0.88, 1., 0.88) * r, 8, 5, light, 1.31);
    for s in [-1., 1.] {
        let lip = center + up * s * 0.94;
        m.tube(
            lip - up * 0.14,
            lip + up * 0.14,
            r * 0.57,
            r * 0.57,
            6,
            WOOD,
            0.49,
        );
    }
    m.tube(
        center - up,
        center - up * 1.89,
        r * 0.076,
        r * 0.161,
        5,
        BRASS,
        0.74,
    );
}

fn ripple(m: &mut Mesh, center: Vec3, r: f32, width: f32, color: u32) {
    let p = center.with_y(WATER + 0.02);
    m.material = Material::Rain;
    let dir = |i: i32| {
        let a = i as f32 * TAU / 28.;
        vec3(a.cos(), 0., a.sin())
    };
    for i in 0..28 {
        let a = dir(i);
        let b = dir(i + 1);
        if i % 7 > 0 {
            m.quad(
                p + a * r,
                p + b * r,
                p + b * (r + width),
                p + a * (r + width),
                color,
                1.37,
            );
        }
    }
}

#[cfg(test)]
pub(super) fn bake(m: &mut Mesh) {
    bake_in(m, &cf_gameplay::flight::layout::EMBEDDED);
}

/// Bake the hall for a run's layout. Each part that stands for a solid of
/// the court is drawn for the hall as built and fitted onto that solid as
/// the layout places it. Returns the vertex ranges drawn for each solid.
pub(super) fn bake_in(m: &mut Mesh, l: &Layout) -> Vec<Vec<Range<usize>>> {
    let mut fit = Fitter::new(Place::Opera.court(), Place::Opera.court_in(l));
    let old = m.material;
    m.scenery(|m| {
        house::build(m, &mut fit);
        wings::build(m, &mut fit);
        stage::build(m, &mut fit);
    });
    m.material = old;
    fit.ranges
}

fn scene_time(n: &Journey, g: &Flight, p: Pose) -> f32 {
    (n.age - (g.pose.time - p.time).clamp(0., DT)).max(0.)
}
#[cfg(feature = "dev-viewer")]
pub(super) fn boat_position(n: &Journey, g: &Flight, p: Pose) -> Vec3 {
    let t = scene_time(n, g, p);
    rain::channel(reprise::performance(n, t).map_or(0., |(_, u)| u))
}
pub(super) fn moving(
    m: &mut Mesh,
    n: &Journey,
    g: &Flight,
    p: Pose,
    motion: Motion,
    mark: Waymark,
) {
    let t = scene_time(n, g, p);
    let old = m.material;
    let quiet = motion != Motion::Full;
    m.scenery(|m| {
        if n.progress.outing.chapter == Chapter::Home {
            reprise::draw(m, n, g, p, t, motion, mark);
        }
        stage::perform(m, n, t, quiet, mark.timed(t).stilled(quiet));
        wings::draw(m, n, t);
        sisters::draw(m, n, t, p.center(), motion == Motion::Reduced);
    });
    m.material = old;
}

#[cfg(test)]
mod tests;

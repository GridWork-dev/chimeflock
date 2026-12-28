//! A paper ticket, a snagged sun and the shutter under the bridge. Keep
//! the ferry's square lamp legible beside the weaver's round one, even
//! with every optional spark and the route marks switched off.
use super::{guidance::Waymark, ink::Material, mesh::Mesh};
use cf_gameplay::flight::{
    Flight, Pose,
    journey::{
        Chapter, DOCK, FERRY, Journey, LANDING, Lead,
        waters::{BALCONY, BREACH, CROWN, EDGE, FAR_BANK, FISH, LOOM, LOWER, PAPER, Roof, SIGN},
    },
};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod actors;
/// The two people met on the water, for the last dance.
pub(super) use actors::{boatman, fish_flyer};
mod eaves;
mod loom;
mod quay;
mod score;

const INK: u32 = 0x11162e;
const NIGHT: u32 = 0x232445;
const MULBERRY: u32 = 0x572040;
const OAK: u32 = 0x864031;
const RED: u32 = 0xd63437;
const FLAME: u32 = 0xff653e;
const OCHRE: u32 = 0xd78533;
const YELLOW: u32 = 0xffc555;
const HONEY: u32 = 0xffdf8a;
const IVORY: u32 = 0xfff1d4;
const DEEP: u32 = 0x123c57;
const TEAL: u32 = 0x148787;
const MINT: u32 = 0x85ffda;
const LILAC: u32 = 0xd197ff;

pub(super) fn moving(
    m: &mut Mesh,
    n: &Journey,
    g: &Flight,
    p: Pose,
    quiet: bool,
    tug: f32,
    mark: Waymark,
) {
    let material = m.material;
    let mark = mark.timed(p.time).stilled(quiet);
    m.scenery(|m| {
        quay::crossing(m, n, p, quiet);
        actors::child(m, n, p, quiet, tug);
        score::shutter(m, n, p);
        eaves::route(m, n, p, quiet);
        eaves::marks(m, n, p, mark);
        loom::fold(m, n, p, quiet, mark);
        loom::aim(m, n, g, mark);
    });
    m.material = material;
}

fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

// Three-sided, open ends. These lengths are tied off inside another
// surface or another segment of the same cord.
fn cord(m: &mut Mesh, a: Vec3, b: Vec3, width: f32, color: u32, glow: f32) {
    let Some(axis) = (b - a).try_normalize() else {
        return;
    };
    let x = axis.any_orthonormal_vector() * width;
    let y = axis.cross(x) * 0.866_025_4;
    let strip = [x, y - x * 0.5, -y - x * 0.5, x];
    for edge in strip.windows(2) {
        let (l, r) = (edge[0], edge[1]);
        m.quad(a + l, a + r, b + r, b + l, color, glow);
    }
}

fn diamond(m: &mut Mesh, at: Vec3, x: Vec3, y: Vec3, color: u32, glow: f32) {
    m.quad(at - x, at + y, at + x, at - y, color, glow);
}

// The same bitten moon is punched into both tickets, the ferry lantern
// and the prow at the other end of the crossing.
fn moon(m: &mut Mesh, at: Vec3, x: Vec3, y: Vec3, color: u32, glow: f32) {
    let arc = |i: usize| {
        let u = i as f32 / 12.;
        let (s, c) = (PI * u).sin_cos();
        let edge = at + x * c - y * s;
        (edge, at + x * c - y * (s * 0.45))
    };
    for i in 0..12 {
        let (a, b) = arc(i);
        let (c, d) = arc(i + 1);
        m.quad(a, b, d, c, color, glow);
    }
    diamond(m, at + y * 0.27, x * 0.19, y * 0.35, color, glow);
}

fn ripples(m: &mut Mesh, center: Vec3, radius: f32, color: u32, glow: f32) {
    m.material = Material::Silk;
    let at = center.with_y(0.056);
    let ray = |i: usize| {
        let (s, c) = (TAU * i as f32 / 28.).sin_cos();
        vec3(s, 0., c) * radius
    };
    for i in 0..28 {
        if i % 7 == 0 {
            continue;
        }
        let (a, b) = (ray(i), ray(i + 1));
        m.quad(at + a, at + b, at + b * 0.92, at + a * 0.92, color, glow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::journey::{CarpReel, Progress};

    #[test]
    fn roof_flecks_follow_the_route_marks_and_leave_with_guidance_off() {
        let (n, _) = CarpReel::start();
        let (mut n, g) = Journey::resume(Progress {
            finished: true,
            ..n.progress
        });
        n.waters.roof = Roof::Sign(20);
        let p = Pose {
            time: 1.2,
            ..g.pose
        };
        let mint = |help: f32| {
            use crate::flight::guidance::Level;
            let level = if help > 0. { Level::Full } else { Level::Off };
            let mut m = Mesh::moving();
            moving(
                &mut m,
                &n,
                &g,
                p,
                false,
                0.,
                Waymark::new(level, false, 0.).at_route(help),
            );
            m.vertices.len()
        };
        assert!(mint(1.) > mint(0.));
        assert_eq!(mint(0.36), mint(1.));
    }

    #[test]
    fn roof_marks_lead_the_pass_and_only_an_earned_balcony_stays_at_off() {
        use crate::flight::guidance::Level;
        let (n, _) = CarpReel::start();
        let (mut n, g) = Journey::resume(Progress {
            finished: true,
            ..n.progress
        });
        n.progress.outing.pin = Lead::Roof;
        n.waters.roof = Roof::Tiles(12);
        let p = Pose {
            feet: CROWN,
            ..g.pose
        };
        let count = |n: &Journey, level| {
            let mut m = Mesh::default();
            eaves::marks(&mut m, n, p, Waymark::new(level, false, 1.2));
            m.vertices.len()
        };
        assert!(count(&n, Level::Light) > 0);
        assert_eq!(count(&n, Level::Off), 0);
        // A balcony already earned keeps its plain tiles as a record.
        n.progress.outing.roof = true;
        assert!(count(&n, Level::Off) > 0);
        assert!(count(&n, Level::Off) < count(&n, Level::Light));
    }

    #[test]
    fn canal_cast_is_finite_and_stays_in_the_moving_budget() {
        let (n, _) = CarpReel::start();
        let (mut n, g) = Journey::resume(Progress {
            finished: true,
            ..n.progress
        });
        let mut m = Mesh::moving();
        for quiet in [true, false] {
            for (i, t) in [0., 0.67, 1.21, 1.79, 2.03, 4.].into_iter().enumerate() {
                let p = Pose { time: t, ..g.pose };
                n.progress.outing.chapter = Chapter::ALL[i];
                n.progress.outing.fish = i > 3;
                n.waters.chase = (i != 5).then_some(t);
                n.waters.writing = (i > 0).then_some(t);
                n.progress.outing.song = i > 0;
                n.progress.outing.roof = i > 2;
                n.progress.outing.weaver = i > 2;
                n.waters.release = (i > 2).then_some(t - 1.75);
                n.waters.roof = [
                    Roof::Idle,
                    Roof::Edge(60),
                    Roof::Sign(20),
                    Roof::Tiles(12),
                    Roof::Missed(0),
                    Roof::Return(35),
                ][i];
                m.vertices.clear();
                moving(&mut m, &n, &g, p, quiet, 0., Waymark::default());
                let count = m.vertices.len() / 3;
                assert!(
                    (1000..=9000).contains(&count),
                    "{count} moving triangles at {t} quiet={quiet}"
                );
                assert!(
                    m.vertices
                        .iter()
                        .all(|v| Vec3::from_array(v.position).is_finite())
                );
                assert!(m.material == Material::Timber);
            }
        }
    }
}

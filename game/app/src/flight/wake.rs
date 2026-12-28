//! The flock writes short strokes along the path it actually took. Contact and
//! release marks stay where they happened, even if the Saint banks or runs on.
use super::{camera::View, ink::Material, mesh::Mesh};
use cf_gameplay::flight::{DT, Events, Flight, Impulse, Pose};
use glam::Vec3;
use std::f32::consts::TAU;

// Keep a spare endpoint for each end of the interpolated stroke.
const STROKE_TICKS: usize = 9;
#[cfg(feature = "dev-viewer")]
const DIVE_TICKS: usize = 30;
const INK: u32 = 0x1b2643;
const GILT: u32 = 0xffcc72;
const WATER: u32 = 0x82bfce;
// The same cool, honey and peach edges as the three groups in the scene.
const EDGES: [u32; 3] = [0xafd7ed, GILT, 0xffa482];

#[derive(Clone, Copy, Debug, Default)]
struct Sample {
    points: [Vec3; 3],
    out: [bool; 3],
    weight: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
enum Mark {
    Split(Vec3),
    Step,
    Light,
    Full,
}

#[derive(Clone, Copy, Debug)]
struct Burst {
    at: Vec3,
    born: f32,
    forward: Vec3,
    strength: f32,
    mark: Mark,
}

// Sample the wake at 30 Hz for half a second. This lasts beyond the
// short feather strokes, so a group can lift cloth after the mask turns.
#[derive(Clone, Copy, Debug)]
struct Gust {
    born: f32,
    mask: Vec3,
    feet: Vec3,
    speed: f32,
    free: [Option<Vec3>; 3],
    ripple: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Wake {
    pub(super) stance: super::dancer::Stance,
    pub(super) imprints: super::scene::Imprints,
    gusts: [Option<Gust>; 15],
    cadence: u8,
    path: [Sample; STROKE_TICKS + 2],
    #[cfg(feature = "dev-viewer")]
    dives: [[Option<(Vec3, Vec3)>; 3]; DIVE_TICKS],
    bursts: [Option<Burst>; 4],
    pub(super) recalling: bool,
    pub(super) stitched: [Option<f32>; 3],
    // Ending thrust does not cut off an already animated wing stroke.
    stroke: Option<(Impulse, f32)>,
    time: f32,
}

impl Wake {
    /// Local deflection in the range 0..1. Take the strongest pass, avoiding
    /// both overbright overlaps and jumps when groups arrive together.
    pub(super) fn pressure(&self, at: Vec3, reach: f32) -> f32 {
        let falloff = |point: Vec3| {
            (1. - point.distance_squared(at) / (reach * reach))
                .max(0.)
                .powi(2)
        };
        let mut push = 0_f32;
        for g in self.gusts.iter().flatten() {
            let age = (self.time - g.born).max(0.);
            let attack = (age * 18.).min(1.);
            let decay = (age * 2.).min(1.);
            let weight = attack * (1. - decay * decay * (3. - 2. * decay));
            if weight > push {
                let force = (0.34 + g.speed * 0.05).min(1.);
                push = push.max(falloff(g.mask) * weight * force);
                for &group in g.free.iter().flatten() {
                    push = push.max(falloff(group) * weight * 0.78);
                }
            }
        }
        push
    }

    /// Low flight writes expanding arcs on water, including the approach to
    /// an early landing. Grounded footfalls already have individual splashes.
    pub(super) fn skims(&self) -> impl Iterator<Item = (Vec3, f32, f32)> {
        self.gusts.iter().flatten().filter_map(|g| {
            let age = (self.time - g.born) * 2.;
            let weight = (1. - g.feet.y / 1.8) * (g.speed / 16.).min(1.);
            (g.ripple && weight > 0.02 && (0. ..1.).contains(&age)).then_some((g.feet, age, weight))
        })
    }

    /// A ripple is planted once under the sole. The next steering input
    /// must not drag the reflection along with the runner.
    pub(super) fn puddles(&self, time: f32) -> [[f32; 4]; 3] {
        let mut out = [[0.; 4]; 3];
        let mut slots = out.iter_mut();
        for b in self.bursts.iter().flatten() {
            let age = (time - b.born).max(0.);
            if age >= 0.59 || matches!(b.mark, Mark::Split(_)) {
                continue;
            }
            let force = match b.mark {
                Mark::Step => 0.32 * b.strength,
                Mark::Light => 0.32 + 0.36 * b.strength,
                _ => 0.48 + 0.52 * b.strength,
            };
            let Some(v) = slots.next() else {
                break;
            };
            *v = [b.at.x, b.at.z, age, force];
        }
        out
    }
    pub(super) fn observe(&mut self, game: &Flight, e: Events) {
        #[cfg(feature = "dev-viewer")]
        if game.bats().contains(&true) {
            if e.split {
                self.dives.fill([None; 3]);
            }
            self.dives.rotate_right(1);
            let last = self.path[0].points;
            self.dives[0] = std::array::from_fn(|i| {
                (game.bats()[i] && game.homing(i)).then_some((last[i], game.pose.flock[i]))
            });
        }
        self.step(game.pose, e);
        if let Some((impulse, 0.)) = game.pulse() {
            self.stroke = Some((impulse, game.pose.time));
        } else if e.split || self.stroke(game.pose.time - DT).is_none() {
            self.stroke = None;
        }
    }

    pub(super) fn stroke(&self, time: f32) -> Option<(Impulse, f32)> {
        let (impulse, birth) = self.stroke?;
        let age = (time - birth).max(0.);
        (impulse.progress(age) < 1.).then_some((impulse, age))
    }

    pub(super) fn step(&mut self, p: Pose, e: Events) {
        self.stance.observe(p, e);
        self.time = p.time;
        if self.cadence.is_multiple_of(4) {
            self.gusts.rotate_right(1);
            self.gusts[0] = Some(Gust {
                born: p.time,
                mask: p.center(),
                feet: p.feet,
                speed: p.velocity.length(),
                free: std::array::from_fn(|i| (!p.home[i]).then_some(p.flock[i])),
                ripple: self.cadence == 0 && p.scatter > 0.05,
            });
        }
        self.cadence = (self.cadence + 1) % 12;
        if e.split {
            self.path.fill(Sample::default());
            self.recalling = false;
            self.stitched.fill(None);
            self.emit(p, p.feet + Vec3::Y * 0.72, Mark::Split(p.velocity), 1.);
        }
        if e.recall {
            self.recalling = true;
        }
        let last = self.path[0];
        for (row, at) in self.stitched.iter_mut().enumerate() {
            if last.out[row] && p.home[row] {
                *at = Some(p.time);
            }
        }
        self.path.rotate_right(1);
        self.path[0] = Sample {
            points: p.flock,
            out: p.home.map(|home| !home),
            weight: std::array::from_fn(|i| {
                let travel = p.flock[i] - last.points[i];
                if self.recalling && travel.dot(p.center() - last.points[i]) > 0. {
                    1.
                } else {
                    // A bank briefly catches light. Let straight flight go quiet.
                    (travel.length() / (16. * DT)).min(1.) * (0.13 + 0.38 * p.bank.abs())
                }
            }),
        };

        // Only the street reflects. A flat splash would hang in air at a stair edge.
        if p.feet.y.abs() > 0.001 || (!e.step && e.impact <= 0.) {
            return;
        }
        // Right strikes at stride zero and left at PI, as in the dancer rig.
        // A running landing is already the first stride. Center a still one.
        let run = (p.horizontal_speed() / 7.2).min(1.);
        let at = if e.impact > 0. && p.gait_speed < 0.1 {
            p.feet
        } else {
            super::dancer::footfall(p)
        };
        if e.impact > 0. {
            let mark = if p.home == [true; 3] {
                Mark::Full
            } else {
                Mark::Light
            };
            self.emit(p, at, mark, e.impact);
        } else {
            self.emit(p, at, Mark::Step, run);
        }
    }

    fn emit(&mut self, p: Pose, at: Vec3, mark: Mark, strength: f32) {
        self.bursts.rotate_right(1);
        self.bursts[0] = Some(Burst {
            at,
            born: p.time,
            forward: p.forward(),
            strength,
            mark,
        });
    }

    // Actual dive segments outlive the last arrival. The newest endpoint
    // follows the displayed pose, never the next simulation step.
    #[cfg(feature = "dev-viewer")]
    pub(super) fn dive_strokes(&self, p: Pose) -> impl Iterator<Item = (Vec3, Vec3, f32, f32)> {
        let lag = ((self.time - p.time) / DT).clamp(0., 1.);
        self.dives.iter().enumerate().flat_map(move |(i, groups)| {
            groups.iter().enumerate().filter_map(move |(group, &pair)| {
                let (a, b) = pair?;
                // Bring each end to a point over the first and last few
                // samples. The tail recedes as the oldest samples expire.
                let width = |j: usize| {
                    let tail = self.dives[j..]
                        .iter()
                        .take(5)
                        .take_while(|s| s[group].is_some())
                        .count();
                    let nose = self.dives[..j]
                        .iter()
                        .rev()
                        .take(3)
                        .take_while(|s| s[group].is_some())
                        .count();
                    let fade = 1. - j as f32 / DIVE_TICKS as f32;
                    fade * (tail as f32 / 5.).min(nose as f32 / 3.)
                };
                Some((
                    a,
                    if i == 0 { b.lerp(a, lag) } else { b },
                    width(i + 1),
                    width(i),
                ))
            })
        })
    }

    pub(super) fn draw(&self, m: &mut Mesh, p: Pose, view: View) {
        let old = m.material;
        m.material = Material::Feather;
        let mask = p.center() + Vec3::Y * (0.4 * (1. - p.scatter));
        let sight = (mask - view.eye).normalize_or_zero();
        let clearance = 0.27 / mask.distance(view.eye).max(0.1);
        // Leave the mask clear even when a banking group crosses in front.
        let visible = |point: Vec3| {
            let ray = point - view.eye;
            let depth = ray.dot(sight);
            let gap = ray.cross(sight).length() - clearance * depth;
            ((depth - 0.9) * 0.52).min(gap * 4.).clamp(0., 1.)
        };
        let lag = ((self.time - p.time) / DT).clamp(0., 1.);
        for (group, edge) in EDGES.into_iter().enumerate() {
            let mut a = p.flock[group];
            let mut start = Vec3::ZERO;
            for (i, pair) in self.path.windows(2).enumerate() {
                let b = pair[1].points[group];
                if pair[1].out[group] {
                    let weight = pair[0].weight[group];
                    // Taper to points at both ends so an interpolated segment
                    // of zero length agrees with the previous tick's tip.
                    let ticks = i as f32 + 1. - lag;
                    let age = (ticks / STROKE_TICKS as f32).min(1.);
                    let taper = ticks.min(1.) * (1. - age).powi(2);
                    let stroke = (b - a).cross(sight).normalize_or_zero() * (0.027 * weight);
                    let mut end = stroke * (taper * visible(b));
                    if start.dot(end) < 0. {
                        end = -end;
                    }
                    let glow = 0.18 + 0.92 * weight * taper;
                    m.quad(a - start, a, b, b - end, INK, 0.);
                    m.quad(a, a + start, b + end, b, edge, glow);
                    start = end;
                }
                a = b;
            }
        }
        for burst in self.bursts.iter().flatten() {
            let age = p.time - burst.born;
            if !(0.0..0.6).contains(&age) {
                continue;
            }
            match burst.mark {
                Mark::Split(velocity) => burst.feathers(m, age, velocity, visible),
                _ => burst.splash(m, age, sight, visible),
            }
        }
        m.material = old;
    }
}

impl Burst {
    fn feathers(&self, m: &mut Mesh, t: f32, velocity: Vec3, visible: impl Fn(Vec3) -> f32) {
        let side = self.forward.cross(Vec3::Y);
        // Release the skirt in alternating low curls. Drag quickly bleeds off
        // the launch velocity and the little folded tips turn over in the air.
        let travel = t / (1. + 4. * t);
        for i in 0..12 {
            let phase = i as f32 * 2.4;
            let outward = side * if i % 2 == 0 { 1. } else { -1. };
            let curl = phase + t * 13.;
            let age = t / (0.37 + 0.08 * phase.cos());
            let pos = self.at
                + velocity * (0.32 * travel)
                + outward * (0.13 + (3.7 + phase.cos() * 1.8) * travel)
                - self.forward * (0.18 * phase.sin() + t * 0.6)
                + Vec3::Y * (0.22 * phase.cos() + t * (0.85 + phase.sin() - 4.2 * t));
            let size = (1. - age) * visible(pos);
            if size <= 0. {
                continue;
            }
            let axis = (outward * curl.cos() + Vec3::Y * curl.sin() - self.forward * 0.45) * size;
            let wing = (Vec3::Y * curl.cos() - outward * curl.sin()) * (0.035 * size);
            let base = pos - axis * 0.09;
            let tip = pos + axis * 0.13;
            let ridge = pos + self.forward * (0.022 * size);
            m.tri(base, pos - wing, ridge, INK, 0.);
            m.tri(base, ridge, pos + wing, 0x415577, 0.15);
            m.tri(pos - wing, tip, ridge, 0x243250, 0.12);
            m.tri(
                ridge,
                tip,
                pos + wing,
                if i % 3 == 0 { GILT } else { 0x7892af },
                0.8 * size,
            );
        }
    }

    fn splash(&self, m: &mut Mesh, t: f32, sight: Vec3, visible: impl Fn(Vec3) -> f32) {
        let side = self.forward.cross(Vec3::Y);
        let (waves, drops, scale) = match self.mark {
            Mark::Full => (3, 19, 1.),
            Mark::Light => (1, 10, 0.58),
            Mark::Step => (0, 7, 0.53),
            Mark::Split(_) => return,
        };
        let power = scale * (0.72 + 0.28 * self.strength);
        for i in 0..waves {
            let age = (t - i as f32 * 0.064) / 0.45;
            if !(0.0..1.).contains(&age) {
                continue;
            }
            let radius = power * (0.13 + 1.42 * age * (1.65 - 0.65 * age));
            let center = self.at + Vec3::Y * 0.016;
            let color = if i == 1 { GILT } else { WATER };
            // Broken, tapering arcs leave the reflected street between them.
            let arc = |j: usize| {
                let angle = TAU * j as f32 / 48.;
                let dir = side * angle.cos() + self.forward * angle.sin();
                let skip = (angle * 5. + 1.4 * i as f32).sin();
                let crest = center + dir * radius;
                let width = 0.026 * power * (1. - age) * (0.54 + skip).max(0.) * visible(crest);
                (crest - dir * width, crest + dir * width)
            };
            let mut a = arc(0);
            for j in 1..=48 {
                let b = arc(j % 48);
                m.quad(a.0, a.1, b.1, b.0, color, (1. - age) * 0.85);
                a = b;
            }
        }
        for i in 0..drops {
            let phase = i as f32 * 2.4;
            let hang = (0.29 + 0.12 * phase.sin()) * power.sqrt();
            if t >= hang {
                continue;
            }
            let spray = if waves == 0 {
                side * (phase.cos() * 1.65) + self.forward * (phase.sin() - 1.45)
            } else {
                side * phase.cos() + self.forward * phase.sin()
            };
            let v = spray * ((2.5 + (phase * 1.7).cos()) * power);
            let pos = self.at + v * t + Vec3::Y * (0.026 + 4.9 * t * (hang - t));
            let size = (1. - (t / hang).powi(2)) * power.sqrt() * visible(pos);
            let axis = (v + Vec3::Y * (4.9 * (hang - 2. * t))).normalize_or_zero();
            let across = axis.cross(sight).normalize_or_zero() * (0.026 * size);
            m.tri(
                pos - across,
                pos + across,
                pos + axis * (0.035 * size),
                0xc6eeff,
                size,
            );
            m.tri(
                pos + across,
                pos - across,
                pos - axis * (0.078 * size),
                WATER,
                size * 0.4,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn draw(wake: &Wake, p: Pose) -> Mesh {
        let mut m = Mesh::default();
        let aim = p.center();
        wake.draw(
            &mut m,
            p,
            View {
                eye: aim + vec3(0., 1., 6.),
                aim,
                fov: 1.,
                aspect: 1.6,
            },
        );
        m
    }

    #[test]
    fn a_late_wing_catches_the_dye_even_after_the_mask_turns_away() {
        let cloth = Vec3::new(-8.5, 1.45, -12.);
        let mut wake = Wake::default();
        let mut p = Pose {
            feet: cloth + Vec3::X * 6.,
            home: [true, true, false],
            ..Pose::default()
        };
        let mut peak = 0_f32;
        for tick in 0..90 {
            p.time = tick as f32 * DT;
            p.flock[2] = cloth - Vec3::Z * (tick as f32 * 0.2);
            p.home[2] = tick > 7;
            wake.step(p, Events::default());
            let push = wake.pressure(cloth, 2.);
            peak = peak.max(push);
            assert!((0. ..=1.).contains(&push));
            assert_eq!(wake.pressure(cloth + Vec3::Y * 5., 2.), 0.);
            if tick == 18 {
                assert!(push > 0.25, "no trailing movement at the hem: {push}");
            }
        }
        assert!(peak > 0.5);
        assert_eq!(wake.pressure(cloth, 2.), 0.);
    }

    #[test]
    fn recall_follows_the_old_corner_and_stops_at_home() {
        let mut wake = Wake::default();
        let mut p = Pose {
            home: [false, true, true],
            ..Pose::default()
        };
        let corner = p.center() + Vec3::X;
        // Fill the history on the horizontal leg before the last vertical step.
        for tick in 1..=15 {
            p.time = tick as f32 * DT;
            p.flock[0] = if tick == 15 {
                corner + Vec3::Y * 0.25
            } else {
                corner + Vec3::X * (0.16 * (14 - tick) as f32)
            };
            wake.step(
                p,
                Events {
                    recall: tick == 1,
                    ..Events::default()
                },
            );
        }
        let m = draw(&wake, p);
        assert!(m.vertices.iter().any(|v| v.position == corner.to_array()));
        // The endpoint of a tick and the start of the next show the same stroke.
        let frozen = p;
        p.time += DT;
        p.flock[0] += Vec3::Y * 0.2;
        wake.step(p, Events::default());
        let stationary = draw(&wake, frozen);
        assert_eq!(m.vertices.len(), stationary.vertices.len());
        for (a, b) in m.vertices.iter().zip(&stationary.vertices) {
            assert!(Vec3::from(a.position).distance(Vec3::from(b.position)) < 0.0001);
        }
        p.home = [true; 3];
        for _ in 0..30 {
            p.time += DT;
            p.feet.z -= 0.08;
            p.flock = [p.center(); 3];
            wake.step(p, Events::default());
        }
        assert!(draw(&wake, p).vertices.is_empty());
    }

    #[test]
    fn full_touchdown_leaves_a_wider_mark_at_the_actual_wet_contact() {
        let spread = |full: bool, height: f32| {
            let mut wake = Wake::default();
            let mut p = Pose {
                home: [true, true, full],
                velocity: Vec3::NEG_Z * 8.9,
                gait_speed: 8.9,
                ..Pose::default()
            };
            p.feet.y = height;
            let at = p.feet + vec3(0.095, 0., -0.34);
            wake.step(
                p,
                Events {
                    impact: 0.8,
                    ..Events::default()
                },
            );
            assert!(
                draw(&wake, p)
                    .vertices
                    .iter()
                    .all(|v| Vec3::from(v.position).distance(at) < 0.2)
            );
            // Stop feeding effects and run away. Late arrivals cannot upgrade a light landing.
            p.home = [true; 3];
            p.time += 0.16;
            p.feet.x += 2.5;
            let m = draw(&wake, p);
            m.vertices
                .iter()
                .map(|v| Vec3::from(v.position).distance(at))
                .fold(0., f32::max)
        };
        let light = spread(false, 0.);
        let full = spread(true, 0.);
        assert!(
            light > 0.18 && full > light * 1.25 && full < 1.8,
            "{light} {full}"
        );
        assert_eq!(spread(true, 4.95), 0.);
    }

    #[test]
    fn splash_thins_out_before_the_near_plane_on_a_short_boom() {
        let mut wake = Wake::default();
        let mut p = Pose::default();
        wake.step(
            p,
            Events {
                impact: 1.,
                ..Events::default()
            },
        );
        p.time += 0.33;
        let eye = p.feet + vec3(0., 1.3, 1.6);
        let mut m = Mesh::default();
        wake.draw(
            &mut m,
            p,
            View {
                eye,
                aim: p.center(),
                fov: 1.,
                aspect: 1.6,
            },
        );
        assert!(!m.vertices.is_empty());
        assert!(m.vertices.iter().all(|v| v.position[2] < eye.z - 0.4));
    }

    #[test]
    fn overlapping_bursts_are_bounded_repeatable_and_expire_offscreen() {
        let mut wake = Wake::default();
        let mut p = Pose {
            velocity: Vec3::NEG_Z * 13.,
            ..Pose::default()
        };
        let mut peak = 0;
        for tick in 0..180 {
            let mut e = Events::default();
            match tick % 3 {
                0 => e.split = true,
                1 => e.step = true,
                _ => e.impact = 1.,
            }
            p.time += DT;
            wake.step(p, e);
            let m = draw(&wake, p);
            peak = peak.max(m.vertices.len() / 3);
            assert!(
                m.vertices
                    .iter()
                    .all(|v| Vec3::from(v.position).is_finite())
            );
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(&m.vertices),
                bytemuck::cast_slice::<_, u8>(&draw(&wake, p).vertices)
            );
        }
        assert!(peak > 0 && peak < 3000, "{peak}");
        for _ in 0..120 {
            p.time += DT;
            wake.step(p, Events::default());
        }
        assert!(draw(&wake, p).vertices.is_empty());
    }
}

//! World-space rain, with a tapered cut for each streak and a short
//! rebound off the first solid it meets. All phases come from the pose,
//! so a frozen frame, stepped study and replay use the same drops.
use super::{Material, Mesh, Pose, Vec3, View, World, vec3};
use cf_runtime::scatter::scatter;

fn seed(i: u32) -> f32 {
    (scatter(i) >> 8) as f32 / 16_777_216.
}

// Keep the wet streaks at the sides of the shot. Taper them before
// reaching the camera, the aiming mark or the silhouette of the mask.
struct Lens {
    eye: Vec3,
    axis: Vec3,
    right: Vec3,
    half: f32,
    mask: Vec3,
    range: f32,
}

impl Lens {
    fn new(view: View, mask: Vec3) -> Self {
        let axis = (view.aim - view.eye).normalize_or(Vec3::NEG_Z);
        Self {
            eye: view.eye,
            axis,
            right: axis.cross(Vec3::Y).normalize_or(Vec3::X),
            half: (view.fov * 0.5).tan() * view.aspect,
            mask: (mask - view.eye).normalize_or(axis),
            range: mask.distance(view.eye).max(0.5),
        }
    }
    fn weight(&self, at: Vec3) -> f32 {
        let ray = at - self.eye;
        let depth = ray.dot(self.axis);
        // The mirror uses the same mesh. Check its horizontal extent too.
        let far = depth.max(depth - 2. * at.y * self.axis.y);
        if ray.dot(self.right).abs() > far * self.half + 1.5 {
            return 0.;
        }
        let range = ray.length();
        let aim = ray.cross(self.axis).length() - 0.027 * range;
        let body = (ray.cross(self.mask).length() - 0.40 * range / self.range)
            .max(ray.dot(self.mask) - self.range);
        (aim.min(body) - 0.32).min(range - 1.55).clamp(0., 1.)
    }
}

pub(super) fn draw(m: &mut Mesh, world: World<'_>, p: Pose, view: View, mask: Vec3) {
    let type_size = world.study.tuning.size();
    if world.effects.particles && !world.steady && !world.title && !world.stage.no_loose_type {
        if world.study.tuning.cut(false).revised {
            stitches(m, world, p, view, mask);
        }
        #[cfg(feature = "dev-viewer")]
        if !world.study.tuning.cut(false).revised && p.scatter > 0. && p.scatter < 1. {
            old_letters(m, p, view, mask, type_size);
        }
    }
    if !world.effects.particles || world.stage.no_rain {
        return;
    }
    let lens = Lens::new(view, mask);
    let court = &world.game.court;
    let roof = court.solids.iter().map(|s| s.max.y).fold(0., f32::max);
    let quiet = world.steady || world.title;
    let t = p.time;
    let wind = vec3(-0.088 + 0.022 * (t * 0.58).sin(), 1., 0.026);
    let forward = p.forward();
    let travel = if quiet {
        Vec3::ZERO
    } else {
        p.velocity.clamp_length_max(24.) * 0.48
    };
    for i in (0..1650).step_by(if quiet { 3 } else { 1 }) {
        let a = seed(4 * i);
        let b = seed(4 * i + 1);
        let c = seed(4 * i + 2);
        let paper = i % 14 == 0;
        if paper && quiet {
            continue;
        }
        let mass = seed(4 * i + 3);
        let speed = if paper {
            -0.48 - 0.34 * mass
        } else {
            8.4 + 3.1 * mass
        };
        let h = (b * 26. - speed * t).rem_euclid(26.) - 2.;
        let mut at = vec3((a - 0.5) * 51., 0., (c - 0.5) * 63.) + wind * h;
        if paper {
            at.x += 0.86 * (t * 0.75 + c * 16.).sin();
            at.z += 0.54 * (t * 0.89 + a * 12.).cos();
        }
        // Skip the pressure query entirely for the many drops behind the eye.
        // A paper fleck can rise into view, so project that one after the gust.
        let mut weight = if paper { 1. } else { lens.weight(at) };
        if weight < 0.025 {
            continue;
        }
        // Air stirred by the mask and any trailing group carries the paper
        // higher and turns the thinner rain away from the passing shoulder.
        let delta = at - p.center();
        let push = if quiet || delta.length_squared() > 20. * 20. {
            0.
        } else {
            world.wake.pressure(at, 4.8)
        };
        let drift = if push > 0. {
            let lateral = delta.with_y(0.);
            let across = lateral / (0.32 + lateral.length_squared()).sqrt();
            (forward * 0.34 + across * 0.49) * push
        } else {
            Vec3::ZERO
        };
        if paper {
            at += drift + Vec3::Y * (0.92 * push);
            weight = lens.weight(at);
        }
        weight *= ((24. - h) * 0.54).min(1.);
        if weight < 0.025 {
            continue;
        }
        // Use the live course, which includes the moving float and the
        // landing canopy. Query from above the roof, even under a bridge.
        let near = ((16. - at.distance(view.eye)) * 0.1).clamp(0., 1.);
        // A folded paper is wider than a drop. Its corners must clear a pier
        // edge too, or half of it hangs inside the stone.
        let reach = if paper {
            (0.27 * type_size).max(0.09)
        } else {
            0.09
        };
        let floor = if at.y > roof + 0.1 {
            0.
        } else {
            court.floor(at.with_y(roof), reach + push * 0.15 + near * 0.28, 0.)
        };
        let height = at.y - floor;
        m.material = if paper {
            Material::Silk
        } else {
            Material::Rain
        };
        if paper {
            let turn = (t * 2.54 + 19. * b).sin();
            let size = weight * ((height - 0.09) * 1.2).clamp(0., 1.);
            if size < 0.025 {
                continue;
            }
            // Larger folded papers carry real marks in the wind. Keep
            // the same triangle count, orbit clearance and wake response.
            if mass > 0.42 {
                m.material = Material::Rain;
                let radius = type_size * size * (0.065 + 0.135 * mass) * (1. + push * 0.24);
                let side = lens.right * radius * (0.47 + 0.2 * turn);
                let up = (Vec3::Y + lens.right * turn * 0.4) * radius;
                m.loose_letter(
                    [
                        at + up - side,
                        at + up + side,
                        at - up + side,
                        at - up - side,
                    ],
                    0xffb855,
                    0.38,
                    b"vY*+~"[(i / 14) as usize % 5],
                );
                continue;
            }
            let sway = lens.right * (0.029 * size);
            let tip = (Vec3::Y + lens.right * (0.72 * turn)) * (0.051 * size);
            let ridge = at + sway * (turn * 0.63);
            let glow = 0.97 + 0.36 * turn + 0.47 * push;
            m.streak(at - tip, ridge - sway, at + tip, 0xf8b764, glow);
            m.streak(
                at + tip,
                ridge + sway * 0.63,
                at - tip,
                0xf07c37,
                0.59 * glow,
            );
        } else if height >= 0. {
            // Only the exposed tail follows the chase camera. The bead
            // lands at the same point through a bank, a dive or a freeze.
            let w = lens.right * ((0.006 + 0.005 * mass + 0.004 * push) * weight);
            let motion = (wind - drift * 0.62) * speed + travel * near;
            let tail = motion.with_y(motion.y.max(2.)).clamp_length_max(15.) * (0.024 * weight);
            let glint = (0.21 + 0.32 * mass + push * 0.46) * weight;
            m.streak(at - w, at + w, at + tail, 0x80b9ce, glint);
        } else if !quiet && height > -speed * 0.15 {
            let point = at - wind * height;
            let weight = lens.weight(point);
            if weight > 0.025
                && court.floor(point.with_y(roof), 0.22, 0.) == floor
                && court.floor(point.with_y(roof), 0., 0.) == floor
            {
                splash(m, point, lens.right, -height / (0.15 * speed), a, weight);
            }
        }
    }
}

// The first print treatment, kept for comparison in Dev.
#[cfg(feature = "dev-viewer")]
fn old_letters(m: &mut Mesh, p: Pose, view: View, mask: Vec3, type_size: f32) {
    let lens = Lens::new(view, mask);
    let right = p.forward().cross(Vec3::Y).normalize_or(lens.right);
    let rise = lens.right.cross(lens.axis);
    m.material = Material::Rain;
    for sign in [-1., 1.] {
        for (i, &code) in b"vY/V~".iter().enumerate() {
            let u = i as f32 / 4.;
            let phase = p.time * 3.2 + u * 4.1 + sign;
            let spread = p.scatter * (1.28 - 0.28 * p.scatter);
            let point = mask + right * sign * spread * (0.85 + u * 0.86)
                - p.forward() * (0.38 + u * 1.25) * spread
                + Vec3::Y * (-0.20 + 0.21 * phase.sin() + u * (0.33 - sign * p.bank));
            // The last cut leaves the hem last and returns first.
            let thread = (1. - ((p.scatter - 0.31 - 0.39 * u) / 0.30).abs()).clamp(0., 1.);
            let radius = type_size * thread * lens.weight(point) * (0.145 + 0.05 * phase.cos());
            if radius < 0.018 || point.y < radius {
                continue;
            }
            let x = lens.right * radius * 0.68;
            let y = (rise + lens.right * 0.32 * phase.sin()) * radius;
            m.loose_letter(
                [point + y - x, point + y + x, point - y + x, point - y - x],
                if i % 2 == 0 { 0xffc579 } else { 0xc3f3ff },
                0.88,
                code,
            );
        }
    }
}

// The flock closes the outer half of the arc. On arrival the seam takes
// over at the same point, even on frames interpolating into the home pose.
fn stitch_travel(world: World<'_>, p: Pose, row: usize) -> Option<f32> {
    if !world.wake.recalling {
        return Some(p.scatter);
    }
    let age = if p.home[row] {
        (p.time - world.wake.stitched[row]?).max(0.)
    } else if world.game.homing(row) {
        0.
    } else {
        return None;
    };
    const JOIN: f32 = 0.53;
    let distance = p.flock[row].distance(p.center());
    Some(JOIN + (1. - JOIN) * (distance / 2.7) - age * 5.1)
}

// The real return can finish after the body has reformed. Each row has a
// short independent arrival stroke, including the last row after landing.
fn stitches(m: &mut Mesh, world: World<'_>, p: Pose, view: View, mask: Vec3) {
    use cf_gameplay::flight::Species;
    use std::f32::consts::PI;
    let cut = world.study.tuning.cut(false);
    if cut.thread == 0. {
        return;
    }
    let lens = Lens::new(view, mask);
    let side = p.forward().cross(Vec3::Y).normalize_or(lens.right);
    let up = lens.right.cross(lens.axis);
    let size = world.study.tuning.size() * cut.thread;
    let returning = !world.game.slipping();
    let dye = if returning { 0x76ffdc } else { 0xffb953 };
    m.material = Material::Rain;
    for (row, kind) in world.game.groups.into_iter().enumerate() {
        let r = row as f32;
        let Some(travel) = stitch_travel(world, p, row) else {
            continue;
        };
        if !(0.01..0.99).contains(&travel) {
            continue;
        }
        let origin = if returning { p.center() } else { mask };
        let trail = (p.flock[row] - origin).clamp_length_max(1.65);
        let fade = if returning {
            (travel.min(1. - travel) * 7.).min(1.)
        } else {
            1.
        };
        for sign in [-1., 1.] {
            let radial = side * sign;
            let start = mask + radial * (0.26 + 0.06 * r) - Vec3::Y * (0.19 + 0.115 * r);
            let end = mask + radial * (1.08 + 0.34 * r) - p.forward() * (0.95 + 0.37 * r)
                + Vec3::Y * (0.44 - 0.37 * r - sign * p.bank * 0.48)
                + trail * 0.32;
            let mut prev = None;
            for i in 0..3 {
                let u = travel - 0.14 * (i as f32 - 1.) - (r - 1.) * 0.063;
                if !(0.02..0.98).contains(&u) {
                    continue;
                }
                let swell = (PI * u).sin();
                let sweep = match kind {
                    Species::Starling => up * (0.17 + 0.077 * r) + radial * 0.14,
                    Species::Beetle => -up * 0.17 + radial * 0.25,
                    Species::Spider => up * (0.20 * (u * PI * 2. + r).sin()) + radial * 0.04,
                };
                let point = start.lerp(end, u) + sweep * swell * cut.arc;
                let ray = point - lens.eye;
                let clearance = (ray.cross(lens.axis).length() - 0.24).clamp(0., 0.32) / 0.32;
                let scale = (ray.length() - 1.0).clamp(0., 1.) * clearance * swell * fade;
                let radius = (size * scale * if i == 1 { 0.118 } else { 0.062 }).min(0.21);
                if radius < 0.024 || point.y < radius || ray.dot(lens.axis) < 0.3 {
                    continue;
                }
                let right = lens.right * sign;
                let x = right * radius;
                let y = up * radius;
                let (code, dx, dy) = match kind {
                    Species::Starling => (b"vYv"[i], x * 0.77, y + x * (0.30 - 0.55 * u)),
                    Species::Beetle => (b".O."[i], x * 0.83, y * 0.87),
                    Species::Spider => (b"/x/"[i], x * 0.68, y * 1.10),
                };
                let x = dx * sign;
                m.loose_letter(
                    [
                        point + dy - x,
                        point + dy + x,
                        point - dy + x,
                        point - dy - x,
                    ],
                    if i == 1 { 0xffefd1 } else { dye },
                    0.83,
                    code,
                );
                // Split primaries, a faceted shell or two crossing silk strands.
                if i != 1 && kind != Species::Spider {
                    continue;
                }
                match kind {
                    Species::Starling => {
                        let root = point - y * 0.18;
                        for s in [-1., 1.] {
                            let tip = point + x * (1.38 * s) + y * (0.56 + 0.31 * s * sign);
                            m.streak(
                                root + x * 0.39 * s,
                                tip,
                                point + x * 0.77 * s + y * 0.48,
                                dye,
                                0.94,
                            );
                        }
                    }
                    Species::Beetle => {
                        for s in [-1., 1.] {
                            m.streak(
                                point + y * 1.08,
                                point + x * 1.13 * s,
                                point + x * 0.70 * s - y * 0.34,
                                dye,
                                1.04,
                            );
                            m.streak(
                                point - y * 1.08,
                                point + x * 1.13 * s,
                                point + x * 0.70 * s - y * 0.34,
                                0xffdf99,
                                0.88,
                            );
                        }
                    }
                    Species::Spider => {
                        if let Some((last, dy)) = prev {
                            for s in [-1., 1.] {
                                let here = point + y * 0.69 * s;
                                m.streak(
                                    here - up * 0.009,
                                    here + up * 0.009,
                                    last - dy * s,
                                    dye,
                                    1.22,
                                );
                            }
                        }
                    }
                }
                prev = Some((point, y * 0.69));
            }
        }
    }
}

// Two off-centre beads lift from a single point. The wet surface shader
// supplies the ripples, so the moving mesh only needs these two slivers.
fn splash(m: &mut Mesh, point: Vec3, right: Vec3, t: f32, seed: f32, weight: f32) {
    let phase = seed * 50.;
    let dir = vec3(phase.cos(), 0., phase.sin());
    let lift = 0.34 * t * (1. - t);
    for sign in [-1., 1.] {
        let arc = dir * sign * t * 0.15 + Vec3::Y * lift * (1. + sign * 0.26);
        let at = point + arc + Vec3::Y * 0.029;
        let w = right * (0.016 * weight * (1. - t));
        m.streak(at - w, at + w, at + arc * 0.36, 0xb5e5ed, 0.65 * weight);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::session::Session;
    use cf_gameplay::flight::{DT, Events, FLOAT_HEIGHT, journey::Place};

    fn camera() -> View {
        View {
            eye: vec3(0., 2.87, 25.),
            aim: vec3(0., 1.55, 5.),
            fov: 55f32.to_radians(),
            aspect: 16. / 9.,
        }
    }

    fn frame(world: World<'_>, time: f32) -> Vec<Vec3> {
        let p = Pose {
            feet: vec3(0., 0.72, 14.),
            velocity: world.game.pose.velocity,
            time,
            ..Default::default()
        };
        let mut mesh = Mesh::default();
        draw(&mut mesh, world, p, camera(), p.center());
        mesh.marks
            .iter()
            .flat_map(|v| v.corners.map(Vec3::from))
            .collect()
    }

    #[test]
    fn cloak_type_is_brief_and_quiet_in_steady_mode() {
        let s = Session::default();
        let count = |scatter, steady| {
            let mut world = s.world();
            world.stage.no_rain = true;
            world.steady = steady;
            let pose = Pose {
                feet: vec3(0., 1., 18.),
                scatter,
                ..Default::default()
            };
            let mut mesh = Mesh::default();
            draw(&mut mesh, world, pose, camera(), pose.center());
            mesh.marks.len()
        };
        assert!(count(0.68, false) > 0);
        assert_eq!(count(1., false), 0);
        assert_eq!(count(0.68, true), 0);
    }

    #[test]
    fn recall_stitches_wait_for_each_row_and_join_without_a_jump() {
        use cf_gameplay::flight::{Input, Species};
        for species in Species::ALL {
            let mut s = Session::default();
            s.game.groups = [species; 3];
            let mut previous = [None; 3];
            let mut waiting = 0;
            let mut premature = 0;
            let mut joins = 0;
            let mut jumps = 0;
            for tick in 0..180 {
                let before = s.game.pose;
                let events = s.game.step(Input {
                    launch: tick == 0,
                    held: tick < 64,
                    ..Input::default()
                });
                let p = s.game.pose;
                s.wake.step(p, events);
                if !s.wake.recalling {
                    continue;
                }
                let travel = |pose: Pose, row| stitch_travel(s.world(), pose, row);
                for (row, last) in previous.iter_mut().enumerate() {
                    let now = travel(p, row);
                    if !p.home[row] && !s.game.homing(row) {
                        waiting += 1;
                        premature += usize::from(now.is_some());
                    }
                    if p.home[row] && !before.home[row] {
                        joins += 1;
                        // Home switches immediately, but the render pose still interpolates.
                        let start = travel(s.game.interpolated(0.), row);
                        let middle = travel(s.game.interpolated(0.5), row);
                        if last.is_none()
                            || start != *last
                            || start < middle
                            || middle < now
                            || now.is_none()
                        {
                            jumps += 1;
                        }
                    }
                    *last = now;
                }
            }
            assert!(waiting > 0);
            assert_eq!((joins, premature, jumps), (3, 0, 0), "{species:?}");
        }
    }

    #[test]
    fn a_late_row_gets_its_own_brief_stitch_in_its_species() {
        use cf_gameplay::flight::Species;
        let mut s = Session::default();
        let mut p = Pose {
            feet: vec3(0., 1., 18.),
            time: 1.,
            home: [false; 3],
            ..Default::default()
        };
        p.flock = [p.center(); 3];
        let mut wake = crate::flight::wake::Wake::default();
        wake.step(
            p,
            Events {
                recall: true,
                ..Default::default()
            },
        );
        p.time += 0.22;
        p.home[2] = true;
        wake.step(p, Events::default());
        let print = |s: &Session, p: Pose, steady, particles| {
            let mut w = s.world();
            w.wake = &wake;
            w.effects.particles = particles;
            w.steady = steady;
            w.stage.no_rain = true;
            let mut mesh = Mesh::default();
            draw(&mut mesh, w, p, camera(), p.center());
            bytemuck::cast_slice::<_, u8>(&mesh.marks).to_vec()
        };
        let mut samples = std::collections::HashSet::new();
        for species in Species::ALL {
            s.game.groups[2] = species;
            let plate = print(&s, p, false, true);
            assert!(!plate.is_empty());
            assert_eq!(plate, print(&s, p, false, true));
            assert!(samples.insert(plate));
            assert!(print(&s, p, true, true).is_empty());
            assert!(print(&s, p, false, false).is_empty());
        }
        p.time += 0.14;
        assert!(print(&s, p, false, true).is_empty());
    }

    #[test]
    fn a_drop_leaves_two_low_splashes_over_the_travelling_roof() {
        let mut s = Session::default();
        s.game.court = Place::Street.court();
        let mut seen = false;
        for i in 0..90 {
            let t = i as f32 / 30.;
            s.game.set_float(Some(vec3(2. + t, 0., 6.)));
            let mesh = frame(s.world(), t);
            // A small pair of splinters spreads from the impact. A long
            // falling stroke, or a piece of rising paper, cannot count.
            for pair in mesh.windows(6).step_by(3) {
                if pair.chunks_exact(3).all(|v| {
                    let mid = (v[0] + v[1]) * 0.5;
                    s.game.court.floor(mid.with_y(30.), 0., 0.) == FLOAT_HEIGHT
                        && v[0].y == v[1].y
                        && v[2].y > mid.y
                        && v[2].y < FLOAT_HEIGHT + 0.20
                        && (v[2] - mid).with_y(0.).length() > 0.01
                }) && pair[0].distance(pair[3]) < 0.32
                {
                    seen = true;
                }
            }
        }
        assert!(seen, "no drops rebounded from the roof");
    }

    #[test]
    fn near_streaks_show_speed_without_dragging_the_point_of_impact() {
        let mut s = Session::default();
        let still = frame(s.world(), 2.74);
        s.game.pose.velocity = vec3(-17., -11., -12.);
        let fast = frame(s.world(), 2.74);
        assert_eq!(still.len(), fast.len());
        let mut longer = 0;
        for (a, b) in still.chunks_exact(3).zip(fast.chunks_exact(3)) {
            if a != b {
                assert_eq!(&a[..2], &b[..2]);
                let point = (a[0] + a[1]) * 0.5;
                assert!(point.distance(camera().eye) < 17.);
                assert!(b[2].y >= point.y && b[2].distance(point) < 0.39);
                longer += 1;
            }
        }
        assert!(longer > 20, "no passing foreground");
        s.options.steady = true;
        let steady = frame(s.world(), 2.74);
        s.game.pose.velocity = Vec3::ZERO;
        assert_eq!(steady, frame(s.world(), 2.74));
    }

    #[test]
    fn the_canopy_bridge_and_passing_float_catch_the_rain() {
        let mut s = Session::default();
        for place in [Place::Street, Place::Canal] {
            s.game.court = place.court();
            let mut above = 0;
            let mut floating = 0;
            for n in 0..18 {
                let cart = vec3(n as f32 - 9., 0., 6.);
                s.game.set_float(Some(cart));
                let drops = frame(s.world(), 0.12 * n as f32);
                assert!(!drops.is_empty());
                for at in drops {
                    let top = s.game.court.floor(at.with_y(30.), 0., 0.);
                    assert!(at.y >= top, "{place:?} drop at {at:?} below {top}");
                    above += usize::from(top > 0.);
                    floating += usize::from(top == FLOAT_HEIGHT);
                }
            }
            assert!(
                above > 100 && floating > 10,
                "{place:?}: {above}, {floating}"
            );
        }
    }

    #[test]
    fn dim_the_foreground_and_leave_the_aim_and_porcelain_clear() {
        let s = Session::default();
        let v = camera();
        let mask = vec3(0., 1.88, 14.) - v.eye;
        let along = mask.normalize();
        let sight = (v.aim - v.eye).normalize();
        for i in 0..24 {
            let drops = frame(s.world(), i as f32 * 0.07);
            assert!(drops.len() > 140 && drops.len() < 1900 * 3);
            for at in drops {
                let ray = at - v.eye;
                assert!(ray.length() > 1.3 && ray.is_finite());
                if ray.dot(sight) > 0. {
                    assert!(
                        ray.cross(sight).length() > 0.016 * ray.length(),
                        "at {at:?}"
                    );
                }
                if (0. ..mask.length()).contains(&ray.dot(along)) {
                    assert!(ray.cross(along).length() > 0.22 * ray.length() / mask.length());
                }
            }
        }
    }

    #[test]
    fn a_pass_bends_only_nearby_strokes_and_replays_exactly() {
        let mut s = Session::default();
        let cold = frame(s.world(), 1.);
        let at = vec3(4., 2.0, 14.);
        for tick in 0..=21 {
            let p = Pose {
                feet: at,
                time: 1. - (21 - tick) as f32 * DT,
                velocity: Vec3::NEG_Z * 18.,
                ..Default::default()
            };
            s.wake.step(p, Events::default());
        }
        let warm = frame(s.world(), 1.);
        assert_eq!(warm, frame(s.world(), 1.));
        let distant = |line: &[Vec3]| {
            line.iter()
                .copied()
                .filter(|v| at.distance(*v) > 8.)
                .collect::<Vec<_>>()
        };
        assert_eq!(distant(&cold), distant(&warm));
        assert!(cold != warm, "a wingbeat should disturb nearby air");
    }

    #[test]
    fn preserve_the_frozen_view_clear_asset_studies_and_thin_the_steady_view() {
        let s = Session::default();
        let mut world = s.world();
        let live = frame(world, 1.2);
        world.stage.no_rain = true;
        assert!(frame(world, 1.2).is_empty());
        world.stage.no_rain = false;
        world.stage.no_loose_type = true;
        world.steady = true;
        let sparse = frame(world, 1.2);
        assert!(!sparse.is_empty() && sparse.len() < live.len() / 2);
        world.effects.particles = false;
        assert!(frame(world, 1.2).is_empty());
    }
}

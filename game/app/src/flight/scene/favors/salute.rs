//! The Saint's footfalls kindle three folded lamps beside the procession.
//! The breeze carries them on ahead of a runner, then over the Ox.
use super::{GOLD, INK, IVORY, JADE, Material, Mesh, RED, TEAL, ease};
use cf_gameplay::flight::journey::Journey;
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

pub(in crate::flight::scene) fn draw(m: &mut Mesh, n: &Journey, quiet: bool) {
    if n.favors.steps == 0 {
        return;
    }
    let previous = m.material;
    let ox = n.parade();
    let age = n.favors.salute.unwrap_or(0.);
    let colors = [
        (JADE, TEAL, b'v'),
        (0xff653b, RED, b'x'),
        (0xffda6c, GOLD, b'*'),
    ];
    m.guardian(|m| {
        for (i, colors) in colors.into_iter().take(n.favors.steps.into()).enumerate() {
            let k = i as f32;
            let t = n.age + 2.03 * k;
            let lift = (age - k * 0.11).max(0.);
            let at = lamp_position(ox, k, lift, t);
            lamp(m, at, t, lift, colors);
            if !quiet && (0.015..1.15).contains(&lift) {
                bloom(m, at, lift - 0.015, k, colors.0);
            }
        }
    });
    m.material = previous;
}

// Lift from the open side of the procession. Sweep forward first so the
// third footstep doesn't send the lamps out the top of the chase camera.
fn lamp_position(ox: Vec3, k: f32, lift: f32, t: f32) -> Vec3 {
    // At the far turn there is less room ahead. Fan the silk out to the east instead.
    let east = 1.42 * ease((-ox.z - 19.) / 5.5);
    let line = ox + vec3(5.49 + east + k * 0.94, 2.3 + k * 0.44, -3.21 - k * 0.55);
    let gust = 1. - (-2.28 * lift).exp();
    let high = ease(lift / 2.85);
    let drift = ease((lift - 1.15) / 2.66);
    let north = (line.z - 11.5).max(-28.62);
    let across = line.x + (k - 1.) * 0.93 * gust;
    let sky = ox
        + vec3(
            (k - 1.) * 2.34 + (0.79 * t).cos(),
            0.,
            1.72 * (0.65 * t).sin(),
        );
    vec3(
        across + (sky.x - across) * drift,
        line.y + (9.32 + 0.76 * (0.96 * t).sin()) * high + 0.073 * (2.79 * t).sin(),
        line.z + (north - line.z) * gust * (1. - drift) + (sky.z - line.z) * drift,
    )
}

fn lamp(m: &mut Mesh, at: Vec3, t: f32, lift: f32, (silk, shade, mark): (u32, u32, u8)) {
    m.material = Material::Silk;
    let angle = 0.092 * (t * 2.29).sin() + 0.24 * (-lift * 2.3).exp() * (lift * 8.).sin();
    let tilt = Quat::from_rotation_z(angle)
        * Quat::from_rotation_x(-0.16 * (lift * 4.).sin() * (-lift).exp());
    let up = tilt * Vec3::Y;
    let flare = 0.45 * (1. - ease(lift / 0.63)) * ease(lift / 0.08);
    let size = 1. + flare * 0.32 + 0.24 * ease(lift / 2.);
    let center = |y| at + up * (y * size);
    let rib = |i| {
        let (s, c) = (TAU * (i % 6) as f32 / 6. + 0.58 * t).sin_cos();
        tilt * vec3(s, 0., c) * size
    };
    for i in 0..6 {
        let (a, b) = (rib(i), rib(i + 1));
        let l = center(-0.159);
        let h = center(0.157);
        let trim = a.lerp(b, 0.097);
        m.quad(
            l + a * 0.21,
            l + trim * 0.21,
            h + trim * 0.249,
            h + a * 0.249,
            0x762227,
            0.35,
        );
        m.letter(
            [
                l + trim * 0.21,
                l + b * 0.21,
                h + b * 0.249,
                h + trim * 0.249,
            ],
            silk,
            1.41 + flare,
            mark,
            [0, 255],
        );
        m.quad(
            center(-0.26) + a * 0.115,
            center(-0.26) + b * 0.115,
            l + b * 0.21,
            l + a * 0.21,
            IVORY,
            1.72 + flare,
        );
        m.quad(
            h + a * 0.249,
            h + b * 0.249,
            center(0.247) + b * 0.175,
            center(0.247) + a * 0.175,
            shade,
            0.93,
        );
        m.tri(
            center(0.247) + a * 0.175,
            center(0.247) + b * 0.175,
            center(0.294),
            GOLD,
            0.94,
        );
    }
    m.tube(
        center(-0.27),
        center(-0.251),
        0.121 * size,
        0.125 * size,
        6,
        INK,
        0.09,
    );
    // A fork in each trailing tongue of silk nods back to the Saint's collar.
    let knot = center(-0.268);
    let fold = knot - up * 0.148 + vec3(0.036 * (5. * t).sin(), 0., 0.082);
    let tail = fold - up * 0.148 + vec3(0.079 * (5. * t - 1.3).sin(), 0., 0.072);
    let edge = tilt * Vec3::X * 0.032;
    m.quad(
        knot - edge,
        knot + edge,
        fold + edge,
        fold - edge,
        RED,
        0.71,
    );
    for hand in [-1., 1.] {
        m.tri(
            fold,
            fold + edge * hand,
            tail + 1.72 * edge * hand,
            GOLD,
            1.3,
        );
    }
}

// Two staggered lengths of folded silk describe a chrysanthemum. A little
// drag, weight and twist roll each lit edge out of view as it comes down.
fn bloom(m: &mut Mesh, at: Vec3, age: f32, phase: f32, silk: u32) {
    m.material = Material::Chime;
    for j in 0..14 {
        let angle = j as f32 * TAU / 14. + 0.83 * phase;
        let (s, c) = angle.sin_cos();
        let inner = j % 2 == 0;
        let life = age / if inner { 0.72 } else { 1.13 };
        if life >= 1. {
            continue;
        }
        let opening = ease(life / 0.14);
        let strength = opening * (1. - ease((life - 0.43) / 0.57));
        let radial = vec3(c, s, 0.37 * (angle * 3.).cos());
        let tangent = vec3(-s, c, 0.);
        let radius = (if inner { 0.84 } else { 1.31 }) * (1. - (-4.2 * life).exp());
        let tip =
            at + radial * radius + vec3(0.12 * life, life * (1.48 - 1.36 * life), 0.54 * life);
        let turn = Quat::from_axis_angle(radial.normalize(), age * 5.6 + angle * 0.27);
        let width = turn * tangent * strength * if inner { 0.047 } else { 0.061 };
        let back = radial * strength * (0.23 + 0.14 * c * c);
        let middle = tip - back * 0.31;
        let glint = 0.47 + strength * 1.67;
        m.tri(
            tip,
            middle + width,
            tip - back,
            if inner { GOLD } else { silk },
            glint,
        );
        m.tri(tip, middle - width, tip - back, IVORY, glint);
        let fleck = tip - back * 1.33;
        m.tri(
            fleck + width * 0.54,
            fleck - width * 0.54,
            fleck - back * 0.33,
            GOLD,
            glint,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::camera::Camera;
    use cf_gameplay::flight::{
        DT, Flight, Input,
        ceremony::Lesson,
        journey::{Place, Progress},
    };
    use glam::Vec2;

    fn square() -> Journey {
        Journey::resume(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            ..Progress::default()
        })
        .0
    }

    #[test]
    fn each_footfall_lights_a_lamp_and_quiet_keeps_all_three() {
        let mut n = square();
        let mut m = Mesh::default();
        let mut count = |n: &Journey, quiet| {
            m.vertices.clear();
            draw(&mut m, n, quiet);
            assert!(m.material == Material::Timber && !m.player);
            m.vertices.len()
        };
        assert_eq!(count(&n, false), 0);
        n.favors.steps = 1;
        let one = count(&n, false);
        assert!(one > 0);
        n.favors.steps = 2;
        assert_eq!(count(&n, false), one * 2);
        n.favors.steps = 3;
        n.favors.salute = Some(0.46);
        assert_eq!(count(&n, true), one * 3);
        assert!(count(&n, false) > one * 3);
        n.favors.salute = Some(2.4);
        assert_eq!(count(&n, false), one * 3);
    }

    #[test]
    fn the_salute_clears_the_horns_and_the_north_gate() {
        let mut n = square();
        let mut m = Mesh::default();
        for start in [0.8, 7., 10.5, 12., 16., 24., 40.] {
            for j in 0..65 {
                let age = j as f32 * 0.095;
                n.age = start + age;
                n.opened_for = n.age;
                n.favors.steps = 3;
                n.favors.salute = Some(age);
                m.vertices.clear();
                draw(&mut m, &n, false);
                assert!((100..=400).contains(&(m.vertices.len() / 3)));
                let ox = n.parade();
                for v in &m.vertices {
                    let p = Vec3::from(v.position);
                    assert!(
                        p.is_finite() && p.y > 0.5 && p.y < 15. && p.z > -29.9,
                        "position {p:?}"
                    );
                    assert!(
                        p.y > 5.4 || (p - ox).with_y(0.).length() > 5.,
                        "near horn {p:?} at {age}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_running_camera_can_see_the_lamps_between_the_bow_and_arch() {
        for (aspect, steady) in [
            (4. / 3., false),
            (16. / 9., false),
            (4. / 3., true),
            (16. / 9., true),
        ] {
            let mut n = square();
            // Start where the shared bow leaves the two dancers.
            n.opened_for = 0.;
            n.parade_yaw = std::f32::consts::PI + 0.33;
            let mut g = Flight::at(vec3(0., 0., -9.), 0., n.scenery.clone());
            let mut camera = Camera::default();
            let mut full = 0;
            let mut m = Mesh::default();
            let mut seen = [false; 3];
            for _ in 0..240 {
                let step = n.step(
                    &mut g,
                    Input {
                        movement: Vec2::Y,
                        ..Input::default()
                    },
                    false,
                );
                if step.entered {
                    break;
                }
                let view = camera.update(g.pose, &n.scenery, aspect, DT, steady);
                let count = usize::from(n.favors.steps);
                if count == 0 {
                    continue;
                }
                m.vertices.clear();
                draw(&mut m, &n, true);
                let inside = m.vertices.iter().all(|v| {
                    view.project(Vec3::from(v.position)).is_some_and(|uv| {
                        (0.06..0.94).contains(&uv.x) && (0.10..0.88).contains(&uv.y)
                    })
                });
                if !m.vertices.is_empty() && inside {
                    seen[count - 1] = true;
                    if count == 3 {
                        full += 1;
                    }
                }
            }
            assert_eq!(seen, [true; 3], "{aspect} steady {steady}");
            assert!(full >= 90, "{full} ticks at {aspect} steady {steady}");
        }
    }
}

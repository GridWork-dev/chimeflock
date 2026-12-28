//! A repeatable camera and movement input trace for the recorded clip. Targets
//! guide an analog stick. There is no write access to player or camera poses.
use super::{
    camera::View,
    session::{Session, emit},
    sound::Cue,
};
use cf_gameplay::flight::{DT, Input, wrap};
use glam::{Quat, Vec2, Vec3, vec2, vec3};

pub(super) const TICKS: usize = 18 * 120;

const PATH: &[(f32, Vec3)] = &[
    (0., vec3(0., 0., 21.5)),
    (0.68, vec3(0., 0., 21.5)),
    (1.34, vec3(0., 0., 17.)),
    (1.83, vec3(0., 2.5, 12.)),
    (2.40, vec3(0., 6.0, 5.)),
    (2.96, vec3(0., 8.73, -2.)),
    (3.26, vec3(0., 8.3, -6.4)),
    (3.96, vec3(0., 2.1, -15.8)),
    (4.36, vec3(-1.7, 2.4, -20.)),
    (4.80, vec3(-5.9, 3.1, -22.3)),
    (5.15, vec3(-10., 4.3, -22.)),
    (5.65, vec3(-14.1, 7.1, -17.6)),
    (6.25, vec3(-14.5, 9.2, -10.)),
    (6.69, vec3(-13., 9., -4.5)),
    (7.38, vec3(-11.65, 7.3, 4.)),
    (8.04, vec3(-9.8, 2.45, 12.)),
    // Ease out of the sixth chime before releasing. This leaves room to hear
    // all three groups before the first touchdown. The low pass lands early.
    (8.52, vec3(-7.5, 4.2, 17.2)),
    (9.28, vec3(-3., 0., 20.4)),
    (9.91, vec3(0.6, 0., 18.4)),
    (10.64, vec3(1.6, 0., 12.8)),
    (11.22, vec3(1.9, 0., 8.3)),
    (11.93, vec3(1.6, 0.8, 0.8)),
    (12.52, vec3(1.7, 0.8, -6.45)),
    (13.05, vec3(4.1, 1.12, -11.1)),
    (13.60, vec3(5.8, 0., -12.45)),
    (14.27, vec3(6.18, 0., -12.8)),
    (18., vec3(6.18, 0., -12.8)),
];

fn target(t: f32) -> Vec3 {
    let index = PATH
        .partition_point(|(time, _)| *time <= t)
        .clamp(1, PATH.len() - 1);
    let (t0, a) = PATH[index - 1];
    let (t1, b) = PATH[index];
    let (before, previous) = PATH[index.saturating_sub(2)];
    let (after, next) = PATH[(index + 1).min(PATH.len() - 1)];
    let u = ((t - t0) / (t1 - t0)).clamp(0., 1.);
    let tangent_a = (b - previous) * (t1 - t0) / (t1 - before);
    let tangent_b = (next - a) * (t1 - t0) / (after - t0);
    a.lerp(b, u * u * (3. - 2. * u)) + u * (1. - u) * ((1. - u) * tangent_a - u * tangent_b)
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn step(s: &mut Session, sound: impl FnMut(Cue, f32, f32)) -> View {
    let t = s.game.pose.time;
    let tick = s.game.ticks;
    let first = (158..989).contains(&tick);
    let second = (1346..1570).contains(&tick);
    let focus = target(t + 0.65) - target(t);
    let yaw = if t > 13.30 {
        -1.06 - 2.21 * ease((t - 15.4) / 2.4)
    } else if t < 0.52 {
        0.
    } else {
        (-focus.x).atan2(-focus.z)
    };
    let high = ease((t - 2.15) * 1.6) - ease((t - 3.33) * 1.65) + ease((t - 5.) * 1.3)
        - ease((t - 8.08) * 1.2);
    let pitch = 0.127 + high * 0.27 + 0.13 * (ease((t - 8.6) * 2.) - ease(t - 9.8))
        - 0.155 * ease((t - 12.) * 0.94)
        + 0.152 * ease((t - 15.36) * 0.73);
    s.camera.turn(vec2(
        wrap(s.camera.yaw - yaw).clamp(-2.45 * DT, 2.45 * DT),
        (pitch - s.camera.elevation) * 0.086,
    ));
    let zoom = 5.18 + high * 0.76 - 1.64 * ease((t - 14.25) * 0.46);
    s.camera.scroll((s.camera.distance - zoom) * 0.072);
    let drive = if !(0.57..=14.25).contains(&t) {
        Vec3::ZERO
    } else {
        (target(t + 0.115) - s.game.pose.feet) / 0.115
    };
    let local = Quat::from_rotation_y(-s.camera.yaw) * drive;
    let speed = if first || second { 19.5 } else { 8.9 };
    let movement = (Vec2::new(local.x, -local.z) / speed).clamp_length_max(1.);
    let lift = if first {
        (drive.y / if drive.y >= 0. { 13.8 } else { 19.5 }).clamp(-1., 1.)
    } else {
        0.
    };
    let events = s.game.step(Input {
        movement,
        yaw: s.camera.yaw,
        lift,
        held: first || second,
        launch: tick == 158 || tick == 1346,
        land: tick == 1570,
        jump: false,
        ..Input::default()
    });
    s.wake.step(s.game.pose, events);
    emit(events, &s.game, sound);
    s.camera
        .update(s.game.pose, &s.game.court, 16. / 9., DT, s.options.steady)
}
pub(super) fn passed(s: &Session) -> bool {
    s.game.chimes == 0b11_1111
        && s.game.home() == 3
        && s.game.grounded()
        && s.game.pose.feet.distance(target(18.)) < 0.25
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_chimes_in_one_slip_then_land_run_and_fly_underneath() {
        let mut trace = Session::default();
        let mut strikes = 0;
        let mut arrivals = 0;
        let mut landings = Vec::new();
        let mut home = 0;
        let mut complete = 0;
        let mut running = 0;
        let mut clearances = [false; 2];
        for tick in 0..TICKS {
            let view = step(&mut trace, |cue, _, _| match cue {
                Cue::Ring => strikes += 1,
                Cue::Recall => home = 0,
                Cue::WingFirst | Cue::WingSecond | Cue::WingHome => {
                    assert_eq!(cue, Cue::ARRIVALS[home]);
                    home += 1;
                    arrivals += 1;
                }
                Cue::Land | Cue::LightLand => landings.push((home, cue)),
                Cue::Complete => complete += 1,
                _ => {}
            });
            let g = &trace.game;
            let p = g.pose;
            if (p.feet.z + 2.).abs() < 0.18 && p.feet.x.abs() < 3. {
                if tick < 890 && p.feet.y > 6. {
                    clearances[0] = true;
                }
                if tick > 1345 && p.feet.y < 2. {
                    clearances[1] = true;
                }
            }
            if tick == 985 {
                assert_eq!(strikes, 6);
                assert!(g.slipping());
            }
            if (1030..1310).contains(&tick) && g.grounded() && p.horizontal_speed() > 3. {
                running += 1;
            }
            assert!(
                view.eye.distance(p.center()) > 3.1,
                "camera collapsed at {tick}"
            );
            let projection = view.project(p.center());
            assert!(
                projection.is_some_and(|uv| uv.min_element() > 0.12 && uv.max_element() < 0.88),
                "lost the mask at {tick}"
            );
        }
        assert!(passed(&trace));
        assert_eq!(
            landings,
            [(3, Cue::Land), (0, Cue::LightLand)],
            "all home on the first touchdown, none on the second"
        );
        assert_eq!((strikes, complete, arrivals), (6, 1, 6));
        assert_eq!(clearances, [true, true]);
        assert!(running > 240);
    }
}

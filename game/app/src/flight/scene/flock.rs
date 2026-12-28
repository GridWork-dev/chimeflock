//! Decorate real group paths, leaving a window onto the porcelain mask.
use cf_gameplay::flight::Species;
mod turn;
use super::{Flight, INK, LIGHT, Mesh, Pose, Quat, Vec3, View, garden};
use crate::flight::guidance::Waymark;

/// The feint plumes and slipstream cuts tell the player which side the
/// scout will bend and when to call, so they are guidance.
pub(super) fn feint(m: &mut Mesh, game: &Flight, p: Pose, view: View, mask: Vec3, mark: Waymark) {
    if mark.shown() {
        turn::draw(m, game, p, view, mask, mark);
    }
}

/// The groups themselves, and the strokes that pick out a sent scout,
/// always draw.
pub(super) fn draw(m: &mut Mesh, game: &Flight, p: Pose, view: View, mask: Vec3, steady: bool) {
    let line = mask - view.eye;
    let range = line.length().max(0.01);
    let axis = line / range;
    let before = game.interpolated(0.);
    let recalled = !game.slipping();
    let sight = (view.aim - view.eye).normalize_or_zero();
    let heading = p.forward();
    let right = heading.cross(Vec3::Y);
    let target = p.center();
    for i in 0..3 {
        if p.home[i] {
            continue;
        }
        let group = p.flock[i];
        let bat = game.bats()[i];
        #[cfg(feature = "dev-viewer")]
        let hanging = game.hanging(i);
        let dive = bat && game.homing(i);
        let scout = game.feint_group() == Some(i);
        let anchored = game.silk_anchor(i).is_some();
        if anchored && group.distance_squared(target) > 1. {
            let end = target + (group - target).normalize_or(heading) * 0.56;
            // Stop the visible thread short of both mask and lens.
            if (group - view.eye).dot(sight) > 0.66 && (end - view.eye).dot(sight) > 0.66 {
                m.guardian(|m| {
                    crate::flight::silk::filament(
                        m,
                        group,
                        end,
                        if steady { 0. } else { p.time },
                        true,
                    )
                });
            }
        }
        let scale = (group.distance(target) * 1.56).clamp(0.09, 1.);
        // Follow each group's real flight, including its outward glide just
        // after release. Sample two simulation states, never two display frames.
        let step = game.pose.flock[i] - before.flock[i];
        let weight = (step.length() * 21.).min(if recalled { 1. } else { 0.72 });
        let forward = heading
            .lerp(step.normalize_or(heading), weight)
            .normalize_or(heading);
        let returning = recalled && step.dot(target - group) > 0.;
        // Ease formations in with inward travel, including a grazing
        // return whose first few steps still point across the target.
        let inward = if returning && !scout && !anchored {
            (step.dot((target - group).normalize_or_zero()) * 8.).min(1.)
        } else {
            0.
        };
        let mut side = forward.cross(Vec3::Y).normalize_or(right);
        side = Quat::from_axis_angle(forward, -p.bank) * side;
        let up = side.cross(forward);
        for j in 0..7 {
            let phase = i as f32 * 2.85 + 3.883 * j as f32;
            let spider = game.groups[i] == Species::Spider;
            let time = if spider && steady { 0. } else { p.time };
            let span = 0.16 + j as f32 * 0.098;
            let turn = phase + time * (1.7 + i as f32 * 0.2);
            let h = (turn * 1.37 + phase).sin() * span;
            let offset = if bat {
                // Three pairs on separate tiers. The colony centre waits
                // in place, but each animal breathes and sways on its own.
                let a = (j as f32 - 1.) * std::f32::consts::FRAC_PI_3 + i as f32;
                let sway = (time * 7. + phase).sin();
                if j == 0 {
                    Vec3::Y * sway * 0.036
                } else {
                    right * (a.cos() * 0.86 + 0.054 * sway)
                        + Vec3::Y * (a.sin() * 0.58 + 0.072 * sway)
                        + heading * (a * 2. + 0.2).cos() * 0.47
                }
            } else if spider {
                // Keep one body on the actual thread. Do not rotate the
                // others around it or restart their phase when a bank pins
                // them and the player steers away.
                if j == 0 {
                    Vec3::ZERO
                } else {
                    let a = j as f32 * std::f32::consts::FRAC_PI_3 + 0.36 * i as f32;
                    let (rise, sweep) = a.sin_cos();
                    let sway = 0.052 * (time * 3.1 + phase).sin();
                    Vec3::new(
                        0.72 * sweep,
                        0.56 * rise + sway,
                        0.39 * (a * 2. + 0.45).cos() + sway,
                    )
                }
            } else {
                right * turn.cos() * span
                    + Vec3::Y * h
                    + heading * (phase * 7. + time * 2.).sin() * 0.5
            };
            // Draw the lead creature toward the contact line and the
            // others into its wake. Preserve the spider and scout formations.
            let pair = (j as usize).div_ceil(2) as f32;
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let offset = if dive {
                // One nose on the contact line, then three staggered
                // pairs. Give the wrists room across the dive, even
                // looking almost straight along it from the play camera.
                let fan = side * sign * (0.54 + 0.31 * pair)
                    + up * ((pair - 2.) * 0.67 + sign * 0.19)
                    - forward * (pair * 0.71 + sign * 0.18);
                if j == 0 { Vec3::ZERO } else { fan }
            } else if inward > 0. && !spider {
                let close = (1. - group.distance(target) / 4.).clamp(0., 1.);
                let gather = inward * (0.32 + 0.68 * close);
                let trail = -forward * (j as f32 * 0.105);
                offset.lerp(trail, gather * if j == 0 { 1. } else { 0.72 })
            } else {
                offset
            };
            // The lead stays on its true contact line. The six followers
            // unfold in pairs from the hem, then tuck into the same seams.
            // Distance keeps a reversed launch continuous on an early recall.
            let join = if j > 0 && !scout && game.groups[i] == Species::Starling {
                let near = (1. - group.distance(target) / 2.35).clamp(0., 1.);
                near * near * (3. - 2. * near)
            } else {
                0.
            };
            let seam = right * sign * (0.18 + 0.17 * pair) - heading * (0.1 * pair)
                + Vec3::Y * (0.21 - 0.092 * pair - 0.11 * i as f32);
            let anchor = group + scale * offset.lerp(seam, join);
            let dot = (anchor - view.eye).dot(sight);
            if dot < 0.61 {
                continue;
            }
            let r = (0.145 + 0.047 * (phase * 4.1).cos()) * scale * (dot * 0.58).min(1.);
            // Feather the decorative silhouette only where it would cross
            // the mask. A group keeps its line through the bell. A bird
            // behind the Saint stays full size. This also works on a dive.
            let ray = anchor - view.eye;
            let depth = ray.dot(axis);
            let span = if dive {
                3.75
            } else if bat {
                2.65
            } else {
                match game.groups[i] {
                    Species::Starling => 1.85,
                    Species::Beetle => 2.4,
                    Species::Spider => 1.75,
                }
            };
            let gap = ray.cross(axis).length() - 0.20 * depth / range;
            let behind = depth - range;
            let r = r.min(gap.max(behind).max(0.) / span);
            if r < 0.002 {
                continue;
            }
            if scout {
                // Two long, bright strokes on the sent group make the
                // feint legible even when it consists of porcelain beetles.
                let base = anchor - forward * (0.46 * r);
                let fan = (side + up * (phase + time * 3.1).sin()).normalize_or(side) * r;
                let length = if steady {
                    1.6
                } else {
                    2.18 + 1.5 * (phase + time * 7.).sin().abs()
                };
                for sign in [-1., 1.] {
                    let near = base + fan * (sign * 0.43);
                    let far = near - forward * (r * length) + fan * (sign * 0.55);
                    m.tri(
                        near + up * r * 0.24,
                        near - up * r * 0.12,
                        far,
                        0x72f6da,
                        2.15,
                    );
                }
            }
            #[cfg(feature = "dev-viewer")]
            if bat {
                let flap = (time * 27. + phase).sin();
                // The wrists wrap over the chest during the wait. The
                // thumb unfolds first and the long outer fingers trail it.
                let (axis, lift) = if hanging {
                    (-up, -forward)
                } else {
                    (forward, up)
                };
                // The angled downstroke shows the broad membrane even
                // from beside the line, where a level wing disappears.
                let (side, lift) = if dive {
                    let bank = Quat::from_axis_angle(axis, 0.52 * phase.cos());
                    (bank * side, bank * lift)
                } else {
                    (side, lift)
                };
                let x = side * r * if dive { 1.34 } else { 1. };
                let y = lift * r;
                let z = axis * r * if dive { 1.48 } else { 1. };
                let body = anchor + z * 0.22;
                let head = anchor + z * 0.63 + y * 0.16;
                let tail = anchor - z * 0.94;
                m.oval(body, Vec3::splat(r * 0.38), 6, 4, 0x35142e, 0.32);
                m.oval(head, Vec3::splat(r * 0.32), 6, 4, 0x582347, 0.46);
                for sign in [-1., 1.] {
                    let x = x * sign;
                    let ear = head + x * 0.48 + y * 0.58 + z * 0.31;
                    m.tri(head - x * 0.07, ear, head + x * 0.37, 0xc95887, 0.68);
                    m.oval(
                        head + x * 0.18 + z * 0.21 + y * 0.235,
                        Vec3::splat(r * 0.064),
                        4,
                        3,
                        0xffbf78,
                        1.35,
                    );
                    let beat = if dive {
                        0.18 + flap * 0.38
                    } else {
                        flap * 0.74
                    };
                    let wrist = if hanging {
                        anchor + x * (0.66 + flap * 0.055) + z * 0.51 + y * 0.26
                    } else {
                        anchor + x * 0.97 + y * (0.48 + beat * 0.56) + z * 0.56
                    };
                    let tip = if hanging {
                        tail + x * 0.16 + y * (0.31 + flap * 0.08)
                    } else {
                        anchor + x * (2.23 - beat.abs() * 0.24) + y * (0.31 + beat * 1.42) - z * 0.5
                    };
                    let root = body + x * 0.13;
                    let edge = if dive { 0xffc6da } else { 0xf18db4 };
                    if hanging {
                        let ridge = body + x * 0.27 + y * 0.52;
                        m.tri(wrist, tail, root, 0x55204c, 0.48);
                        m.tri(wrist, tip, ridge, 0x893568, 0.56);
                        m.tri(root, tip, ridge, 0x341535, 0.31);
                        m.tri(wrist, tip, wrist - x * 0.12 + y * 0.1, edge, 0.92);
                    } else {
                        // Three concave bays between the long fingers.
                        let mid = anchor + x * 1.27 + y * beat - z * 0.91;
                        let heel = anchor + x * 0.57 + y * beat * 0.38 - z * 1.14;
                        m.tri(root, wrist, tail, 0x48173e, 0.32);
                        for (a, b, ink) in [
                            (tip, mid, 0x622055),
                            (mid, heel, 0x48123f),
                            (heel, tail, 0x762959),
                        ] {
                            let notch = a.lerp(b, 0.49) + z * 0.36 + y * 0.13;
                            m.tri(wrist, a, notch, ink, 0.45);
                            m.tri(wrist, notch, b, 0x351335, 0.42);
                            m.tri(wrist, b, b + z * 0.065 + y * 0.045, 0xb74581, 0.72);
                        }
                        let crest = wrist + y * if dive { 0.21 } else { 0.11 } + z * 0.15;
                        m.tri(root, wrist, crest, edge, 0.97);
                        m.tri(wrist, tip, crest, edge, if dive { 1.52 } else { 0.95 });
                    }
                }
                continue;
            }
            if spider {
                crate::flight::silk::spider(m, anchor, forward, r, time + phase * 0.1, anchored);
                continue;
            }
            if game.groups[i] == Species::Beetle {
                garden::beetle(m, anchor, forward, r * 6., time + phase * 0.1);
                continue;
            }
            let x = side * r;
            let y = up * r;
            let z = forward * r;
            let flap = (time * (22. + 3. * phase.sin()) + phase).sin() * (1. - 0.92 * join);
            let chest = anchor + z * 0.41;
            let head = anchor + z * 0.82 + y * 0.1;
            let tail = anchor - z * 0.96;
            for sign in [-1., 1.] {
                let shoulder = chest + x * sign * 0.17;
                let root = anchor + x * sign * 0.17;
                let elbow = anchor + x * sign * 0.64 + y * (0.18 + 0.59 * flap) + z * 0.115;
                let tip = elbow
                    + x * sign * (0.58 - 0.16 * flap * flap - 0.46 * join)
                    + y * (flap * 0.38)
                    - z * (0.64 + 0.38 * join);
                let back = anchor - z * 0.36;
                m.quad(
                    shoulder,
                    elbow,
                    elbow - z * 0.44,
                    back,
                    if sign > 0. { 0x222f4e } else { 0x1a1c34 },
                    0.24,
                );
                m.tri(elbow, tip, elbow - z * 0.48, INK, 0.12);
                // A bright leading edge catches the eye against the wet floor.
                let edge = if scout {
                    0xb4fff2
                } else {
                    [0xcbeeff, 0xffdc86, 0xffb59a][i]
                };
                // Keep the leading pair distinct even with trails off.
                let crest =
                    elbow + (y * 0.078 + z * 0.12) * if j < 2 { 1. + 0.85 * inward } else { 1. };
                m.tri(elbow, tip, crest, edge, if returning { 2.1 } else { 1.02 });
                m.tri(shoulder, elbow, crest, edge, 0.78);
                if returning && !steady && j % 3 == 0 {
                    // The two tips draw narrowing brush strokes on the return.
                    // Keep them short enough to see the birds between them.
                    let sweep = step.cross(sight).normalize_or(up);
                    let tail = (step * (2.1 * scale)).clamp_length_max(gap.max(0.) * 0.55);
                    let end = tip - tail + y * (flap * 0.64);
                    let width = sweep * (r * 0.074);
                    m.tri(tip - width, tip + width, end, edge, 1.36);
                }
                m.tri(shoulder, head, back, INK, 0.);
                m.tri(head, head + y * 0.085, head + z * 0.26, LIGHT, 1.);
                let point = tail + x * sign * 0.23;
                m.tri(root, point, tail + z * 0.25, INK, 0.2);
                m.tri(
                    point,
                    tail + z * 0.25,
                    tail + y * 0.13 + z * 0.21,
                    edge,
                    0.86,
                );
            }
            m.tri(
                chest - x * 0.24,
                chest + x * 0.24,
                anchor - y * 0.21,
                0xff4733,
                1.14,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{input::Action, session::Session};
    use cf_gameplay::flight::{HZ, Impulse};
    use winit::keyboard::KeyCode as Key;

    #[test]
    fn a_fast_recall_cannot_snap_the_opening_stroke_out_of_the_wrist() -> Result<(), &'static str> {
        let dt = 1. / f64::from(HZ);
        let mut s = Session::default();
        s.key(Key::ShiftLeft, true);
        for _ in 0..54 {
            s.advance(dt, 1.6, |_, _, _| {});
        }
        s.key(Key::ShiftLeft, false);
        let mut returning = false;
        for tick in 0..65 {
            if tick == 4 {
                s.queue(Action::Recall, 0.);
            }
            let (pose, _) = s.advance(dt, 1.6, |_, _, _| {});
            if tick > 1 && tick < 54 {
                let (push, age) = s
                    .world()
                    .stroke(pose.time)
                    .ok_or("lost the wings mid-stroke")?;
                assert_eq!(push, Impulse::Launch(1.));
                assert!((age - (tick - 1) as f32 / HZ).abs() < 0.0001);
                returning |= s.game.pulse().is_none();
            }
        }
        assert!(returning && s.world().stroke(s.game.pose.time).is_none());
        Ok(())
    }

    #[test]
    fn the_flock_leaves_the_glaze_clear_from_above_and_below() {
        let mask = Vec3::Y;
        for turn in [0., 0.5, 1.8] {
            for climb in [-0.9, 0., 0.75] {
                let back = Quat::from_rotation_y(turn) * Quat::from_rotation_x(climb) * Vec3::Z;
                let view = View {
                    eye: mask + back * 5.,
                    aim: mask,
                    aspect: 1.6,
                    fov: 1.,
                };
                let mut p = Pose {
                    feet: Vec3::ZERO,
                    scatter: 1.,
                    home: [false; 3],
                    ..Pose::default()
                };
                p.flock = [mask + back * 1.8, mask + back * 2.62, mask + back * 1.2];
                let casts = Species::ALL.into_iter().map(|s| (s, false));
                #[cfg(feature = "dev-viewer")]
                let casts = casts.chain([(Species::Starling, true)]);
                for (species, bats) in casts {
                    let mut game = Flight::default();
                    game.groups = [species; 3];
                    #[cfg(feature = "dev-viewer")]
                    if bats {
                        // Test the widest downstroke against the eyes.
                        game.rehearse_bats([true; 3]);
                        for t in 0..83 {
                            game.step(cf_gameplay::flight::Input {
                                launch: t == 0,
                                held: t < 50,
                                ..Default::default()
                            });
                        }
                        assert!(game.homing(0) && game.hanging(2));
                    }
                    game.pose = p;
                    let mut m = Mesh::default();
                    draw(&mut m, &game, p, view, mask, true);
                    feint(
                        &mut m,
                        &game,
                        p,
                        view,
                        mask,
                        Waymark::default().stilled(true),
                    );
                    assert!(m.vertices.len() > 120);
                    for v in m.vertices {
                        let ray = Vec3::from(v.position) - view.eye;
                        let radius = 5. * ray.cross(back).length() / (-ray.dot(back));
                        assert!(
                            radius > 0.16,
                            "a wing hides the eyes at {radius} m, {turn}, {climb}, {species:?}, bats {bats}"
                        );
                    }
                }
            }
        }
    }
}

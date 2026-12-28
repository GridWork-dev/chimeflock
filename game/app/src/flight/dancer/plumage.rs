//! Articulated pinions on the shared surface of each half-cloak.
use super::*;
use crate::flight::ink::mix;

// At the shoulder each feather follows the lining. Its free end catches
// the wind separately. One edge twists up as the other twists down.
pub(super) struct Vane {
    pub(super) sweep: Vec3,
    pub(super) twist: Vec3,
}

impl Wing<'_> {
    fn vane(&self, u: f32, length: f32, pair: f32) -> Vane {
        let m = self.mot;
        let outer = u * u;
        let turn = m.bank * self.side;
        let lift = (m.time * 9.4 - 5.3 * u + 0.17 * self.side).sin();
        let peel = 4. * m.scatter * (1. - m.scatter);
        let opening = m.scatter + 0.37 * peel;
        // Spread the long primaries into the outside of the turn. The
        // shorter inner quills trail the wrist and flex on a downstroke.
        let reach = opening * (0.238 + 0.164 * turn - 0.15 * m.dive) + 0.12 * m.windup;
        let curl = m.scatter * (0.078 * lift - 0.23 * m.downstroke(u, 0.67));
        let sweep = Vec3::new(
            self.side * (outer * reach + 0.043 * peel * pair),
            curl + opening * (0.16 * outer - 0.103 + 0.037 * pair)
                + m.windup * (0.21 * outer - 0.058)
                + peel * (0.066 + 0.049 * lift),
            opening * (0.145 * (1. - outer) + 0.058 * pair + 0.13 * m.dive) + 0.086 * peel,
        );
        let normal = Vec3::Z.lerp(Vec3::Y, m.scatter);
        let twist = normal * (0.014 * lift + 0.021 * turn + 0.027 * pair * peel);
        Vane {
            sweep: self.frame.dir(sweep) * length.powi(2),
            twist: self.frame.dir(twist) * length,
        }
    }

    pub(super) fn plumage(&self, mesh: &mut Mesh) {
        let dye = self.mot.dye();
        let glazed = self.mot.outfit.mantle == 1;
        let woven = self.mot.outfit.mantle == 2;
        for (row, quills, length, light, dark) in [
            (0, 10, 1., dye.quill, dye.shade),
            (1, 8, 0.62, dye.sheen, dye.fold),
            (2, 6, 0.35, dye.shoulder, dye.main),
        ] {
            let count = if woven { quills / 2 } else { quills };
            for i in 0..count {
                let u = (i as f32 + 0.5) / count as f32;
                let rise = row as f32 * 0.023;
                let pair = if i % 2 == 0 { 1. } else { -1. };
                let mut vane = self.vane(u, length, pair);
                if self.mot.cut.revised {
                    self.flex(&mut vane, u, length, pair);
                }
                if glazed {
                    // The ceramic ferrule resists twisting and weighs on
                    // a folded wing. The wrist still leads the same turn.
                    vane.twist *= 0.36;
                    vane.sweep -= Vec3::Y * (0.039 * length * (1. - self.mot.scatter));
                } else if woven {
                    let wave = self.mot.wind(u * 4.1 + row as f32);
                    vane.sweep += self.frame.dir(Vec3::Y) * (0.076 * length * wave);
                    vane.twist *= 1.45;
                }
                let span = length
                    * if woven {
                        0.98 + 0.018 * pair
                    } else {
                        0.96 + 0.04 * pair
                    };
                // The three rows unpick from the collar to the tips. On
                // return each group can close its own row out of order.
                let fold = self.mot.scatter - (0.20 + 0.52 * u + rise);
                let stitch = 1. - smoothstep(0., 0.24, fold.abs());
                let loose = if self.mot.settled[row] {
                    0.
                } else if self.mot.cut.revised {
                    stitch.max(self.mot.petals[row] * (1. - self.mot.scatter))
                } else {
                    stitch
                };
                let rake = 0.106 * 4. * u * (1. - u);
                let station = |along: f32, width: f32| {
                    let v = along * span * (1. - 0.17 * loose);
                    let w = width * (1. - 0.53 * loose * along) / count as f32;
                    let center = u + along * along * rake;
                    let ridge = if woven {
                        0.052
                    } else {
                        0.015 + 0.004 * row as f32
                    };
                    let spine = rise + ridge * width;
                    let flex = smoothstep(0.28, 1., along);
                    let edge = |at, loft, side| {
                        let point = self.point(at, v, loft);
                        let deflection = (vane.sweep + vane.twist * side) * flex;
                        over_street(point + deflection, 0.02, 0.08)
                    };
                    [
                        edge(center - w, rise, -1.),
                        edge(center, spine, 0.),
                        edge(center + w, rise, 1.),
                    ]
                };
                let gilt = (i + row) % 3 == 0 || i == count - 1;
                // The same travelling glint announces the draw on all
                // three mantles, along the binding or the tip itself.
                let catch = if gilt {
                    // A turning fold catches the lanterns. A quick recall
                    // runs the light back to the collar at the actual split.
                    let sheen = 1. - smoothstep(0., 0.19, fold.abs());
                    smoothstep(0.22 * u, 0.75 + 0.25 * u, self.mot.windup).max(sheen * 0.86)
                } else {
                    0.
                };
                let mut base = station(0., 0.49);
                let spread = self.mot.scatter + self.mot.windup * 0.63;
                let cuts = if woven {
                    [(0.34, 0.54), (0.67, 0.52), (0.84, 0.50)]
                } else {
                    [
                        (0.34, 0.60),
                        (0.68, 0.54 - 0.06 * spread),
                        (0.84, 0.39 - 0.1 * spread),
                    ]
                };
                for (band, (along, width)) in cuts.into_iter().enumerate() {
                    if band == 2 && (glazed || woven) {
                        break;
                    }
                    let next = station(along, width);
                    for face in 0..2 {
                        let color = if (face == 0) == (self.side > 0.) {
                            light
                        } else {
                            dark
                        };
                        let corners = [base[face], base[face + 1], next[face + 1], next[face]];
                        let seam = if band == 1 { stitch * stitch } else { 0. };
                        let color = mix(
                            color,
                            if self.mot.settled[row] {
                                0x7cffe3
                            } else {
                                0xffbf55
                            },
                            seam * 0.84,
                        );
                        let glow = 0.06 + seam * 0.65;
                        if row == 1 && gilt && band == 1 {
                            // A single stitch crosses the moving central fold.
                            let span = if face == 0 { [0, 128] } else { [128, 255] };
                            mesh.letter(corners, color, glow, b'v', span);
                        } else {
                            let [a, b, c, d] = corners;
                            mesh.quad(a, b, c, d, color, glow);
                        }
                    }
                    base = next;
                }
                if glazed {
                    ferrule(
                        mesh,
                        base,
                        station(0.75, 0.52),
                        station(0.89, 0.43),
                        station(1., 0.14),
                        catch,
                    );
                    continue;
                }
                if woven {
                    // A pleated hem, wide to its end and cut diagonally,
                    // with a single print across both faces of each fold.
                    let old = mesh.material;
                    mesh.material = Material::Silk;
                    let glyph = b"~wv~"[i % 4];
                    for (band, (length, width, colors)) in [
                        (0.715, 0.51, [GOLD_RICH, GOLD_DARK]),
                        (0.89, 0.50, [dye.shoulder, dye.sheen]),
                        (0.95, 0.49, [0xe6c4be, 0xb78697]),
                        (1., 0.47, [dye.fold, INK_DEEP]),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let next = station(length, width);
                        let glow = if band == 0 { 0.26 + 0.73 * catch } else { 0.21 };
                        for face in 0..2 {
                            let p = [base[face], base[face + 1], next[face + 1], next[face]];
                            if band == 1 {
                                let span = if face == 0 { [0, 128] } else { [128, 255] };
                                mesh.letter(p, colors[face], 0.24, glyph, span);
                            } else {
                                let [a, b, c, d] = p;
                                mesh.quad(a, b, c, d, colors[face], glow);
                            }
                        }
                        base = next;
                    }
                    mesh.material = old;
                    continue;
                }
                let tip = over_street(self.point(u + rake, span, rise) + vane.sweep, 0.02, 0.08);
                let (a, b, glow) = if gilt {
                    (GOLD_BRIGHT, GOLD_RICH, 0.4 + 0.73 * catch)
                } else {
                    (light, dark, 0.07)
                };
                mesh.tri(base[0], base[1], tip, a, glow);
                mesh.tri(base[1], base[2], tip, b, glow);
            }
        }
        if glazed || woven {
            self.shoulder(mesh, glazed);
        }
    }

    // The outside turn of the mantle wraps over the arm. The pieces move
    // with the leading edge, clear of the three columns of live beetles.
    fn shoulder(&self, mesh: &mut Mesh, glazed: bool) {
        let frame = self.frame;
        let dye = self.mot.dye();
        let out = frame.dir(Vec3::X) * self.side;
        let up = frame.dir(Vec3::Y);
        let face = frame.dir(Vec3::NEG_Z);
        let fold = 1. - self.mot.scatter;
        // Fold the near stack against the upper arm as the wrist clears
        // a loose bell. In flight the wing itself carries the gesture.
        let cast = self.mot.response.cast(self.side) * fold;
        for i in 0..3 {
            let row = i as f32;
            let root = self.point(0.79 + 0.061 * row, 0.13 * row, 0.022);
            let wind = self.mot.wind(0.69 * row + 0.43 * self.side);
            let span = (0.195 + 0.031 * row) * (1. - 0.78 * cast);
            let drop = if glazed { 0.053 } else { 0.132 - 0.061 * wind };
            let end = self.point(1., 0.16 + 0.17 * row, 0.018)
                + out * span * (0.67 + 0.33 * fold)
                + up * ((0.031 - drop) * fold - 0.053 * row - 0.105 * cast)
                + face * (fold * 0.12);
            let section = |t: f32, width: f32| {
                let arch = 4. * t * (1. - t);
                let axis = face * (0.127 * fold + 0.063) - up * (0.047 + 0.03 * t);
                let mid = root.lerp(end, t) + up * (0.09 * arch);
                [
                    mid - axis * width,
                    mid + up * (0.037 * width),
                    mid + axis * width,
                ]
                .map(|v| over_street(v, 0.032, 0.08))
            };
            let a = section(0., 0.14);
            let b = section(0.27, 0.67);
            for j in 0..2 {
                mesh.quad(a[j], a[j + 1], b[j + 1], b[j], dye.main, 0.09);
            }
            if glazed {
                ferrule(
                    mesh,
                    b,
                    section(0.38, 0.72),
                    section(0.69, 0.57),
                    section(1., 0.067),
                    smoothstep(0.23, 1., self.mot.windup),
                );
            } else {
                let old = mesh.material;
                mesh.material = Material::Silk;
                let mut last = b;
                for (t, w, light, dark) in [
                    (0.67, 0.58, dye.sheen, dye.shoulder),
                    (0.73, 0.54, GOLD_DARK, GOLD_RICH),
                    (0.89, 0.36, 0x995c7f, 0xc899a9),
                    (1., 0.072, INK_DEEP, dye.shade),
                ] {
                    let next = section(t, w);
                    mesh.quad(last[0], last[1], next[1], next[0], light, 0.22);
                    mesh.quad(last[1], last[2], next[2], next[1], dark, 0.27);
                    last = next;
                }
                mesh.material = old;
            }
        }
    }
}

// A cool blue line in the white glaze separates these blunt tips from
// the movable beetles, which have jade shells and a gold central split.
fn ferrule(
    mesh: &mut Mesh,
    base: [Vec3; 3],
    lip: [Vec3; 3],
    belly: [Vec3; 3],
    tip: [Vec3; 3],
    catch: f32,
) {
    let old = mesh.material;
    for i in 0..2 {
        mesh.quad(
            base[i],
            base[i + 1],
            lip[i + 1],
            lip[i],
            if i == 0 { GOLD_RICH } else { GOLD_DARK },
            0.26 + 0.73 * catch,
        );
        mesh.material = Material::Porcelain;
        let span = if i == 0 { [0, 128] } else { [128, 255] };
        let c = if i == 0 { 0xb9c8dc } else { IVORY_MAIN };
        mesh.letter(
            [lip[i], lip[i + 1], belly[i + 1], belly[i]],
            c,
            0.19,
            b'o',
            span,
        );
        let a = belly[i].lerp(tip[i], 0.38);
        let b = belly[i + 1].lerp(tip[i + 1], 0.38);
        mesh.quad(belly[i], belly[i + 1], b, a, 0x315c89, 0.15);
        mesh.quad(a, b, tip[i + 1], tip[i], c, 0.31);
        mesh.material = old;
    }
}

// Two folded tails travel up the back of the shins as the body lifts.
// Once the feet disappear the same panels steer as a forked tail. On the
// way home they part in time for the first step, even with late birds.
pub(super) fn train(mesh: &mut Mesh, rig: &Rig, mot: &Motion) {
    let show = smoothstep(0.05, 0.45, mot.scatter);
    if show <= 0.001 {
        return;
    }
    // The flight simulation has already eased the split. Use its whole
    // interval on a diving recall to keep the long tips with the ankles.
    let fly = mot.scatter;
    let dye = mot.dye();
    let trail = rig.yaw_frame.dir(Vec3::Z);
    let right = rig
        .yaw_frame
        .dir(Vec3::X)
        .lerp(rig.mantle.dir(Vec3::X), fly);
    let up = trail.lerp(rig.mantle.dir(Vec3::Y), fly);
    for (leg, side) in rig.legs.into_iter().zip([-1., 1.]) {
        let hip = leg.hip + trail * 0.11;
        let anchor = rig.mantle.point(Vec3::new(side * 0.048, -0.09, 0.11));
        let base = hip.lerp(anchor, fly);
        for (i, vane) in [-1., 0., 1.].into_iter().enumerate() {
            let kick = 0.052 * mot.wind(0.61 * vane + side) - 0.12 * side * mot.bank;
            let shin = leg.ankle + trail * 0.17 - Vec3::Y * (0.19 + 0.065 * vane);
            let tail = rig.mantle.point(Vec3::new(
                side * (0.148 + 0.088 * vane) - 0.16 * mot.bank,
                -0.32 - 0.12 * vane + kick + 0.14 * mot.dive,
                0.92 + 0.25 * vane + 0.13 * mot.air_speed,
            ));
            let tip = base.lerp((shin + right * (0.084 * side * vane)).lerp(tail, fly), show);
            let point = |t: f32, dx: f32, dy: f32| {
                let arc = t * (1. - t) * 4.;
                let center = base.lerp(tip, t)
                    + trail * ((1. - fly) * 0.12 * arc * show)
                    + up * ((0.045 * arc - 0.029 * vane * t) * show);
                over_street(center + (right * dx + up * dy) * show, 0.02, 0.11)
            };
            let station = |t, w: f32| [point(t, -w, 0.), point(t, 0., 0.017), point(t, w, 0.)];
            let mut last = station(0., 0.023);
            for (t, width) in [(0.38, 0.075), (0.72, 0.061), (0.88, 0.042)] {
                let next = station(t, width);
                mesh.quad(last[0], last[1], next[1], next[0], dye.shade, 0.035);
                mesh.quad(last[1], last[2], next[2], next[1], dye.main, 0.055);
                last = next;
            }
            let end = point(1., 0., 0.);
            let (dark, light) = if i == 2 {
                (GOLD_DARK, GOLD_RICH)
            } else {
                (dye.shade, dye.sheen)
            };
            mesh.tri(last[0], last[1], end, dark, 0.14);
            mesh.tri(last[1], last[2], end, light, 0.25);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_primaries_open_while_the_inside_wing_folds_back() {
        let mut mesh = Mesh::default();
        let mut spread = |side, bank| {
            let pose = Pose {
                feet: Vec3::Y,
                speed: 19.,
                time: 0.52,
                airborne: 1.,
                scatter: 1.,
                bank,
                ..super::super::tests::sample()
            };
            let mot = Motion::from_pose(&pose);
            let wing = Wing {
                frame: Frame::new(pose.feet, Quat::IDENTITY),
                side,
                mot: &mot,
            };
            mesh.vertices.clear();
            wing.plumage(&mut mesh);
            mesh.vertices
                .iter()
                .map(|v| v.position[0] * side)
                .fold(0., f32::max)
        };
        for side in [-1., 1.] {
            let level = spread(side, 0.);
            let outside = spread(side, 0.76 * side);
            let inside = spread(side, -0.76 * side);
            assert!((1.42..1.65).contains(&level), "level pinion {level}");
            assert!(outside > level + 0.10, "outside span {outside}");
            assert!(inside < level - 0.34, "inside span {inside}");
        }
    }
}

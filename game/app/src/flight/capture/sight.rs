//! Compare the exact same geometry under the inspection and chase lenses.
//! Surfaces the Saint can stand on must never open holes in front of the feet.
use super::{Frame, Mesh, Pose, Result, Session, Sheet, View};
use crate::flight::ink::Material;
use glam::{Vec3, vec3};

impl Sheet {
    pub(super) fn check_sight(&mut self) -> Result<()> {
        let eye = vec3(0., 1.2, 4.);
        let v = View {
            eye,
            aim: vec3(0., 0.35, 0.),
            fov: 59f32.to_radians(),
            aspect: 16. / 9.,
        };
        let s = Session::default();
        let p = Pose {
            feet: Vec3::ZERO,
            ..Default::default()
        };
        let solid = |m: &mut Mesh| {
            let corner = |x, y| vec3(x, y, 2.);
            m.quad(
                corner(-0.6, 0.67),
                corner(0.6, 0.67),
                corner(0.6, 1.4),
                corner(-0.6, 1.4),
                0xe34121,
                1.1,
            );
        };
        let mut changes = [0; 4];
        for (index, changed) in changes.iter_mut().enumerate() {
            let mut m = Mesh::default();
            match index {
                0 | 1 => {
                    let at = |x, z| vec3(x, 0.025, z);
                    m.guardian(|m| {
                        m.quad(
                            at(-2., 1.2),
                            at(2., 1.2),
                            at(2., 3.),
                            at(-2., 3.),
                            0xd79f4c,
                            if index == 0 { -3. } else { 0.2 },
                        )
                    });
                }
                2 => {
                    m.material = Material::Chime;
                    solid(&mut m);
                }
                _ => m.guardian(solid),
            }
            let mut paint = |inspection| {
                let mut frame = Frame::new(s.world(), p, v, &m, &self.hud);
                frame.effects.inspection = inspection;
                frame.effects.bloom = false;
                frame.effects.reflections = false;
                self.renderer
                    .frame(&self.gpu, self.output.destination(), frame);
                self.pixels()
            };
            let live = paint(false)?;
            let still = paint(true)?;
            *changed = live
                .chunks_exact(4)
                .zip(still.chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
        }
        let [water, deck, gilding, horn] = changes;
        let reading = format!(
            "Water {water}, deck {deck}, gilding {gilding}, obstructing horn {horn} pixels."
        );
        if water + deck + gilding != 0 || horn < 10_000 {
            return Err(format!("Sight line failed. {reading}").into());
        }
        eprintln!("PASS Sight line. {reading}");
        self.check_full_fade(
            &s,
            p,
            View {
                aim: vec3(0., 1.2, 0.),
                ..v
            },
        )?;
        self.check_mirror(&s, p)?;
        self.check_lanterns(&s, p)?;
        self.check_inner_pier()
    }

    // Turn the lens round inside every lantern on the rails and the piers.
    // None may fill the frame, and all must stay whole for the inspection
    // lens and from across the square.
    fn check_lanterns(&mut self, s: &Session, p: Pose) -> Result<()> {
        use crate::flight::{court, districts};
        let mut centers: Vec<Vec3> = Vec::new();
        for mesh in [court::build(), districts::bake(None)] {
            // Each is drawn in one go and its paper has a hundred faces.
            let faces = mesh.apart().0.vertices;
            let paper: Vec<Vec3> = faces
                .chunks_exact(3)
                .filter(|f| f[0].glow > 2.)
                .map(|f| f.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() / 3.)
                .collect();
            centers.extend(paper.chunks(100).map(|c| c.iter().sum::<Vec3>() / 100.));
        }
        if centers.len() < 20 {
            return Err(format!("Lantern fade failed. Found {} lanterns.", centers.len()).into());
        }
        let mesh = Mesh::default();
        let mut paint = |eye: Vec3, aim: Vec3, inspection| {
            let v = View {
                eye,
                aim,
                fov: 59f32.to_radians(),
                aspect: 16. / 9.,
            };
            let mut frame = Frame::new(s.world(), p, v, &mesh, &self.hud);
            frame.effects.inspection = inspection;
            frame.effects.bloom = false;
            frame.effects.reflections = false;
            self.renderer
                .frame(&self.gpu, self.output.destination(), frame);
            self.pixels()
        };
        let lit = |image: &[u8]| {
            let bright = image.chunks_exact(4).filter(|c| c[0].max(c[2]) > 190);
            bright.count() * 400 / image.len()
        };
        let (mut most, mut whole) = (0, 100);
        for &c in &centers {
            for turn in 0..4 {
                let way = glam::Quat::from_rotation_y(turn as f32 * 1.571) * Vec3::Z;
                most = most.max(lit(&paint(c, c + way, false)?));
                whole = whole.min(lit(&paint(c, c + way, true)?));
            }
        }
        let far = centers[0] - centers[0].with_y(0.).normalize() * 4.;
        let kept = paint(far, centers[0], false)? == paint(far, centers[0], true)?;
        let reading = format!(
            "{} lanterns, {most}% of a frame lit from inside one, {whole}% when inspected, kept from afar {kept}.",
            centers.len()
        );
        if most > 45 || whole < 75 || !kept {
            return Err(format!("Lantern fade failed. {reading}").into());
        }
        eprintln!("PASS Lantern fade. {reading}");
        Ok(())
    }

    // A horn inside the lens clearance must leave both the city and a
    // white card behind it intact, even if the card is drawn later.
    // Exclude their shadows and bloom so the cleared image is exact.
    fn check_full_fade(&mut self, s: &Session, p: Pose, v: View) -> Result<()> {
        let card = |m: &mut Mesh| {
            let corner = |x, y| vec3(x, y, 1.5);
            m.quad(
                corner(-0.65, 0.6),
                corner(0.65, 0.6),
                corner(0.65, 1.8),
                corner(-0.65, 1.8),
                0xf0fdff,
                1.,
            );
        };
        let horn = |m: &mut Mesh| {
            let corner = |x, y| vec3(x, y, 3.);
            m.quad(
                corner(-0.23, 1.),
                corner(0.23, 1.),
                corner(0.23, 1.4),
                corner(-0.23, 1.4),
                0xd1410a,
                1.,
            );
        };
        let faded = |m: &mut Mesh| m.guardian(horn);
        let mut paint = |layers: &[&dyn Fn(&mut Mesh)]| {
            let mut mesh = Mesh::default();
            mesh.finish_casters();
            for layer in layers {
                layer(&mut mesh);
            }
            let mut frame = Frame::new(s.world(), p, v, &mesh, &self.hud);
            frame.effects.bloom = false;
            frame.effects.reflections = false;
            self.renderer
                .frame(&self.gpu, self.output.destination(), frame);
            self.pixels()
        };
        for backdrop in [true, false] {
            let background = |m: &mut Mesh| {
                if backdrop {
                    card(m)
                }
            };
            let reference = paint(&[&background])?;
            let changed = |image: &[u8]| {
                reference
                    .chunks_exact(4)
                    .zip(image.chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count()
            };
            let visible = changed(&paint(&[&horn, &background])?);
            let before = changed(&paint(&[&faded, &background])?);
            let after = changed(&paint(&[&background, &faded])?);
            let reading = format!(
                "White card {backdrop}, solid horn {visible} changed pixels, faded {before} before and {after} after."
            );
            if visible < 10_000 || before != 0 || after != 0 {
                return Err(format!("Full fade failed. {reading}").into());
            }
            eprintln!("PASS Full fade. {reading}");
        }
        // A partial cut interleaves kept and discarded samples in the
        // same GPU quad. The white card must show through in either order.
        let card = |m: &mut Mesh| {
            let corner = |x, y| vec3(x, y, -0.5);
            m.quad(
                corner(-1.2, 0.1),
                corner(1.2, 0.1),
                corner(1.2, 2.3),
                corner(-1.2, 2.3),
                0xf0fdff,
                1.,
            );
        };
        let white = paint(&[&card])?;
        for (name, z) in [("player", 3.6), ("hoop", 0.56), ("horn", 0.13)] {
            let panel = |m: &mut Mesh| {
                let point = |x, y| vec3(x, 1.2 + y, z);
                let d = (4. - z) * 0.19;
                m.quad(
                    point(-d, -d),
                    point(d, -d),
                    point(d, d),
                    point(-d, d),
                    0xd1410a,
                    1.,
                );
            };
            let cut = |m: &mut Mesh| match name {
                "player" => {
                    m.player = true;
                    panel(m);
                    m.player = false;
                }
                "hoop" => m.hoop(panel),
                _ => m.guardian(panel),
            };
            let solid = paint(&[&panel, &card])?;
            let first = paint(&[&cut, &card])?;
            let last = paint(&[&card, &cut])?;
            let changed = |image: &[u8]| {
                white
                    .chunks_exact(4)
                    .zip(image.chunks_exact(4))
                    .filter(|(a, b)| a[2].saturating_sub(b[2]) > 60)
                    .count()
            };
            let visible = changed(&solid);
            let partial = changed(&first);
            let reading = format!(
                "{name} shows {partial} of {visible} red pixels, order stable {}.",
                first == last
            );
            if first != last || partial < 1000 || visible < partial + 1000 {
                return Err(format!("Partial fade failed. {reading}").into());
            }
            eprintln!("PASS Partial fade. {reading}");
        }
        Ok(())
    }

    // A lamp should leave a mark in the paving even when a submerged
    // panel would block it from the mirror camera. Keep the lamp's own
    // shadow and bloom out of the comparison.
    fn check_mirror(&mut self, s: &Session, p: Pose) -> Result<()> {
        let v = View {
            eye: vec3(0., 2., 6.),
            aim: vec3(0., 0., 0.),
            fov: 60f32.to_radians(),
            aspect: 16. / 9.,
        };
        let mut paint = |lamp, submerged, reflections, reference| {
            let mut m = Mesh::default();
            m.finish_casters();
            let mut panel = |bottom, top, z, color| {
                m.quad(
                    vec3(-2., bottom, z),
                    vec3(2., bottom, z),
                    vec3(2., top, z),
                    vec3(-2., top, z),
                    color,
                    1.3,
                );
            };
            if submerged {
                panel(-1.99, -0.05, 4., 0x0de8ff);
            }
            if lamp {
                panel(0.25, 3., 0., 0xff2904);
            }
            let mut f = Frame::new(s.world(), p, v, &m, &self.hud);
            f.effects.bloom = false;
            f.effects.reflections = reflections;
            if reference {
                self.renderer
                    .coverage_reference(&self.gpu, self.output.destination(), f);
            } else {
                self.renderer.frame(&self.gpu, self.output.destination(), f);
            }
            self.pixels()
        };
        let wet = paint(true, false, true, false)?;
        // Only the reflection can reach the bottom third of this composition.
        let floor = |a: &[u8], b: &[u8]| {
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .skip(a.len() / 4 * 2 / 3)
                .filter(|(a, b)| a[0].abs_diff(b[0]) > 8)
                .count()
        };
        let reflected = floor(&wet, &paint(false, false, true, false)?);
        let dry = floor(
            &paint(true, false, false, false)?,
            &paint(false, false, false, false)?,
        );
        let covered = paint(true, true, true, false)?;
        let reference = paint(true, false, true, true)?;
        let error = wet
            .iter()
            .zip(reference)
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or_default();
        let reading = format!(
            "Mirror lamp {reflected} floor pixels, dry contrast {dry}, solid path error {error}."
        );
        if reflected < 1_000 || dry != 0 || wet != covered || error > 3 {
            return Err(format!("Mirror or solid print failed. {reading}").into());
        }
        eprintln!("PASS {reading}");
        Ok(())
    }

    // Freeze a dive just before touchdown under the carp arch.
    // The lacquer trim lies between the eye and the head here. The chase
    // lens must reveal the porcelain beneath it, even in the final print.
    fn check_inner_pier(&mut self) -> Result<()> {
        use cf_gameplay::flight::{
            ceremony::Lesson,
            journey::{Place, Progress},
        };
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Canal,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            ..Default::default()
        });
        let p = Pose {
            feet: vec3(4.73, 0.234, 1.963),
            yaw: 0.547,
            gait_speed: 5.85,
            ..Pose::default()
        };
        let view = View {
            eye: vec3(4.92, 2.998, 2.089),
            aim: vec3(4.773, 2.012, 2.009),
            fov: 1.025,
            aspect: 16. / 9.,
        };
        super::scene::animate(&mut self.moving, s.world(), p, view);
        let mut paint = |inspection| -> Result<usize> {
            let mut frame = Frame::new(s.world(), p, view, &self.moving, &self.hud);
            frame.effects.inspection = inspection;
            self.renderer
                .frame(&self.gpu, self.output.destination(), frame);
            let width = self.output.texture().width() as usize;
            let height = self.output.texture().height() as usize;
            Ok(self
                .pixels()?
                .chunks_exact(4)
                .enumerate()
                .filter(|(i, pixel)| {
                    let (x, y) = (i % width, i / width);
                    x.abs_diff(width / 2) < width / 8
                        && y.abs_diff(height / 2) < height / 5
                        && pixel[..3].iter().all(|&c| c > 175)
                })
                .count())
        };
        let chase = paint(false)?;
        let still = paint(true)?;
        let reading =
            format!("Porcelain under the pier, {chase} chase pixels and {still} in inspection.");
        if chase < still + 3_000 {
            return Err(format!("Mask obscured. {reading}").into());
        }
        eprintln!("PASS {reading}");
        Ok(())
    }
}

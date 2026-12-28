//! Offscreen checks use the same renderer as the window. Everything stays inside
//! target/flight. The stills show both the live route and fixed camera studies.
pub(in crate::flight) mod bats;
mod controls;
mod gallery;
#[cfg(test)]
mod guidance;
mod night;
pub(in crate::flight) mod outing;
pub(in crate::flight) mod rival;
mod sight;
mod styles;
use super::{
    Result,
    camera::View,
    court,
    gpu::{self, CAPTURE, Frame, Metal, Renderer},
    hud::Hud,
    input::Action,
    mesh::Mesh,
    panel::Panel,
    rehearsal::Rehearsal,
    route, scene,
    session::Session,
    sound::{Cue, Score},
};
use cf_gameplay::flight::{DT, Input, Pose};
use cf_runtime::readback::{Output, write_png};
use glam::Vec2;
#[cfg(test)]
use glam::Vec3;
pub(in crate::flight) use night::{
    MouseLine, aim, benchmark, feed, film, frame_profile, lens, stills_only,
};
use std::{
    fs,
    io::{BufWriter, IsTerminal, Write},
    path::Path,
    time::Instant,
};
pub(in crate::flight) use styles::{Pilot, styles_film};
use wgpu as w;
use winit::keyboard::KeyCode as Key;

enum LightCheck {
    Bell,
    Foot,
    Foil(super::comparison::Style),
}

struct Sheet {
    gpu: Metal,
    renderer: Renderer,
    output: Output,
    moving: Mesh,
    hud: Hud,
}
impl Sheet {
    fn resize(&mut self, width: u32, height: u32) {
        let (w, h) = gpu::render_size(width, height);
        self.renderer.resize(&self.gpu, w, h);
        self.output = Output::new(&self.gpu, width, height);
    }
    fn create(width: u32, height: u32) -> Result<Self> {
        let gpu = Metal::connect(&w::Instance::default(), None)?;
        let hud = Hud::new()?;
        let fixed = court::build();
        let info = gpu.adapter.get_info();
        eprintln!(
            "{} via {:?}, {} static triangles, {width}x{height}",
            info.name,
            info.backend,
            fixed.vertices.len() / 3
        );
        let renderer = Renderer::new(&gpu, CAPTURE, width, height, &fixed, &hud)?;
        let output = Output::new(&gpu, width, height);
        Ok(Self {
            gpu,
            renderer,
            output,
            moving: Mesh::moving(),
            hud,
        })
    }
    // Both sides of the dynamic upload grow on demand and never shrink.
    fn moving_capacity(&self) -> (usize, u64) {
        let cpu = self.moving.vertices.capacity() * size_of::<super::mesh::Vertex>()
            + self.moving.marks.capacity() * size_of::<super::mesh::Mark>();
        (
            cpu,
            self.renderer.moving_bytes() + self.renderer.mark_bytes(),
        )
    }
    fn render(&mut self, s: &Session, p: Pose, v: View) {
        let world = s.world();
        scene::animate(&mut self.moving, world, p, v);
        self.hud.draw(s, p, v, s.want_mouse, false);
        self.renderer.frame(
            &self.gpu,
            self.output.destination(),
            Frame::new(world, p, v, &self.moving, &self.hud),
        );
    }
    // Only the cold draw can expose a late upload of the constant light
    // matrix. Also exercise reuse with intervening frames still queued.
    fn check_uploads(&mut self) -> Result<()> {
        let mut s = Session::default();
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        self.render(&s, p, v);
        let cold = self.pixels()?;
        let mut moving = Session::default();
        for frame in 0..12 {
            moving.check_frame(frame);
            let (pose, view) = moving.advance(1. / 60., ASPECT, |_, _, _| {});
            self.render(&moving, pose, view);
        }
        if self.pixels()? == cold {
            return Err("The intervening uploads did not change the frame".into());
        }
        self.render(&s, p, v);
        if self.pixels()? != cold {
            return Err("The first and reused frame disagree after streaming geometry".into());
        }
        eprintln!("PASS First and reused frames match after 12 moving frames.");
        Ok(())
    }

    // Run last so the deliberate growth cannot mask a capacity regression
    // on the real routes. Put every visible vertex beyond the old buffers.
    fn check_upload_growth(&mut self) -> Result<()> {
        let mut s = Session::default();
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        self.render(&s, p, v);
        let reference = self.pixels()?;
        let world = self.renderer.moving_bytes();
        let labels = self.renderer.caption_bytes();
        let marks = self.renderer.mark_bytes();
        fn pad<T: Copy>(vertices: &mut Vec<T>, bytes: u64) -> Result<()> {
            let first = *vertices.first().ok_or("Missing visible upload geometry")?;
            let skip = (bytes as usize / size_of::<T>() + 1).next_multiple_of(3);
            // Coincident corners make invisible triangles without changing draw order.
            vertices.resize(vertices.len() + skip, first);
            vertices.rotate_right(skip);
            Ok(())
        }
        let mut large = Mesh::default();
        let (casters, rest) = self
            .moving
            .vertices
            .split_at(self.moving.shadow_count() as usize);
        large.vertices.extend_from_slice(casters);
        pad(&mut large.vertices, gpu::UPLOAD_BYTES)?;
        large.finish_casters();
        large.vertices.extend_from_slice(rest);
        // Prepend degenerate instances to force the separate mark stream to grow.
        let mut blank = *self
            .moving
            .marks
            .first()
            .ok_or("Missing weather instances")?;
        blank.corners = [[0.; 3]; 3];
        large
            .marks
            .resize(marks as usize / size_of::<super::mesh::Mark>() + 1, blank);
        large.marks.extend_from_slice(&self.moving.marks);
        pad(&mut self.hud.vertices, labels)?;
        self.renderer.frame(
            &self.gpu,
            self.output.destination(),
            Frame::new(s.world(), p, v, &large, &self.hud),
        );
        if self.renderer.moving_bytes() <= world
            || self.renderer.caption_bytes() <= labels
            || self.renderer.mark_bytes() <= marks
            || self.pixels()? != reference
        {
            return Err("Oversized geometry and lettering did not survive buffer growth".into());
        }
        self.render(&s, p, v);
        if self.pixels()? != reference {
            return Err("The first normal frame after buffer growth changed".into());
        }
        eprintln!("PASS Oversized and normal uploads both matched the reference.");
        Ok(())
    }
    // The second draw changes just one uniform. This catches a shader
    // which still compiles but drops either the world light or wet contact.
    fn check_accent(&mut self, s: &Session, p: Pose, v: View, check: LightCheck) -> Result<()> {
        self.render(s, p, v);
        let lit = self.pixels()?;
        let mut frame = Frame::new(s.world(), p, v, &self.moving, &self.hud);
        let (name, floor) = match check {
            LightCheck::Bell => {
                frame.accent.tint = [0.; 4];
                ("Bell contact".to_owned(), 800)
            }
            LightCheck::Foot => {
                frame.accent.ripples = [[0.; 4]; 3];
                ("Wet footfall".to_owned(), 80000)
            }
            LightCheck::Foil(style) => {
                frame.accent.foil = [0.; 4];
                (format!("{} foil", style.name()), 25000)
            }
        };
        self.renderer
            .frame(&self.gpu, self.output.destination(), frame);
        let dry = self.pixels()?;
        let changed = lit
            .chunks_exact(4)
            .zip(dry.chunks_exact(4))
            .filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 5))
            .count();
        let total = lit.len() / 4;
        if changed <= (total / floor).max(2) {
            return Err(
                format!("{name} not visible in the Printed output: {changed}/{total}").into(),
            );
        }
        eprintln!("PASS {name} affected {changed}/{total} pixels.");
        Ok(())
    }

    fn pixels(&self) -> Result<Vec<u8>> {
        self.output.pixels(&self.gpu)
    }
    fn save(&mut self, path: &str, s: &Session, p: Pose, v: View) -> Result<()> {
        self.render(s, p, v);
        let bytes = self.pixels()?;
        let path = Path::new("target/flight").join(path);
        let mut dark = 0;
        let mut bright = 0;
        for pixel in bytes.chunks_exact(4) {
            dark += usize::from(pixel[0] < 80);
            bright += usize::from(pixel[0] > 180);
        }
        let count = bytes.len() / 4;
        if dark < count / 200 || bright < count / 3000 {
            return Err(format!(
                "{} has an unexpected exposure ({dark} dark, {bright} light)",
                path.display()
            )
            .into());
        }
        let (width, height) = (
            self.output.texture().width(),
            self.output.texture().height(),
        );
        write_png(&path, width, height, &bytes)?;
        eprintln!(
            "{}    feet {:.1}    {} chimes    {} moving triangles",
            path.display(),
            p.feet,
            s.game.chimes.count_ones(),
            self.moving.vertices.len() / 3 + self.moving.marks.len()
        );
        Ok(())
    }
}
const ASPECT: f32 = 16. / 9.;
fn at(s: &mut Session) -> View {
    s.camera
        .update(s.game.pose, &s.game.court, ASPECT, DT, false)
}
fn move_frame(s: &mut Session, input: Input) -> View {
    let e = s.game.step(input);
    s.wake.step(s.game.pose, e);
    at(s)
}
fn climb(input_tick: usize) -> Input {
    Input {
        movement: Vec2::Y,
        launch: input_tick == 54,
        held: (54..272).contains(&input_tick),
        lift: match input_tick {
            54..=65 | 90..=149 => 1.,
            208..=245 => -1.,
            _ => 0.,
        },
        ..Input::default()
    }
}

// Exercise the actual switch path. A failed toggle must not pass just because
// the frame can be reproduced with every setting left at its default.
fn check_picture(sheet: &mut Sheet, s: &mut Session, v: View) -> Result<()> {
    s.hidden = true;
    sheet.render(s, s.game.pose, v);
    let original = sheet.pixels()?;
    for key in [Key::KeyB, Key::KeyL, Key::KeyV, Key::KeyP] {
        s.pause(true);
        s.panel = Panel::Picture;
        s.key(key, true);
        s.pause(false);
        sheet.render(s, s.game.pose, v);
        let off = sheet.pixels()?;
        if off == original {
            return Err(format!("No visible response to {key:?}").into());
        }
        if key == Key::KeyV {
            // A lost mirror texture still changes the cold floor tint. Require
            // the actual warm shop windows to appear in the lower half.
            let floor = original.len() / 8;
            let warm = original
                .chunks_exact(4)
                .zip(off.chunks_exact(4))
                .skip(floor)
                .filter(|(on, off)| {
                    on[0].saturating_sub(off[0]) > 28 && on[1].saturating_sub(off[1]) > 14
                })
                .count();
            if warm * 100 < floor {
                return Err(format!(
                    "Wet mirror lost its lanterns: {warm}/{floor} warm reflections"
                )
                .into());
            }
            eprintln!("PASS Wet mirror. {warm}/{floor} warm reflections.");
        }
        s.pause(true);
        s.panel = Panel::Picture;
        s.key(key, true);
        s.pause(false);
    }
    sheet.render(s, s.game.pose, v);
    if sheet.pixels()? != original {
        return Err("Restoring light settings changed the Printed frame".into());
    }
    eprintln!("Four picture changes visible. Original Printed scene restored pixel for pixel.");
    s.hidden = false;
    Ok(())
}
fn exercise_stills(sheet: &mut Sheet) -> Result<()> {
    // Keep this path on actual inputs so a lucky authored shot cannot hide
    // a broken transition between the drill and the other exercises.
    let mut s = Session::default();
    let mut drill = Rehearsal::default();
    for tick in 0..route::TICKS {
        let (p, v, name) = drill.step(&mut s, tick, |_, _, _| {})?;
        if let Some(name) = name {
            sheet.save(&format!("{name}.png"), &s, p, v)?;
        }
    }
    s.key(Key::Digit1, true);
    s.key(Key::KeyI, true);
    for (index, name) in [
        "moment", "saint", "mask", "movement", "flock", "guardian", "bronze", "chime", "paper",
        "carp", "city",
    ]
    .into_iter()
    .enumerate()
    {
        if index != 0 {
            s.key(Key::KeyD, true);
        }
        if name == "movement" {
            for _ in 0..17 {
                s.advance(0.1, ASPECT, |_, _, _| {});
            }
        }
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        sheet.save(&format!("{name}.png"), &s, p, v)?;
    }
    s.key(Key::Escape, true);
    if s.inspect.is_some() || s.practice.is_some() || s.game.ticks > 0 {
        return Err("Inspection did not return to the unmodified exercise".into());
    }
    Ok(())
}
pub(in crate::flight) fn stills() -> Result<()> {
    fs::create_dir_all("target/flight")?;
    let mut sheet = Sheet::create(1600, 900)?;
    let mut s = Session::default();
    let first = at(&mut s);
    sheet.save("square.png", &s, s.game.pose, first)?;
    check_picture(&mut sheet, &mut s, first)?;
    for (panel, path) in [
        (Panel::Square, "pause.png"),
        (Panel::Picture, "picture.png"),
        (Panel::Controls, "controls.png"),
        (Panel::Listen, "sound.png"),
    ] {
        s.pause(true);
        s.panel = panel;
        sheet.save(path, &s, s.game.pose, first)?;
    }
    s.pause(false);
    let mut impact = None;
    for j in 0..480 {
        let v = move_frame(&mut s, climb(j));
        if j >= 272 && s.game.grounded() && impact.is_none() {
            impact = Some(j);
        }
        let path = match j {
            42 => "run.png",
            62 => "split.png",
            117 => "climb.png",
            155 => "above.png",
            228 => "dive.png",
            278 => "gather.png",
            294 => "return.png",
            _ if impact == j.checked_sub(5) && impact.is_some() => "landing.png",
            _ => continue,
        };
        sheet.save(path, &s, s.game.pose, v)?;
        if path == "landing.png" {
            break;
        }
    }
    if impact.is_none() {
        return Err("The flight study never reached the ground".into());
    }
    let mut low = Session::default();
    low.idle = 0.;
    for j in 0..181 {
        let v = move_frame(
            &mut low,
            Input {
                launch: j == 0,
                held: true,
                movement: Vec2::Y,
                ..Input::default()
            },
        );
        if j == 155 {
            sheet.save("under.png", &low, low.game.pose, v)?;
        }
        if j == 180 {
            sheet.save("exit.png", &low, low.game.pose, v)?;
        }
    }
    let mut trace = Session::default();
    trace.idle = 0.;
    for j in 0..550 {
        let v = route::step(&mut trace, |_, _, _| {});
        if j == 549 {
            sheet.save("bank.png", &trace, trace.game.pose, v)?;
        }
    }
    exercise_stills(&mut sheet)?;
    night::stills(&mut sheet)
}

pub(in crate::flight) fn measure() -> Result<()> {
    let mut sheet = Sheet::create(1920, 1080)?;
    let mut s = Session::default();
    for _ in 0..24 {
        let v = at(&mut s);
        sheet.render(&s, s.game.pose, v);
    }
    let _ = sheet.pixels()?;
    s.idle = 0.;
    let start = Instant::now();
    for j in 0..300 {
        let v = move_frame(&mut s, climb(j));
        sheet.render(&s, s.game.pose, v);
    }
    sheet.gpu.device.poll(w::PollType::wait_indefinitely())?;
    let elapsed = start.elapsed().as_secs_f64();
    eprintln!(
        "300 offscreen frames in {elapsed:.3}s, {:.1} fps average, {:.2} ms/frame. Includes simulation, geometry, HUD and GPU completion. Excludes display and readback.",
        300. / elapsed,
        elapsed * 1000. / 300.
    );
    Ok(())
}

// A fixed interval per sample makes the off-device listening pass repeatable.
// Raw little-endian stereo at 48 kHz, with a short fade before each new cue.
pub(in crate::flight) fn cues() -> Result<()> {
    let stdout = std::io::stdout();
    if stdout.is_terminal() {
        return Err("Redirect the stereo samples to a local file".into());
    }
    let mut out = BufWriter::new(stdout.lock());
    let mut buffer = [0f32; 800];
    eprintln!("Chimeflock cues {:?}", Cue::ALL);
    for cue in Cue::ALL {
        let mut score = Score::new();
        score.solo(true);
        score.play(cue, 0.94, 0.);
        for tick in 0..180 {
            score.mix(0., 0., 0., &mut buffer);
            let gain = ((179 - tick) as f32 / 10.).min(1.);
            for sample in &mut buffer {
                *sample *= gain;
            }
            out.write_all(bytemuck::cast_slice(&buffer))?;
        }
    }
    out.flush()?;
    Ok(())
}

pub(in crate::flight) fn reel(audio_only: bool, bells: bool) -> Result<()> {
    use route::TICKS;
    let stdout = std::io::stdout();
    if stdout.is_terminal() {
        return Err("Use the recording tool for binary output".into());
    }
    let mut out = BufWriter::new(stdout.lock());
    let mut sheet = if audio_only {
        None
    } else {
        Some(Sheet::create(1600, 900)?)
    };
    let mut run = Session::default();
    run.idle = 0.;
    let mut score = Score::new();
    let mut samples = [0f32; 800];
    let mut drill = Rehearsal::default();
    for j in 0..TICKS {
        let play = |cue, strength, pan| {
            if audio_only {
                if cue != Cue::Step {
                    eprintln!("Tick {j} at {:.3}s  {cue:?}", j as f32 * DT);
                }
                score.play(cue, strength, pan);
            }
        };
        let (pose, view) = if bells {
            let (p, v, _) = drill.step(&mut run, j, play)?;
            (p, v)
        } else {
            let v = route::step(&mut run, play);
            (run.game.pose, v)
        };
        if let Some(image) = &mut sheet {
            if j % 2 == 1 {
                image.render(&run, pose, view);
                out.write_all(&image.pixels()?)?;
            }
        } else {
            let p = pose;
            score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut samples);
            let fade = (j as f32 / 24.).min((TICKS - 1 - j) as f32 / 75.).min(1.);
            for sample in &mut samples {
                *sample *= fade;
            }
            out.write_all(bytemuck::cast_slice(&samples))?;
        }
    }
    out.flush()?;
    if bells {
        eprintln!(
            "Bell recording complete. Interrupted, landed early and jumped the wave, rescued a graze."
        );
        return Ok(());
    }
    if !route::passed(&run) {
        return Err("The recording missed the six-chime route".into());
    }
    eprintln!("Recording complete. Six chimes, two landings and both crossings.");
    Ok(())
}

// Never construct a window, a controller driver or a device stream in this path.
// It exercises the same session, UI, GPU and synthesis as normal play.
pub(in crate::flight) fn offscreen() -> Result<()> {
    let mut sheet = Sheet::create(960, 540)?;
    sheet.check_uploads()?;
    sheet
        .renderer
        .check_print(&sheet.gpu, sheet.output.destination(), || sheet.pixels())?;
    sheet.check_sight()?;
    let initial = sheet.moving_capacity();
    let mut s = Session::default();
    let mut score = Score::new();
    let mut block = [0f32; 1600];
    let mut energy = 0f64;
    let mut moving = false;
    let mut first = Vec::new();
    for frame in 0..120 {
        s.check_frame(frame);
        let (pose, view) = s.advance(1. / 60., ASPECT, |c, w, pan| score.play(c, w, pan));
        moving |= pose.feet.y > 1.;
        score.mix(
            pose.velocity.length(),
            pose.velocity.y,
            pose.scatter,
            &mut block,
        );
        energy += block
            .iter()
            .map(|sample| f64::from(*sample).powi(2))
            .sum::<f64>();
        sheet.render(&s, pose, view);
        if frame == 0 {
            first = sheet.pixels()?;
        }
    }
    if !s.game.grounded()
        || s.game.ticks != 228
        || !moving
        || s.audio.cue() != Cue::Graze
        || s.inspect.is_some()
        || s.menu.is_some()
        || !energy.is_finite()
        || energy < 0.01
        || first == sheet.pixels()?
    {
        return Err("Incomplete offscreen flight, landing, audio or inspection".into());
    }
    eprintln!(
        "Rendered 120 offscreen frames and 228 fixed steps. Flight, menu, landing and stereo mix completed."
    );
    let homecoming = night::verify(&mut sheet)?;
    styles::verify(&mut sheet)?;
    outing::verify(&mut sheet, homecoming)?;
    let after = sheet.moving_capacity();
    if after != initial {
        return Err(format!(
            "Moving geometry reallocated during the offscreen route. CPU and Metal were {initial:?} bytes, now {after:?}."
        ).into());
    }
    eprintln!(
        "PASS Moving geometry stayed within {} CPU and {} Metal bytes.",
        initial.0, initial.1
    );
    check_resize(&mut sheet)?;
    sheet.check_controls()?;
    sheet.check_upload_growth()
}

// Resizing an idle menu exercises scene reallocation, independent high-DPI
// type and unaligned readback rows. A resize cannot start a game or tick it.
fn check_resize(sheet: &mut Sheet) -> Result<()> {
    let mut s = Session::welcome(Default::default(), None);
    s.options.steady = true;
    let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
    sheet.render(&s, p, v);
    let first = sheet.pixels()?;
    for (w, h) in [
        (681, 421),
        (1024, 768),
        (900, 900),
        (2732, 1260),
        (960, 540),
    ] {
        sheet.resize(w, h);
        let (p, v) = s.advance(0.05, w as f32 / h as f32, |_, _, _| {});
        sheet.render(&s, p, v);
        let rgba = sheet.pixels()?;
        if s.game.ticks != 0
            || s.title_age != 0.
            || s.menu != Some(0)
            || rgba.len() != (w * h * 4) as usize
            || rgba.chunks_exact(4).all(|color| color[0] < 150)
        {
            return Err(format!("Unexpected menu or picture after resize to {w} by {h}").into());
        }
        if (w, h) == (960, 540) && rgba != first {
            return Err("Resize changed the paused title frame".into());
        }
    }
    eprintln!("Restored the paused title pixel for pixel after five offscreen resizes.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offscreen_trace_flies_on_release_and_calls_before_landing() {
        let mut s = Session::default();
        let mut heard = Vec::new();
        for frame in 0..120 {
            s.check_frame(frame);
            s.advance(1. / 60., ASPECT, |cue, _, _| {
                if matches!(cue, Cue::Split | Cue::Recall | Cue::LightLand | Cue::Land) {
                    heard.push((frame, cue));
                }
            });
        }
        assert!(
            matches!(
                heard.as_slice(),
                [(13, Cue::Split), (62, Cue::Recall), (_, Cue::LightLand)]
            ),
            "{heard:?}"
        );
        assert!(s.game.grounded() && s.game.ticks == 228);
        assert!(s.inspect.is_none() && s.menu.is_none() && s.audio.cue() == Cue::Graze);
    }
}

#[cfg(test)]
#[test]
#[ignore = "writes offscreen comparison sheets"]
fn print_comparison_stills() -> Result<()> {
    fs::create_dir_all("target/flight")?;
    let mut sheet = Sheet::create(1600, 900)?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::KeyC, true);
    for (subject, name) in super::study::SAMPLES {
        let i = s.inspect.as_mut().ok_or("Missing viewer")?;
        i.select(subject);
        i.seek(104);
        let (p, v) = s.advance(0., 16. / 9., |_, _, _| {});
        sheet.save(&format!("study-{name}.png"), &s, p, v)?;
        s.gallery.study.grid = false;
        sheet.save(&format!("illuminated-{name}.png"), &s, p, v)?;
        s.gallery.study.grid = true;
    }
    for k in [Key::Digit1, Key::Digit5, Key::Digit6, Key::KeyU] {
        s.key(k, true);
        let (p, v) = s.advance(0., 16. / 9., |_, _, _| {});
        sheet.save(&format!("study-{}.png", s.gallery.study.pick), &s, p, v)?;
    }
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "writes offscreen cloak plates"]
fn cloak_plates() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/saint-plates");
    fs::create_dir_all(&dir)?;
    let mut sheet = Sheet::create(1280, 720)?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.hidden = true;
    s.gallery.open = false;
    let scene = super::inspect::Subject::Motion;
    s.inspect.as_mut().ok_or("Missing viewer")?.select(scene);
    let mut next = 0;
    let thresholds = [0.12, 0.45, 0.76, 0.99, 0.80, 0.52, 0.21, 0.01];
    for tick in 0..=scene.last_tick().ok_or("Missing motion duration")? {
        let i = s.inspect.as_mut().ok_or("Missing viewer")?;
        i.seek(tick);
        if (i.pose().scatter >= thresholds[next]) != (next < 4) {
            continue;
        }
        let (p, v) = s.advance(0., 16. / 9., |_, _, _| {});
        for (label, delta) in [("old", -1), ("new", 1)] {
            s.gallery.study.tuning.adjust(5, delta);
            let path = dir.join(format!("cloak-{next}-{label}.png"));
            sheet.save(path.to_str().ok_or("invalid plate path")?, &s, p, v)?;
        }
        next += 1;
        if next == thresholds.len() {
            return Ok(());
        }
    }
    Err("Incomplete split and recall".into())
}

#[cfg(test)]
#[test]
#[ignore = "renders Bell Ox encore in Practice"]
fn double_turn_plates() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ox-plates");
    fs::create_dir_all(&dir)?;
    let mut sheet = Sheet::create(1280, 720)?;
    let mut save = |name: &str, s: &Session, p: Pose, v: View| {
        let path = dir.join(format!("double-{name}.png"));
        sheet.save(path.to_str().ok_or("invalid plate path")?, s, p, v)
    };
    let mut s = Session::default();
    s.panel = Panel::Practice;
    s.menu = Some(
        s.panel
            .rows()
            .iter()
            .position(|r| matches!(r, super::panel::Choice::DoubleTurn))
            .ok_or("Missing encore")?,
    );
    let (p, v) = s.advance(0., 16. / 9., |_, _, _| {});
    save("menu", &s, p, v)?;
    s.choose(0, true);
    let mut stops = 0;
    for t in 0..890 {
        match t {
            1 => {
                s.key(Key::KeyJ, true);
                s.key(Key::KeyJ, false);
            }
            225 => {
                s.key(Key::KeyW, true);
                s.key(Key::ShiftLeft, true);
                s.key(Key::ShiftLeft, false);
                s.mouse_look(glam::vec2(0., -0.68), 0.);
            }
            241 => s.mouse_look(glam::vec2(0., 0.68), 0.),
            297 => {
                s.queue(Action::RightMouse(true), 0.);
                s.queue(Action::RightMouse(false), 0.);
            }
            341 => s.key(Key::KeyW, false),
            _ => {}
        }
        let (p, v) = s.advance(1. / 120., 16. / 9., |cue, _, _| {
            stops += usize::from(cue == Cue::SoloBell);
        });
        if t == 200 {
            let stamp = s.world().accent(p.time);
            assert!(stamp.tint[0] > stamp.tint[1]);
            assert_eq!(stamp.foil, [0.; 4]);
        }
        if [0, 120, 200, 286, 326, 354, 505, 885].contains(&t) {
            save(&t.to_string(), &s, p, v)?;
        }
    }
    assert_eq!(stops, 1);
    assert!(s.comparison_done());
    assert!(s.checkpoint.is_none());

    // Same Practice controls as the live low-route test. Capture the
    // check and the first beat of the stop before the shoulder retreats.
    let mut low = Session::default();
    low.double_turn();
    let mut checked = None;
    let mut ring = None;
    for t in 0..500 {
        match t {
            0 => low.key(Key::KeyA, true),
            10 => low.key(Key::KeyA, false),
            130 => low.key(Key::KeyW, true),
            _ => {}
        }
        if checked.is_none()
            && low
                .night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .is_some_and(|o| o.check_open(&low.game))
        {
            low.key(Key::KeyJ, true);
            low.key(Key::KeyJ, false);
            checked = Some(t);
        }
        if checked == Some(t - 4) {
            low.key(Key::ShiftLeft, true);
            low.key(Key::ShiftLeft, false);
        }
        let (p, v) = low.advance(1. / 120., 16. / 9., |cue, _, _| {
            if cue == Cue::SoloBell {
                assert!(ring.replace(t).is_none());
            }
        });
        if checked == Some(t) {
            save("check", &low, p, v)?;
        }
        if ring == Some(t - 12) {
            let jade = low.world().accent(p.time);
            assert!(jade.tint[1] > jade.tint[0] && jade.foil[1] > jade.foil[0]);
            save("low", &low, p, v)?;
        }
    }
    assert!(ring.is_some() && low.checkpoint.is_none());
    assert!(
        low.night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .is_some_and(|o| o.low_stop)
    );
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "offscreen before and after for the Saint inspector"]
fn saint_plates() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/saint-plates");
    fs::create_dir_all(&dir)?;
    let mut sheet = Sheet::create(1280, 720)?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::KeyU, true);
    s.key(Key::KeyK, true);
    for (name, key) in [
        ("cloak", Key::KeyB),
        ("beetles", Key::KeyV),
        ("spiders", Key::KeyV),
        ("mixed", Key::KeyV),
        ("landing", Key::KeyL),
    ] {
        s.key(key, true);
        for (cut, button) in [("old", Key::ArrowLeft), ("new", Key::ArrowRight)] {
            s.key(button, true);
            let (p, v) = s.advance(0., 16. / 9., |_, _, _| {});
            eprintln!("{name}-{cut}: scatter {} landing {}", p.scatter, p.landing);
            let path = dir.join(format!("saint-{name}-{cut}.png"));
            sheet.save(path.to_str().ok_or("invalid plate path")?, &s, p, v)?;
        }
    }
    Ok(())
}

/// Every beat of the closing dance, played with ordinary keys from the
/// arch where the player enters. Nothing is staged but the saved progress.
#[cfg(test)]
#[test]
#[ignore = "writes offscreen plates of the last dance"]
fn last_dance_plates() -> Result<()> {
    use cf_gameplay::flight::{
        ceremony::Lesson,
        journey::{Act, Chapter, Outing, Place, Progress, finale::DANCE_MARK},
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/finale");
    fs::create_dir_all(&dir)?;
    let mut sheet = Sheet::create(1280, 720)?;
    let home = Outing {
        chapter: Chapter::Home,
        ..Outing::default()
    };
    let every = Outing {
        curve: true,
        song: true,
        fish: true,
        roof: true,
        weaver: true,
        score: true,
        ..home
    };
    for (visit, outing) in [("full", every), ("few", home)] {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            toy: visit == "full",
            lesson: Lesson::Final,
            wins: 2,
            trusted: true,
            finished: true,
            outing,
            ..Progress::default()
        });
        let keys = [Key::KeyW, Key::KeyS, Key::KeyA, Key::KeyD, Key::AltLeft];
        let mut held = [false; 5];
        let mut looked = 0f32;
        let mut taken = Vec::new();
        let mut ended = 0;
        let mut peak = 0;
        for tick in 0..9000 {
            let f = s.night.as_ref().and_then(|n| n.finale);
            let feet = s.game.pose.feet;
            let mut want = [false; 5];
            let mut look = 0f32;
            let mut walk = |to: Vec3, near: f32| {
                let d = to - feet;
                want = [d.z < -near, d.z > near, d.x < -near, d.x > near, true];
            };
            let front = DANCE_MARK + Vec3::Z * 1.1;
            if let Some(f) = f {
                let now = |at: f32| f.age >= at && f.age < at + DT;
                match f.act {
                    // Run in from the south arch, then stroll onto the ring.
                    Act::Waiting if f.clock > 1.6 => {
                        walk(front, 0.25);
                        want[4] = feet.distance(front.with_y(0.)) < 3.;
                    }
                    Act::Steps if f.age > 1. => {
                        walk(if feet.z > 3.2 { Vec3::NEG_Z } else { front }, 0.2);
                    }
                    // Look up first, so the launch rises over the ring. Hang
                    // there, higher among the paper on the second one.
                    Act::Leap => {
                        look = -0.8 * f32::from(f.age > 0.7);
                        if now(1.1) {
                            s.key(Key::ShiftLeft, true);
                            s.key(Key::ShiftLeft, false);
                        }
                    }
                    Act::Air => {
                        let climb = if f.round == 0 { 0.34 } else { 0.6 };
                        want[4] = f.age > climb;
                        want[1] = f.age > climb && feet.z < 3.;
                        look = if f.age < climb {
                            -0.8
                        } else if f.age < 1.5 {
                            -0.12
                        } else {
                            0.
                        };
                        if now(1.8) {
                            s.queue(Action::RightMouse(true), 0.);
                            s.queue(Action::RightMouse(false), 0.);
                        }
                    }
                    Act::Close => walk(front, 0.4),
                    _ => {}
                }
                if f.clock > 7.5 && f.act == Act::Waiting && tick % 60 == 0 {
                    s.key(Key::KeyJ, true);
                    s.key(Key::KeyJ, false);
                }
            } else {
                ended += 1;
            }
            // Ease the lens the way a hand would.
            let step = (look - looked) * 0.07;
            if step.abs() > 1e-4 {
                s.mouse_look(glam::vec2(0., step), 0.);
                looked += step;
            }
            for (i, key) in keys.into_iter().enumerate() {
                if held[i] != want[i] {
                    s.key(key, want[i]);
                    held[i] = want[i];
                }
            }
            let (p, v) = s.advance(1. / 120., ASPECT, |_, _, _| {});
            scene::animate(&mut sheet.moving, s.world(), p, v);
            peak = peak.max(sheet.moving.vertices.len() / 3);
            let beats: &[(&str, f32)] = match f.map(|f| (f.act, f.steps)) {
                Some((Act::Waiting, _)) => &[("arrive", 0.7), ("waiting", 6.9)],
                Some((Act::Steps, 0)) => &[("steps", 0.9)],
                Some((Act::Steps, _)) => &[("step-one", 0.)],
                Some((Act::Echo, _)) => &[
                    ("step-two", 0.08),
                    ("echo-first", 0.36),
                    ("echo-second", 0.9),
                    ("echo-open", 2.05),
                ],
                Some((Act::Leap, _)) => &[("leap", 0.6)],
                Some((Act::Air, _)) => &[("air", 0.4), ("air-high", 1.7)],
                Some((Act::Close, _)) => &[
                    ("bells", 1.12),
                    ("bow", 2.4),
                    ("lanterns", 6.2),
                    ("last", 8.9),
                ],
                None => &[("after", 0.1), ("after-walk", 4.), ("after-rail", 12.)],
            };
            let age = f.map_or(ended as f32 * DT, |f| f.age);
            let round = f.map_or(2, |f| f.round);
            for (beat, at) in beats {
                let name = format!("{visit}-{round}-{beat}");
                if age < *at || taken.contains(&name) {
                    continue;
                }
                for (w, h, size) in [(1280, 720, ""), (640, 360, "-small")] {
                    sheet.resize(w, h);
                    let path = dir.join(format!("{name}{size}.png"));
                    sheet.save(path.to_str().ok_or("invalid plate path")?, &s, p, v)?;
                }
                taken.push(name);
            }
            if ended > 1600 {
                break;
            }
        }
        eprintln!("{visit}: {} plates, peak {peak} triangles", taken.len());
        let danced = s.night.as_ref().is_some_and(|n| n.progress.outing.danced);
        assert!(danced && taken.len() == 27, "{visit}: {taken:?}");
    }
    Ok(())
}

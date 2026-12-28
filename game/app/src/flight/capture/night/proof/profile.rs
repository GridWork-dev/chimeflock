//! `--frame-profile` replays the fixed 72-second First Night offscreen and
//! writes one row per frame to target/frame-profile. Each row splits the
//! wall-clock work into phases and, when timing is on, the GPU time of every
//! render pass. `bun run frame-profile` summarizes the rows.
//!
//! Pacing starts frame k at k periods after the first deadline on the
//! monotonic clock, one period being 1/60 or 1/120 s. A late frame delays the
//! next start, which records that delay. Every frame waits for GPU completion.
//! There is no display, presentation, compositor or overlap between frames.
use super::super::{LENGTH, Performance, Phase, Place, Pose, Result, Score, Session, Sheet, View};
use crate::flight::{
    capture::Output,
    court,
    gpu::{self, CAPTURE, Frame, Metal, Pass, PassTimes, Renderer},
    hud::Hud,
    mesh::Mesh,
    scene,
};
use cf_gameplay::flight::HZ;
use std::{
    fmt::Write as _,
    fs,
    io::{BufWriter, Write as _},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
use wgpu as w;

const WARM_FRAMES: usize = 36;
const ROOT: &str = "target/frame-profile";

/// `--alternate` applies one lever on odd frames only. Neighbouring frames
/// share the route and the machine load, so one take compares both states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lever {
    /// No timestamp writes.
    Timing,
    /// No mirror pass.
    Mirror,
    /// Only the moving casters in the shadow map.
    StaticShadows,
    /// The scene at the full output size.
    Cap,
}
impl Lever {
    fn name(self) -> &'static str {
        match self {
            Self::Timing => "timing",
            Self::Mirror => "mirror",
            Self::StaticShadows => "static-shadows",
            Self::Cap => "cap",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Options {
    width: u32,
    height: u32,
    rate: u32,
    timed: bool,
    alternate: Option<Lever>,
    /// `None` renders the scene at the full output size.
    scene_pixels: Option<f32>,
    mirror: bool,
    static_shadows: bool,
    label: String,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            width: 3024,
            height: 1986,
            rate: 120,
            timed: true,
            alternate: None,
            scene_pixels: Some(gpu::SCENE_PIXELS),
            mirror: true,
            static_shadows: true,
            label: String::new(),
        }
    }
}

fn switch(name: &str, value: &str) -> Result<bool> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("{name} takes on or off, not {value:?}").into()),
    }
}

impl Options {
    fn parse(args: &[String]) -> Result<Self> {
        let mut o = Self::default();
        let mut label = None;
        let mut rest = args.iter();
        while let Some(flag) = rest.next() {
            let value = rest
                .next()
                .ok_or_else(|| format!("{flag} needs a value"))?
                .as_str();
            match flag.as_str() {
                "--size" => {
                    let (w, h) = value.split_once('x').ok_or("--size takes WIDTHxHEIGHT")?;
                    o.width = w.parse()?;
                    o.height = h.parse()?;
                    if !(64..=8192).contains(&o.width) || !(64..=8192).contains(&o.height) {
                        return Err("--size must be between 64 and 8192 on each side".into());
                    }
                }
                "--rate" => {
                    o.rate = match value {
                        "60" => 60,
                        "120" => 120,
                        _ => return Err("--rate takes 60 or 120".into()),
                    };
                }
                "--timing" => o.timed = switch(flag, value)?,
                "--alternate" => {
                    o.alternate = Some(match value {
                        "timing" => Lever::Timing,
                        "mirror" => Lever::Mirror,
                        "static-shadows" => Lever::StaticShadows,
                        "cap" => Lever::Cap,
                        _ => {
                            return Err(
                                "--alternate takes timing, mirror, static-shadows or cap".into()
                            );
                        }
                    });
                }
                "--mirror" => o.mirror = switch(flag, value)?,
                "--static-shadows" => o.static_shadows = switch(flag, value)?,
                "--cap" => {
                    o.scene_pixels = match value {
                        "default" => Some(gpu::SCENE_PIXELS),
                        "none" => None,
                        pixels => {
                            let pixels: u32 = pixels.parse()?;
                            if !(100_000..=40_000_000).contains(&pixels) {
                                return Err("--cap takes 100000 to 40000000 pixels".into());
                            }
                            Some(pixels as f32)
                        }
                    };
                }
                "--label" => {
                    let ok = !value.is_empty()
                        && value.len() <= 64
                        && value
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
                    if !ok {
                        return Err("--label takes up to 64 letters, digits, - or _".into());
                    }
                    label = Some(value.to_owned());
                }
                _ => return Err(format!("Unknown frame profile option {flag}").into()),
            }
        }
        if o.alternate == Some(Lever::Timing) && !o.timed {
            return Err("--alternate timing needs --timing on".into());
        }
        o.label = label.unwrap_or_else(|| o.default_label());
        Ok(o)
    }
    fn default_label(&self) -> String {
        let mut name = format!("{}x{}-{}hz", self.width, self.height, self.rate);
        if !self.timed {
            name += "-untimed";
        }
        match self.scene_pixels {
            None => name += "-uncapped",
            Some(p) if p != gpu::SCENE_PIXELS => name += &format!("-cap{p}"),
            Some(_) => {}
        }
        if !self.mirror {
            name += "-nomirror";
        }
        if !self.static_shadows {
            name += "-movingshadows";
        }
        if let Some(lever) = self.alternate {
            name += "-alt-";
            name += lever.name();
        }
        name
    }
    fn scene_size(&self) -> (u32, u32) {
        match self.scene_pixels {
            Some(pixels) => gpu::render_size_within(self.width, self.height, pixels),
            None => (self.width, self.height),
        }
    }
    /// The scene size on frames that apply the lever.
    fn alternate_size(&self) -> (u32, u32) {
        if self.alternate == Some(Lever::Cap) {
            (self.width, self.height)
        } else {
            self.scene_size()
        }
    }
    fn steps_per_frame(&self) -> usize {
        HZ as usize / self.rate as usize
    }
}

fn renderer(gpu: &Metal, o: &Options, (w, h): (u32, u32), hud: &Hud) -> Result<Renderer> {
    let mut renderer = Renderer::new(gpu, CAPTURE, w, h, &court::build(), hud)?;
    renderer.skip_static_shadows(!o.static_shadows);
    renderer.time_passes(gpu, o.timed)?;
    Ok(renderer)
}

fn sheet(gpu: Metal, o: &Options) -> Result<Sheet> {
    let hud = Hud::new()?;
    let renderer = renderer(&gpu, o, o.scene_size(), &hud)?;
    let output = Output::new(&gpu, o.width, o.height);
    Ok(Sheet {
        gpu,
        renderer,
        output,
        moving: Mesh::moving(),
        hud,
    })
}

fn draw(sheet: &mut Sheet, s: &Session, p: Pose, v: View, mirror: bool) {
    let world = s.world();
    scene::animate(&mut sheet.moving, world, p, v);
    sheet.hud.draw(s, p, v, s.want_mouse, false);
    let mut frame = Frame::new(world, p, v, &sheet.moving, &sheet.hud);
    frame.effects.reflections &= mirror;
    sheet
        .renderer
        .frame(&sheet.gpu, sheet.output.destination(), frame);
}

// The timestamp writes and the timed device must leave every byte of the
// Printed frame as the game draws it with the same switches.
fn same_picture(sheet: &mut Sheet, o: &Options, s: &Session, p: Pose, v: View) -> Result<usize> {
    draw(sheet, s, p, v, o.mirror);
    let timed = sheet.pixels()?;
    sheet.renderer.pass_times(&sheet.gpu)?;
    sheet.renderer.time_passes(&sheet.gpu, false)?;
    draw(sheet, s, p, v, o.mirror);
    let untimed = sheet.pixels()?;
    sheet.renderer.time_passes(&sheet.gpu, true)?;
    let untimed_options = Options {
        timed: false,
        ..o.clone()
    };
    let mut plain = self::sheet(
        Metal::connect(&w::Instance::default(), None)?,
        &untimed_options,
    )?;
    draw(&mut plain, s, p, v, o.mirror);
    let game = plain.pixels()?;
    if timed != untimed || timed != game {
        return Err("Timestamp queries changed the Printed frame".into());
    }
    Ok(timed.len())
}

fn scene_name(s: &Session) -> Result<&'static str> {
    let n = s.night.as_ref().ok_or("No active journey")?;
    Ok(match n.progress.place {
        Place::Aviary if s.title => "Title",
        Place::Aviary => "Aviary",
        Place::Street => "Street",
        Place::Square => match n.ox.as_ref().map(|o| o.phase) {
            Some(Phase::Pivot | Phase::Sweep) => "Sweep",
            Some(Phase::Bow) | None => "Bow",
            _ => "Charge",
        },
        Place::Garden => "Garden",
        Place::Canal => "Canal",
        Place::Opera => return Err("First-night tour entered the theatre".into()),
    })
}

fn wait_until(deadline: Instant) {
    let coarse = Duration::from_micros(1500);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        if left > coarse {
            thread::sleep(left - Duration::from_millis(1));
        } else {
            std::hint::spin_loop();
        }
    }
}

const PHASES: [&str; 8] = [
    "delay",
    "simulation",
    "mix",
    "geometry",
    "ui",
    "submit",
    "wait",
    "work",
];

struct Row {
    frame: usize,
    tick: usize,
    scene: &'static str,
    phases: [f64; PHASES.len()],
    readback: Option<f64>,
    gpu: Option<PassTimes>,
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn cell(out: &mut String, value: Option<f64>) -> Result<()> {
    out.push(',');
    if let Some(v) = value {
        write!(out, "{v:.4}")?;
    }
    Ok(())
}

fn header() -> String {
    let mut line = String::from("frame,tick,scene");
    for phase in PHASES {
        line += &format!(",{phase}_ms");
    }
    line += ",readback_ms";
    for pass in Pass::ALL {
        line += &format!(",gpu_{}_ms", pass.name());
    }
    line += ",gpu_total_ms";
    line
}

fn csv(rows: &[Row]) -> Result<String> {
    let mut out = header();
    out.push('\n');
    for r in rows {
        write!(out, "{},{},{}", r.frame, r.tick, r.scene)?;
        for v in r.phases {
            cell(&mut out, Some(v))?;
        }
        cell(&mut out, r.readback)?;
        let times = r.gpu.unwrap_or_default();
        for v in times.passes {
            cell(&mut out, v)?;
        }
        cell(&mut out, times.total)?;
        out.push('\n');
    }
    Ok(out)
}

fn quoted(text: &str) -> String {
    let clean: String = text
        .chars()
        .map(|c| {
            if c == '"' || c == '\\' || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    format!("\"{clean}\"")
}

struct Take<'a> {
    o: &'a Options,
    device: String,
    scene: (u32, u32),
    frames: usize,
    period_ns: f32,
    peak: f32,
    checked_bytes: usize,
}
impl Take<'_> {
    fn json(&self) -> String {
        let o = self.o;
        let cap = o
            .scene_pixels
            .map_or_else(|| "null".to_owned(), |p| format!("{p}"));
        format!(
            "{{\n  \"format\": 1,\n  \"version\": {},\n  \"device\": {},\n  \"output\": [{}, {}],\n  \"scene\": [{}, {}],\n  \"scenePixels\": {cap},\n  \"rate\": {},\n  \"stepsPerFrame\": {},\n  \"budgetMs\": {:.6},\n  \"frames\": {},\n  \"warmFrames\": {WARM_FRAMES},\n  \"timing\": \"{}\",\n  \"alternate\": {},\n  \"alternateScene\": [{}, {}],\n  \"timestampPeriodNs\": {},\n  \"mirror\": {},\n  \"staticShadows\": {},\n  \"mixPeak\": {:.5},\n  \"identicalBytes\": {},\n  \"pacing\": \"fixed deadlines on the monotonic clock, GPU completion awaited every frame, no display\"\n}}\n",
            quoted(env!("CARGO_PKG_VERSION")),
            quoted(&self.device),
            o.width,
            o.height,
            self.scene.0,
            self.scene.1,
            o.rate,
            o.steps_per_frame(),
            1000. / f64::from(o.rate),
            self.frames,
            if o.timed { "on" } else { "off" },
            o.alternate
                .map_or_else(|| "null".to_owned(), |l| quoted(l.name())),
            o.alternate_size().0,
            o.alternate_size().1,
            self.period_ns,
            o.mirror,
            o.static_shadows,
            self.peak,
            self.checked_bytes,
        )
    }
}

fn write_local(path: &Path, text: &str) -> Result<()> {
    let mut file = BufWriter::new(fs::File::create(path)?);
    file.write_all(text.as_bytes())?;
    file.flush()?;
    Ok(())
}

pub(in crate::flight) fn frame_profile(args: &[String]) -> Result<()> {
    let o = Options::parse(args)?;
    fs::create_dir_all(ROOT)?;
    let gpu = if o.timed {
        Metal::connect_timed(&w::Instance::default())?
    } else {
        Metal::connect(&w::Instance::default(), None)?
    };
    let info = gpu.adapter.get_info();
    let period_ns = gpu.queue.get_timestamp_period();
    let mut sheet = sheet(gpu, &o)?;
    let mut uncapped = match o.alternate {
        Some(Lever::Cap) => Some(renderer(&sheet.gpu, &o, o.alternate_size(), &sheet.hud)?),
        _ => None,
    };
    let scene_size = o.scene_size();
    let aspect = o.width as f32 / o.height as f32;
    let stride = o.steps_per_frame();
    let frames = LENGTH / stride;
    eprintln!(
        "{} via {:?}. Scene {}x{} -> output {}x{}, {} Hz, {stride} step(s) per frame, timing {}, mirror {}, static shadows {}, alternate {}.",
        info.name,
        info.backend,
        scene_size.0,
        scene_size.1,
        o.width,
        o.height,
        o.rate,
        if o.timed { "on" } else { "off" },
        if o.mirror { "on" } else { "off" },
        if o.static_shadows { "on" } else { "off" },
        o.alternate.map_or("none", Lever::name),
    );

    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(true);
    let mut score = Score::new();
    let mut samples = [0f32; 800];
    let (p, v) = s.advance(0., aspect, |_, _, _| {});
    let mut checked = 0;
    if o.timed {
        checked += same_picture(&mut sheet, &o, &s, p, v)?;
    }
    for warm in 0..WARM_FRAMES {
        if let Some(other) = uncapped.as_mut().filter(|_| warm % 2 == 1) {
            std::mem::swap(&mut sheet.renderer, other);
        }
        draw(&mut sheet, &s, p, v, o.mirror);
        sheet.gpu.device.poll(w::PollType::wait_indefinitely())?;
        sheet.renderer.pass_times(&sheet.gpu)?;
        if let Some(other) = uncapped.as_mut().filter(|_| warm % 2 == 1) {
            std::mem::swap(&mut sheet.renderer, other);
        }
    }

    let period = Duration::from_secs_f64(1. / f64::from(o.rate));
    let origin = Instant::now() + period;
    let mut rows = Vec::with_capacity(frames);
    let mut peak = 0f32;
    let mut last = (p, v);
    for index in 0..frames {
        let deadline = origin + period * u32::try_from(index)?;
        let lever = o.alternate.filter(|_| index % 2 == 1);
        let mirror = o.mirror && lever != Some(Lever::Mirror);
        let swapped = lever == Some(Lever::Cap);
        if let Some(other) = uncapped.as_mut().filter(|_| swapped) {
            std::mem::swap(&mut sheet.renderer, other);
        }
        sheet.renderer.pause_timing(lever == Some(Lever::Timing));
        sheet
            .renderer
            .skip_static_shadows(!o.static_shadows || lever == Some(Lever::StaticShadows));
        wait_until(deadline);
        let start = Instant::now();
        let delay = start.saturating_duration_since(deadline);
        let mut mix = Duration::ZERO;
        for _ in 0..stride {
            let (p, v) = run.step_at(&mut s, aspect, |cue, weight, pan| {
                score.play(cue, weight, pan)
            })?;
            let a = Instant::now();
            score.theme(s.theme());
            score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut samples);
            mix += a.elapsed();
            for &sample in &samples {
                if !sample.is_finite() {
                    return Err("Non-finite sample in the profile mix".into());
                }
                peak = peak.max(sample.abs());
            }
            last = (p, v);
        }
        let (p, v) = last;
        let stepped = start.elapsed();
        let scene_label = scene_name(&s)?;
        let world = s.world();
        let t0 = Instant::now();
        scene::animate(&mut sheet.moving, world, p, v);
        let t1 = Instant::now();
        sheet.hud.draw(&s, p, v, s.want_mouse, false);
        let t2 = Instant::now();
        let mut frame = Frame::new(world, p, v, &sheet.moving, &sheet.hud);
        frame.effects.reflections &= mirror;
        sheet
            .renderer
            .frame(&sheet.gpu, sheet.output.destination(), frame);
        let t3 = Instant::now();
        sheet.gpu.device.poll(w::PollType::wait_indefinitely())?;
        let t4 = Instant::now();
        let gpu_times = sheet.renderer.pass_times(&sheet.gpu)?;
        let readback = gpu_times.map(|_| ms(t4.elapsed()));
        if let Some(other) = uncapped.as_mut().filter(|_| swapped) {
            std::mem::swap(&mut sheet.renderer, other);
        }
        rows.push(Row {
            frame: index,
            tick: run.tick,
            scene: scene_label,
            phases: [
                ms(delay),
                ms(stepped.saturating_sub(mix)),
                ms(mix),
                ms(t1 - t0),
                ms(t2 - t1),
                ms(t3 - t2),
                ms(t4 - t3),
                ms(t4 - start),
            ],
            readback,
            gpu: gpu_times,
        });
    }
    run.check(&s)?;
    if run.tick != LENGTH {
        return Err(format!("The profile stopped after {} of {LENGTH} inputs", run.tick).into());
    }
    if o.timed {
        sheet.renderer.pause_timing(false);
        sheet.renderer.skip_static_shadows(!o.static_shadows);
        let (p, v) = last;
        checked += same_picture(&mut sheet, &o, &s, p, v)?;
        eprintln!(
            "PASS Timestamp queries left the Printed frame unchanged at the title and the last frame ({checked} bytes)."
        );
    }
    let base = PathBuf::from(ROOT).join(&o.label);
    let rows_path = base.with_extension("csv");
    let take_path = base.with_extension("json");
    write_local(&rows_path, &csv(&rows)?)?;
    let take = Take {
        o: &o,
        device: info.name,
        scene: scene_size,
        frames: rows.len(),
        period_ns,
        peak,
        checked_bytes: checked,
    };
    write_local(&take_path, &take.json())?;
    let budget = 1000. / f64::from(o.rate);
    let over = rows.iter().filter(|r| r.phases[7] > budget).count();
    eprintln!(
        "PASS Frame profile. {} frames, {LENGTH} inputs, {over} over {budget:.2} ms, offline mix peak {peak:.5}. Rows in {} and {}.",
        rows.len(),
        rows_path.display(),
        take_path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn defaults_match_the_game_and_name_each_lever() -> Result<()> {
        let o = Options::parse(&[])?;
        assert_eq!(o.label, "3024x1986-120hz");
        assert_eq!(o.scene_size(), gpu::render_size(3024, 1986));
        assert_eq!(o.steps_per_frame(), 1);
        let o = Options::parse(&args(&[
            "--size",
            "2496x1528",
            "--rate",
            "60",
            "--timing",
            "off",
            "--cap",
            "none",
            "--mirror",
            "off",
            "--static-shadows",
            "off",
        ]))?;
        assert_eq!(
            o.label,
            "2496x1528-60hz-untimed-uncapped".to_owned() + "-nomirror-movingshadows"
        );
        assert_eq!(o.scene_size(), (2496, 1528));
        assert_eq!(o.steps_per_frame(), 2);
        assert_eq!(gpu::render_size(2496, 1528), (2139, 1309));
        assert_eq!(gpu::render_size(3024, 1986), (2065, 1356));
        let o = Options::parse(&args(&["--alternate", "cap", "--size", "2496x1528"]))?;
        assert_eq!(o.label, "2496x1528-120hz-alt-cap");
        assert_eq!(o.scene_size(), (2139, 1309));
        assert_eq!(o.alternate_size(), (2496, 1528));
        let o = Options::parse(&args(&["--alternate", "mirror"]))?;
        assert_eq!(o.alternate_size(), o.scene_size());
        Ok(())
    }

    #[test]
    fn rejects_unsafe_labels_and_unknown_values() {
        for bad in [
            &["--label", "../escape"][..],
            &["--label", "a/b"],
            &["--rate", "90"],
            &["--size", "10x10"],
            &["--cap", "12"],
            &["--mirror", "maybe"],
            &["--timing", "half"],
            &["--alternate", "bloom"],
            &["--size"],
            &["--timing", "off", "--alternate", "timing"],
            &["--fast", "on"],
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn rows_leave_passes_that_did_not_run_empty() -> Result<()> {
        let mut gpu = PassTimes::default();
        gpu.passes[Pass::Shadow as usize] = Some(0.25);
        gpu.total = Some(1.5);
        let row = Row {
            frame: 0,
            tick: 1,
            scene: "Title",
            phases: [0.; PHASES.len()],
            readback: None,
            gpu: Some(gpu),
        };
        let text = csv(&[row])?;
        let mut lines = text.lines();
        let head: Vec<_> = lines.next().ok_or("no header")?.split(',').collect();
        let body: Vec<_> = lines.next().ok_or("no row")?.split(',').collect();
        assert_eq!(head.len(), body.len());
        assert_eq!(head.len(), 3 + PHASES.len() + 1 + Pass::ALL.len() + 1);
        let at = |name: &str| head.iter().position(|h| *h == name);
        assert_eq!(at("gpu_shadow_ms").map(|i| body[i]), Some("0.2500"));
        assert_eq!(at("gpu_mirror_ms").map(|i| body[i]), Some(""));
        assert_eq!(at("readback_ms").map(|i| body[i]), Some(""));
        assert_eq!(at("gpu_total_ms").map(|i| body[i]), Some("1.5000"));
        Ok(())
    }
}

//! Local font outlines go into a small in-memory atlas. No font is embedded or shipped.
pub(super) mod atlas;
mod book;
mod ceremony;
mod controls;
pub(super) use controls::inside;
#[cfg(test)]
mod feedback;
mod focus;
#[cfg(feature = "dev-viewer")]
mod gallery;
mod journal;
mod launch;
mod menu;
mod night;
mod outing;
mod paper;
mod porcelain;
mod practice;
#[cfg(feature = "dev-viewer")]
mod rival;
mod route;
mod runs;
mod styles;
use super::{
    Result,
    camera::View,
    gesture::Style,
    gpu::Metal,
    night::district,
    panel::{Choice, Panel},
    session::Session,
};
use cf_gameplay::flight::{
    CHIMES, Pose,
    drill::{Answer, Phase, RESCUE, ReturnCue, WINDUP},
};
pub(super) use cf_runtime::glyphs::Ink;
use cf_runtime::glyphs::{self, Atlas, H, Shadow};
use glam::{Vec2, vec2};
// The layout tests read atlas cells back from the vertices.
#[cfg(test)]
use cf_runtime::glyphs::{CELL, EM, W};
pub(super) use launch::FlightKeys;
use std::fs;
use ttf_parser::Face;
use wgpu as w;
const WHITE: u32 = 0xfff3dd;
const GOLD: u32 = 0xf8c878;
const SOFT: u32 = 0xc3d6d1;
const DARK: u32 = 0x08141d;
const RED: u32 = 0xe85d3e;
// Every letter except dark ink sits on a slight drop shadow.
const SHADOW: Shadow = Shadow {
    offset: Vec2::new(0., 1.45),
    color: 0x000306,
    alpha: 0.85,
};
type Fonts = Atlas;
/// The system faces: Avenir Next for labels and Georgia for titles. No
/// font is embedded or shipped.
fn fonts() -> Result<Fonts> {
    {
        let root = std::path::Path::new("/System/Library/Fonts");
        let mut files = Vec::new();
        for path in ["Avenir Next.ttc", "Supplemental/Georgia.ttf"] {
            files
                .push(fs::read(root.join(path)).or_else(|_| fs::read(root.join("Helvetica.ttc")))?);
        }
        let mut faces = Vec::new();
        // Resolve the named face rather than relying on collection order.
        for (bytes, face) in files.iter().zip(["AvenirNext-Medium", "Georgia"]) {
            let wanted = (0..ttf_parser::fonts_in_collection(bytes).unwrap_or(1))
                .filter_map(|n| Face::parse(bytes, n).ok())
                .find(|f| {
                    f.names().into_iter().any(|name| {
                        name.name_id == ttf_parser::name_id::POST_SCRIPT_NAME
                            && name.to_string().as_deref() == Some(face)
                    })
                });
            faces.push(
                wanted
                    .or_else(|| Face::parse(bytes, 0).ok())
                    .ok_or("Unable to read system font")?,
            );
        }
        let [sans, serif] = faces.as_slice() else {
            return Err("Unable to read system font".into());
        };
        Ok(Atlas::new([sans, serif]))
    }
}
// Row geometry is shared between the visual and pointer paths.
const LEFT: f32 = 56.;
const RIGHT: f32 = 466.;
const PAPER: f32 = RIGHT + 18.;
const VALUE: f32 = 372.;
const ARROW: f32 = 84.;
pub(super) struct Hud {
    fonts: Atlas,
    pub vertices: Vec<Ink>,
    size: Vec2,
}
fn toward_chime(view: View, pose: Pose, pos: glam::Vec3) -> Vec2 {
    // For a visible half-space use true height and camera pitch. Behind the
    // eye, perspective would invert the turn, so use the ground bearing.
    if let Some(uv) = view.project(pos) {
        return (uv - Vec2::splat(0.5)).normalize_or(Vec2::Y);
    }
    let forward = (view.aim - view.eye).with_y(0.).normalize_or_zero();
    let right = forward.cross(glam::Vec3::Y);
    let target = pos - pose.center();
    vec2(target.dot(right), -target.dot(forward)).normalize_or(Vec2::Y)
}

impl Hud {
    // The illustrated map peaks above 31k vertices. Budget both sides of
    // the upload for the first open, before any warm-up or reallocation.
    const RESERVED: usize = 40_000;
    pub(super) const RESERVED_BYTES: usize = Self::RESERVED * size_of::<Ink>();

    #[cfg(any(feature = "dev-viewer", test))]
    pub fn within_reserve(&self) -> bool {
        self.vertices.capacity() == Self::RESERVED
    }

    pub fn new() -> Result<Self> {
        Ok(Self {
            fonts: fonts()?,
            vertices: Vec::with_capacity(Self::RESERVED),
            size: vec2(1280., 720.),
        })
    }
    pub fn texture(&self, gpu: &Metal) -> w::TextureView {
        self.fonts.texture(gpu)
    }
    // Drawing goes through the engine primitives. Keep these forwarders thin.
    fn vertex(&self, p: Vec2, uv: Vec2, c: u32, alpha: f32) -> Ink {
        glyphs::ink(self.size, p, uv, c, alpha)
    }
    fn panel(&mut self, p: Vec2, span: Vec2, uv: Vec2, extent: f32, c: u32, a: f32) {
        glyphs::quad(&mut self.vertices, self.size, p, span, uv, extent, c, a);
    }
    fn box_at(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        self.panel(vec2(x, y), vec2(w, h), vec2(1., H as f32 - 2.), 0., c, a);
    }
    fn diamond(&mut self, at: Vec2, r: f32, c: u32, a: f32) {
        glyphs::diamond(&mut self.vertices, self.size, at, r, c, a);
    }
    fn width(&self, text: &str, em: f32, serif: bool) -> f32 {
        self.fonts.width(text, em, serif)
    }
    pub(super) fn text(&mut self, text: &str, start: Vec2, em: f32, c: u32, serif: bool) {
        let shadow = (c != DARK).then_some(SHADOW);
        let (out, size) = (&mut self.vertices, self.size);
        glyphs::text(out, size, &self.fonts, text, start, em, c, serif, shadow);
    }
    fn centered(&mut self, text: &str, y: f32, size: f32, c: u32, serif: bool) {
        self.text(
            text,
            vec2((self.size.x - self.width(text, size, serif)) * 0.5, y),
            size,
            c,
            serif,
        );
    }
    fn wash(&mut self, from: Vec2, to: Vec2, alpha: [f32; 4]) {
        glyphs::wash(&mut self.vertices, self.size, from, to, DARK, alpha);
    }
    fn right(&mut self, text: &str, x: f32, y: f32, em: f32, color: u32) {
        self.text(
            text,
            vec2(x - self.width(text, em, false), y),
            em,
            color,
            false,
        );
    }
    fn title(&mut self, title: &str, subtitle: &str, x: f32, y: f32) {
        self.diamond(vec2(x + 9., y - 5.), 9., GOLD, 1.);
        self.diamond(vec2(x + 9., y - 5.), 6., DARK, 1.);
        self.diamond(vec2(x + 9., y - 5.), 3., RED, 1.);
        self.text(subtitle, vec2(x + 29., y), 13., GOLD, false);
        self.text(title, vec2(x, y + 35.), 27., WHITE, true);
    }
    fn guide(&mut self, view: View, p: Pose, target: glam::Vec3, chime: bool) {
        if let Some(uv) = view.project(target)
            && uv.min_element() > 0.055
            && uv.max_element() < 0.945
        {
            if chime {
                let above = view.project(target + glam::Vec3::Y * 2.48).unwrap_or(uv) * self.size;
                if above.y > 98.
                    && above.y < self.size.y - 94.
                    && (9. ..self.size.x - 9.).contains(&above.x)
                {
                    self.diamond(above, 5.2, GOLD, 0.93);
                    self.diamond(above, 2.8, DARK, 1.);
                }
            }
        } else {
            // One off-screen indicator for every goal.
            self.bearing(view, p, target);
        }
    }
    pub fn extent(&self) -> Vec2 {
        self.size
    }
    fn practice(&mut self, s: &Session, trial: &super::practice::Practice, p: Pose, view: View) {
        let w = self.size.x;
        let d = &trial.drill;
        let keys = FlightKeys::new(s);
        let (hint, action) = practice::lesson(s, trial, &keys);
        let meter = d.phase == Phase::Windup || d.answer == Answer::Loose;
        self.objective_field(
            self.width(hint, 27., true).max(237.),
            if meter { 110. } else { 90. },
        );
        #[cfg(not(feature = "dev-viewer"))]
        let label = "BELL PRACTICE";
        #[cfg(feature = "dev-viewer")]
        let label = if s.game.bats()[2] {
            if (0..3).any(|i| s.game.hanging(i)) {
                "VELVET BATS    /    WAIT"
            } else {
                "VELVET BATS"
            }
        } else {
            "BELL PRACTICE"
        };
        self.title(hint, label, 36., 39.);
        let summary = format!(
            "Rings  {}    /    Interrupts  {}",
            trial.rings, trial.interrupts
        );
        self.training_status(s, self.width(&summary, 15., false), 40.);
        self.right(&summary, w - 36., 40., 15., WHITE);
        if meter {
            let (shade, amount) = if d.answer == Answer::Loose {
                // The meter keeps time. Only the lens announces a strike.
                (paper::CORAL, d.loose / RESCUE)
            } else {
                let ink = if trial.effects.return_cue == ReturnCue::Recall {
                    paper::JADE
                } else {
                    GOLD
                };
                (ink, 1. - d.time / WINDUP)
            };
            self.box_at(37., 93., 232., 2., SOFT, 0.28);
            self.box_at(37., 93., 232. * amount.clamp(0., 1.), 2., shade, 1.);
            if s.options.guidance.marks()
                && let Some(marker) = s.goal(p).at
            {
                self.guide(view, p, marker, false);
            }
        }
        if s.options.guidance.words() {
            // As in the journey, the Strike key sits beside the mask while
            // it is in view and falls back to the strip when it is not.
            let mask = view
                .project(p.center())
                .filter(|q| q.min_element() >= 0. && q.max_element() <= 1.);
            match (crate::flight::guidance::lens::strike(s), mask) {
                (Some(_), Some(uv)) => {
                    self.timing_word(uv * self.size, &keys.strike, "Strike", paper::CORAL);
                    self.hints(&[action]);
                }
                (Some(_), None) => self.hints(&[(&keys.strike, "Strike now")]),
                (None, _) => self.hints(&[action]),
            }
        }
    }
    fn training_status(&mut self, s: &Session, width: f32, last: f32) {
        // Keep a warning or mute mark directly below the last statistic.
        let notice = s.save_note.or((s.audio_available
            && s.options.muted
            && s.notice() != Some("Sound off"))
        .then_some("Sound off"));
        let bottom = if notice.is_some() { last + 26. } else { last };
        self.status_field(
            width.max(self.width(notice.unwrap_or(""), 14., false)),
            bottom + 14.,
        );
        let right = self.size.x - 36.;
        if let Some(note) = s.save_note {
            self.right(note, right, bottom, 14., GOLD);
        } else {
            self.mute_mark(s, right, bottom);
        }
    }

    fn flight(&mut self, s: &Session, p: Pose, view: View, captured: bool) {
        let w = self.size.x;
        let n = s.game.chimes.count_ones();
        let marker = s.goal(p).at;
        let complete = marker.is_none();
        let resting = s.game.grounded()
            && s.game.home() == 3
            && !s.gesture.charging()
            && s.game.pose.horizontal_speed() < 0.5;
        let waiting = resting && s.idle > 2.5 && s.options.guidance.words();
        let aloft = p.airborne > 0.11;
        self.training_status(s, 140., if aloft { 94. } else { 68. });
        if complete {
            let title = "All six chimes ring";
            self.objective_field(self.width(title, 27., true), 90.);
            self.title(title, "FREE FLIGHT", 36., 39.);
        } else if waiting {
            let line = if s.pad || captured {
                "Fly through all six chimes in any order"
            } else {
                "Click to look around, then fly through six chimes"
            };
            self.objective_field(self.width(line, 15., false).max(219.), 117.);
            self.title("Festival Square", "FREE FLIGHT", 36., 39.);
            self.text(line, vec2(37., 102.), 15., SOFT, false);
        }
        self.right(
            &format!("{}   /   {}     C H I M E S", n, CHIMES.len()),
            w - 36.,
            39.,
            14.,
            WHITE,
        );
        for j in 0..CHIMES.len() {
            let xy = vec2(w - 167. + j as f32 * 25., 61.);
            self.diamond(xy, 6., GOLD, 0.95);
            if s.game.chimes & (1 << j) == 0 {
                self.diamond(xy, 4.6, DARK, 0.96);
            }
        }
        if s.options.guidance.marks()
            && let Some(marker) = marker
        {
            self.opening(s, view, p, marker);
        }
        if aloft {
            let pos = vec2(w - 166., 94.);
            self.text(&format!("{:.1} m", p.feet.y), pos, 15., WHITE, false);
            for (index, home) in p.home.iter().enumerate() {
                let x = w - 90. + 19. * index as f32;
                self.box_at(
                    x,
                    88.,
                    14.,
                    2.8,
                    if *home { GOLD } else { SOFT },
                    if *home { 1. } else { 0.48 },
                );
            }
        }
        if s.options.guidance.words() {
            let keys = FlightKeys::new(s);
            if s.gesture.charging() {
                self.strip(|h| h.charge_hints(s, &keys));
            } else if s.game.slipping() && s.gesture.flying() {
                self.strip(|h| h.flying_hints(s, &keys));
            } else if s.game.home() < 3 {
                let steer = (keys.steer.as_str(), "Steer the return");
                if s.game.grounded() {
                    self.hints(&[steer]);
                } else {
                    self.hints(&[steer, (keys.land, "Land early")]);
                }
            } else if !resting {
                self.hints(&[keys.takeoff()]);
            } else if complete {
                self.hints(&[
                    keys.takeoff(),
                    (if s.pad { "Select" } else { "R" }, "Restart"),
                ]);
            } else if waiting {
                self.hints(&[
                    (&keys.steer, "Run"),
                    keys.takeoff(),
                    (keys.focus, "Face chime"),
                    if s.pad {
                        ("Start", "Menu")
                    } else {
                        ("Esc", "Menu")
                    },
                ]);
            } else {
                self.hints(&[keys.takeoff(), (keys.focus, "Face chime")]);
            }
        }
    }
    pub fn draw(&mut self, s: &Session, p: Pose, view: View, captured: bool, silent: bool) {
        self.vertices.clear();
        self.size = super::folio::extent(view.aspect);
        if s.journal_open() {
            self.book(s, silent);
            return;
        }
        if let Some(chosen) = s.menu {
            let mut reveal = 1.;
            if s.panel == Panel::Broken {
                self.fracture(s.fracture_age, s.options.steady);
                if !s.options.steady {
                    reveal = ((s.fracture_age - 0.78) / 0.24).clamp(0., 1.);
                    if reveal <= 0. {
                        return;
                    }
                }
            }
            let start = self.vertices.len();
            self.menu(s, chosen, silent);
            if reveal < 1. {
                for v in &mut self.vertices[start..] {
                    v.rgba[3] = (f32::from(v.rgba[3]) * reveal) as u8;
                }
            }
            return;
        }
        // A broken mask belongs to the recording. Render the shatter
        // under the transport, without opening an actionable host menu.
        #[cfg(feature = "dev-viewer")]
        if let Some(replay) = s.inspect.as_ref().and_then(|i| i.replay())
            && replay.panel == Panel::Broken
            && replay.menu.is_some()
        {
            self.fracture(replay.fracture_age, s.options.steady);
        }
        self.focus(s, p);
        if !s.viewing()
            && let Some(run) = &s.run
        {
            if !s.hidden {
                self.trial(s, run, p, view);
                self.notice(s);
            }
            return;
        }
        if !s.viewing()
            && let Some(n) = &s.night
        {
            if !s.hidden {
                self.journey(s, n, p, view, captured);
            }
            if s.comparison.is_none() || n.in_bow() {
                self.wash(Vec2::ZERO, self.size, [n.fade(); 4]);
            }
            return;
        }
        if s.hidden {
            return;
        }
        #[cfg(feature = "dev-viewer")]
        if let Some(i) = &s.inspect {
            self.inspection(s, i);
            return;
        }
        #[cfg(feature = "dev-viewer")]
        if let Some(bout) = &s.rival {
            self.rival(s, bout, p, view);
            self.notice(s);
            return;
        }
        if let Some(trial) = &s.practice {
            self.practice(s, trial, p, view);
        } else {
            self.flight(s, p, view, captured);
        }
        self.notice(s);
    }
    fn mute_mark(&mut self, s: &Session, right: f32, y: f32) {
        if s.audio_available && s.options.muted && s.notice() != Some("Sound off") {
            self.right("Sound off", right, y, 14., SOFT);
        }
    }
    fn notice_y(&self, s: &Session) -> f32 {
        self.size.y - if s.gesture.charging() { 97. } else { 87. }
    }
    fn notice(&mut self, s: &Session) {
        if let Some(tip) = s.notice() {
            let size = 18_f32.min((self.size.x - 88.) / self.width(tip, 1., false).max(1.));
            let width = self.width(tip, size, false) + 36.;
            let x = (self.size.x - width) * 0.5;
            let y = self.notice_y(s);
            self.plate(vec2(x, y - 18.), vec2(width, 36.), DARK, 0.96);
            self.centered(tip, y + size * 0.32, size, GOLD, false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "dev-viewer")]
    use crate::flight::sound::Cue;

    #[test]
    fn narrow_menus_keep_the_fade_clear_of_the_bird() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::welcome(Default::default(), None);
        for aspect in [4. / 3., 681. / 421., 16. / 9.] {
            let (p, v) = s.advance(0., aspect, |_, _, _| {});
            hud.draw(&s, p, v, false, false);
            // The top edge of the paper wash ends in transparent ink.
            // The bird's face sits just to the right of the lens axis.
            let fade = hud
                .vertices
                .iter()
                .find(|v| v.p[1] > 0.999 && v.rgba[3] == 0)
                .ok_or("Missing menu fade")?;
            let end = (1. + fade.p[0]) * 0.5 * hud.size.x;
            assert!(
                end > RIGHT + 60. && end <= hud.size.x * 0.5 + 61.,
                "{aspect} ends at {end}"
            );
            assert!(end <= 700.1);
        }
        Ok(())
    }

    #[test]
    fn narrow_menus_keep_remapped_control_hints_on_the_paper() -> Result<()> {
        use winit::keyboard::KeyCode as Key;
        let mut hud = Hud::new()?;
        let mut s = Session::welcome(Default::default(), None);
        s.panel = Panel::Controls;
        s.menu = Some(Panel::Controls.rows().len() - 1);
        assert!(s.keys.bind_key(7, Key::Space));
        for aspect in [4. / 3., 681. / 421.] {
            let (p, v) = s.advance(0., aspect, |_, _, _| {});
            for pad in [false, true] {
                s.pad = pad;
                hud.draw(&s, p, v, false, false);
                let words = feedback::letters(&hud, 639. ..710.);
                let expected = if pad {
                    "D-padBrowse/adjustAChooseBBack"
                } else {
                    "Up/DownBrowseLeft/RightAdjustEscBack"
                };
                assert_eq!(words, expected);
                let reference = feedback::letters(&hud, 288. ..637.);
                for label in if pad {
                    ["LSMove", "R3Facemarker", "BLandearly"]
                } else {
                    [
                        "OptionWalk/hover",
                        "SpaceLandearly",
                        "Tab/MiddleclickFacemarker",
                    ]
                } {
                    assert!(
                        reference.contains(label),
                        "{label} missing from {reference}"
                    );
                }
                let right = hud
                    .vertices
                    .iter()
                    .filter(|v| v.rgba[3] == 255 && v.p[1] < -0.775)
                    .map(|v| (1. + v.p[0]) * 0.5 * hud.size.x)
                    .reduce(f32::max)
                    .ok_or("Missing control tip")?;
                assert!(right <= PAPER, "footer leaves the paper at x={right}");
            }
        }
        Ok(())
    }

    #[test]
    fn exercise_status_survives_the_mute_toast_and_yields_to_save_warnings() -> Result<()> {
        use winit::keyboard::KeyCode as Key;
        let mut hud = Hud::new()?;
        for key in [Key::Digit1, Key::Digit2] {
            let mut s = Session::default();
            s.key(key, true);
            s.options.guidance = crate::flight::guidance::Level::Light;
            s.key(Key::KeyM, true);
            let (mut p, v) = s.advance(0., 4. / 3., |_, _, _| {});
            p.airborne = 0.5;
            p.feet.y = 12.5;
            hud.draw(&s, p, v, true, false);
            assert_eq!(
                feedback::letters(&hud, 0. ..720.)
                    .matches("Soundoff")
                    .count(),
                1
            );
            s.tell("Keep moving");
            hud.draw(&s, p, v, true, false);
            assert!(
                feedback::letters(&hud, 0. ..140.).contains("Soundoff"),
                "{key:?}"
            );
            s.save_note = Some("Save folder unavailable. Progress is temporary.");
            hud.draw(&s, p, v, true, false);
            let top = feedback::letters(&hud, 0. ..140.);
            assert!(
                top.contains("Savefolderunavailable.Progressistemporary."),
                "{top}"
            );
            assert!(!top.contains("Soundoff"));
            if key == Key::Digit1 {
                assert!(feedback::letters(&hud, 72. ..98.).contains("12.5m"));
                assert!(feedback::letters(&hud, 98. ..129.).contains("Savefolder"));
            }
            s.hidden = true;
            hud.draw(&s, p, v, true, false);
            assert!(hud.vertices.is_empty());
        }
        Ok(())
    }

    #[test]
    fn the_bottom_serifs_do_not_filter_in_the_solid_paper_strip() -> Result<()> {
        let atlas = fonts()?;
        let bottom = (Fonts::slot(b'w', true) / 16 + 1) * CELL;
        // The outer small-type tap includes its bilinear footprint.
        let reach = (EM / (12. * (420. / 720.)) / 3. + 0.5).ceil() as usize;
        let guard = &atlas.pixels[bottom * W..(bottom + reach) * W];
        assert!(guard.iter().all(|&alpha| alpha == 0));
        assert_eq!(atlas.pixels[(H - 2) * W], 255);
        Ok(())
    }
    #[test]
    fn double_clicking_new_game_never_overwrites_a_checkpoint() -> Result<()> {
        use cf_gameplay::flight::journey::Progress;
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        let saved = Progress {
            fitted: true,
            ..Progress::default()
        };
        s.checkpoint = Some(saved);
        for aspect in [1., 4. / 3., 1.6, 16. / 9., 21. / 9.] {
            for offset in [-20., 0., 20.] {
                s.front();
                let (p, v) = s.advance(0., aspect, |_, _, _| {});
                hud.draw(&s, p, v, false, false);
                let uv = vec2(
                    LEFT + 65.,
                    hud.row_zero(Panel::Title) + Panel::Title.step() + offset,
                ) / hud.size;
                for _ in 0..2 {
                    if let Some((row, dir)) = hud.menu_at(s.panel, uv) {
                        s.menu = Some(row);
                        s.choose(dir, true);
                    }
                }
                assert_eq!(s.checkpoint, Some(saved));
                assert_eq!(s.panel, Panel::Replace);
                assert_eq!(s.menu, Some(0));
            }
        }
        Ok(())
    }

    #[test]
    fn labels_and_arrows_have_matching_targets_in_every_panel() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        for aspect in [1., 1.33, 1.60, 16. / 9., 21. / 9.] {
            let (pose, view) = s.advance(0., aspect, |_, _, _| {});
            for panel in [
                Panel::First,
                Panel::Title,
                Panel::Replace,
                Panel::Practice,
                Panel::Settings,
                Panel::Journey,
                Panel::Runs,
                Panel::Trial,
                Panel::Pass,
                Panel::Finish,
                Panel::Styles,
                Panel::Broken,
                Panel::Keys,
                Panel::Pad,
                Panel::Square,
                Panel::Controls,
                Panel::Picture,
                Panel::Sound,
                #[cfg(feature = "dev-viewer")]
                Panel::Listen,
            ] {
                s.panel = panel;
                s.menu = Some(0);
                hud.draw(&s, pose, view, false, false);
                for idx in 0..panel.rows().len() {
                    let y = hud.row_center(panel, idx);
                    for (x, dir) in [
                        (LEFT - 9., 1),
                        (LEFT, 1),
                        (VALUE - 85., -1),
                        (VALUE, 1),
                        (VALUE + 85., 1),
                    ] {
                        assert_eq!(hud.menu_at(panel, vec2(x, y) / hud.size), Some((idx, dir)));
                    }
                }
                assert!(hud.menu_at(panel, Vec2::ZERO).is_none());
                assert!(hud.menu_at(panel, Vec2::splat(0.95)).is_none());
            }
        }
        Ok(())
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn a_click_inside_the_displayed_sound_name_advances_the_cue() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.key(winit::keyboard::KeyCode::KeyO, true);
        let (p, v) = s.advance(0., 4. / 3., |_, _, _| {});
        for _ in 0..Cue::ALL.len() {
            hud.draw(&s, p, v, false, false);
            let half = 0.5 * hud.width(s.audio.name(), 17.5, false).min(ARROW * 2. - 36.);
            let y = hud.row_zero(Panel::Listen);
            for x in [VALUE - half + 1., VALUE + half - 1.] {
                let row = hud.menu_at(Panel::Listen, vec2(x, y) / hud.size);
                assert_eq!(row, Some((0, 1)), "{}", s.audio.name());
            }
            s.audio.select(1);
        }
        assert_eq!(hud.menu_at(Panel::First, vec2(0.2, f32::NAN)), None);
        Ok(())
    }
    #[test]
    fn offscreen_chimes_point_up_or_down_with_their_height() {
        let view = View {
            eye: glam::Vec3::ZERO,
            aim: glam::Vec3::NEG_Z,
            aspect: 1.6,
            fov: 1.,
        };
        for sign in [-1., 1.] {
            let pos = glam::vec3(0., sign * 12., -2.);
            let dir = toward_chime(view, Pose::default(), pos);
            assert!(dir.y * sign < -0.9, "direction for height {sign} is {dir}");
        }
    }
}

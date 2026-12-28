//! Development reload of the tracked tuning files. A release build embeds
//! the files and compiles none of this, so it reads nothing from disk.
//!
//! The client polls the files' modification times. Camera values apply on
//! the next frame. Rules values wait for the next run: the session keeps
//! them for the next restart, run or exercise, and a run in progress keeps
//! the copy it started with. A malformed file is rejected with its key and
//! line, and the game keeps the values it already has.
//!
//! The layout files are read as one set, since each district is checked
//! against the shared world box and every court is built and checked. A
//! layout edit is accepted only when the next restart can show it
//! truthfully: the numbers of the boxes whose whole drawn piece follows
//! them, since the rules rebuild the court and the window re-bakes the
//! court-drawn scenery from it when a run starts ([`SQUARE_KEYS`],
//! [`OPERA_KEYS`], [`GARDEN_KEYS`], [`CANAL_KEYS`], [`STREET_KEYS`],
//! [`AVIARY_KEYS`]). Any other changed key is compiled into
//! places, rings, gates or drawing code; the reload names it, says it needs
//! a new build and keeps the previous layout.
use super::{camera, session::Session};
use cf_gameplay::{
    flight::{
        Feel,
        layout::{self, Layout},
    },
    tuning::{Error, toml},
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

/// Files a development build watches, in the order they are reloaded.
macro_rules! watched {
    ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
        const FILES: [&str; 2 + layout::FILES.len()] = [
            "camera.toml", "flight.toml", "layout/world.toml",
            $(concat!("layout/", stringify!($file), ".toml"),)*
        ];
    };
}
cf_gameplay::districts!(watched);
/// The layout set starts here in [`FILES`], in [`layout::FILES`] order.
const LAYOUT: usize = 2;
const INTERVAL: Duration = Duration::from_millis(250);
/// The tracked files are a few kilobytes. Refuse anything far larger
/// before it reaches the parser on the window thread.
const MAX_BYTES: u64 = 64 * 1024;

#[derive(Default)]
pub(super) struct Watch {
    dir: Option<PathBuf>,
    /// Load on the first look. Set when `CHIMEFLOCK_TUNING` names a
    /// directory, whose files may already differ from the build.
    load_first: bool,
    /// Modification time and length at the last look.
    stamps: [Option<(SystemTime, u64)>; FILES.len()],
    /// Digest of the contents last rejected. While set, the file is read
    /// again on every look, so a quick rewrite with the same time still
    /// applies, but the same bad text is reported only once.
    rejected: [Option<u64>; FILES.len()],
    checked: Option<Instant>,
}

impl Watch {
    #[cfg(test)]
    fn at(dir: PathBuf) -> Self {
        Self {
            dir: Some(dir),
            load_first: true,
            ..Self::default()
        }
    }

    /// `CHIMEFLOCK_TUNING` names another directory. Otherwise use the
    /// files in the checkout this binary was built from.
    fn dir(&mut self) -> PathBuf {
        if self.dir.is_none() {
            let chosen = std::env::var_os("CHIMEFLOCK_TUNING").map(PathBuf::from);
            self.load_first = chosen.is_some();
            self.dir = Some(chosen.unwrap_or_else(|| {
                PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/tuning"))
            }));
        }
        self.dir.clone().unwrap_or_default()
    }

    /// Files to read: those whose time or length changed since the last
    /// look, and those waiting to retry after a rejection. The first look
    /// at the built-in directory only records the times.
    fn changed(&mut self, now: Instant) -> Vec<(usize, PathBuf)> {
        if self
            .checked
            .is_some_and(|last| now.duration_since(last) < INTERVAL)
        {
            return Vec::new();
        }
        let first = self.checked.is_none();
        self.checked = Some(now);
        let dir = self.dir();
        let mut out = Vec::new();
        for (i, name) in FILES.iter().enumerate() {
            let path = dir.join(name);
            let stamp = std::fs::metadata(&path)
                .and_then(|m| Ok((m.modified()?, m.len())))
                .ok();
            let moved = stamp != self.stamps[i];
            self.stamps[i] = stamp;
            if stamp.is_some()
                && (moved || self.rejected[i].is_some())
                && (!first || self.load_first)
            {
                out.push((i, path));
            }
        }
        out
    }
}

/// The layout files this binary was built from. A reload is compared with
/// these, since the compiled places and drawing code follow them.
const BUILT_LAYOUT: [(&str, &str); layout::FILES.len()] = layout::SOURCES;

/// The numbers of `square.toml` a reload may change: the position and size
/// of the deck, piers and towers and every number of the steps. The window
/// re-bakes the square from the run's court and fits each piece onto its
/// box (`court::Fit`), so trim, feet, lanterns and studs move and stretch
/// with their collision. The guard in `tuning/guard.rs` edits each alone
/// and checks every changed box's piece (see its checks).
///
/// Every other key is refused, among them: the terrace (measured: the
/// city's kerb and edge rails, named for no box, lie along its outer face,
/// the onlookers drawn every frame stand on its top at its built height,
/// and the Ox's ceremony passes its inner corner), the Ox's body (drawn by its own model), and every place and
/// ring (compiled into the rules and the drawing).
///
/// One limit stands: the warm light pools under the pier lanterns are fixed
/// in `world.wgsl` at the built piers, so a moved pier, or one resized in
/// height or depth, which moves its lanterns, leaves them behind until a
/// new build.
const SQUARE_KEYS: [&str; 23] = [
    "deck.top",
    "deck.z",
    "deck.size[0]",
    "deck.size[1]",
    "deck.size[2]",
    "mirrored.pier.center[0]",
    "mirrored.pier.center[1]",
    "mirrored.pier.center[2]",
    "mirrored.pier.size[0]",
    "mirrored.pier.size[1]",
    "mirrored.pier.size[2]",
    "mirrored.tower.center[0]",
    "mirrored.tower.center[1]",
    "mirrored.tower.center[2]",
    "mirrored.tower.size[0]",
    "mirrored.tower.size[1]",
    "mirrored.tower.size[2]",
    "steps.count",
    "steps.first_x",
    "steps.run",
    "steps.rise",
    "steps.z",
    "steps.depth",
];

/// The numbers of `opera.toml` a reload may change. The window re-bakes the
/// hall from the run's court, each part drawn for the hall as built and
/// fitted onto the solid it stands for; the balcony, flies, prosceniums and
/// columns reload with their parts (the valance and pendants on the flies,
/// the drapes and lantern rods on the prosceniums).
///
/// Refused by key, each because a part drawn every frame, scenery named
/// for no solid or a compiled place stands on the solid as built
/// (`docs/tuning.md` has the short list): the back wall (the moon, the silks' cords into
/// its fly rails), the side walls (cords anchored in the fly loft, which
/// also splits in view), the front wall (the doors and arch stretch about
/// the fixed exit, and a narrower wall bares the city's kerb and edge
/// posts along it), the door step (the exit by the ferry's lamp), the
/// prompter's case (the seating chart), the stand rail (the music rest and
/// the score), the case posts (a stall seat and the chart's curtain), both
/// galleries (the music stand, the west veil), the sisters' seats (the
/// singers), the case lid (the vanes), and every place and race mark. The
/// guard's Attach check refuses most of these by geometry.
const OPERA_KEYS: [&str; 28] = [
    "solid.balcony.center[0]",
    "solid.balcony.center[1]",
    "solid.balcony.center[2]",
    "solid.balcony.size[0]",
    "solid.balcony.size[1]",
    "solid.balcony.size[2]",
    "solid.flies.center[0]",
    "solid.flies.center[1]",
    "solid.flies.center[2]",
    "solid.flies.size[0]",
    "solid.flies.size[1]",
    "solid.flies.size[2]",
    "mirrored.proscenium.center[0]",
    "mirrored.proscenium.center[1]",
    "mirrored.proscenium.center[2]",
    "mirrored.proscenium.size[0]",
    "mirrored.proscenium.size[1]",
    "mirrored.proscenium.size[2]",
    "columns.x",
    "columns.y",
    "columns.z[0]",
    "columns.z[1]",
    "columns.z[2]",
    "columns.z[3]",
    "columns.z[4]",
    "columns.size[0]",
    "columns.size[1]",
    "columns.size[2]",
];

/// The numbers of `garden.toml` a reload may change: the gate piers, each
/// with its lotus cap fitted onto it. The window re-bakes the garden from
/// the run's court.
///
/// Refused by key (`docs/tuning.md` has the short list): the arch deck and
/// its piers (the aureole fans fitted onto the deck stand just before the
/// piers' faces, so either one alone would slide or swallow them; the deck
/// and the piers' depth are refused by caution), the
/// pillar (lily pads and ripples drawn every frame at its island), the
/// screen walls (the city's kerb along them), the cloister piers (blossom
/// drawn every frame in the plum trees on them), and every place.
const GARDEN_KEYS: [&str; 6] = [
    "mirrored.gate_pier.center[0]",
    "mirrored.gate_pier.center[1]",
    "mirrored.gate_pier.center[2]",
    "mirrored.gate_pier.size[0]",
    "mirrored.gate_pier.size[1]",
    "mirrored.gate_pier.size[2]",
];

/// The numbers of `canal.toml` a reload may change: the bridge rails'
/// height above the deck, their own height and thickness, and the gap
/// between the rail caps over the channel. Each rail's upper bands,
/// balusters, caps and lozenges are fitted onto it. The window re-bakes the
/// canal from the run's court.
///
/// Refused by key (`docs/tuning.md` has the short list): `bridge_rail.z` and
/// `bridge_rail.reach` (the low bands and the carp arch, drawn for the
/// deck, are placed from them), the corner posts (lantern strands are tied
/// to their lamps), and every other box, each carrying something drawn for
/// another piece, every frame or at a place within reach.
const CANAL_KEYS: [&str; 4] = [
    "bridge_rail.y",
    "bridge_rail.size[0]",
    "bridge_rail.size[1]",
    "quay.rail_end",
];

/// The numbers of `street.toml` a reload may change: the arch deck's
/// height and its own height, with the gate's lintel, ridge, seal and the
/// two lamps hung from it fitted onto it. The window re-bakes the street
/// from the run's court.
///
/// Refused by key (`docs/tuning.md` has the short list): the deck's other
/// numbers, by caution, since a small edit already makes an overlap (moved
/// or resized across, the lamps slide toward the posts; in depth, the lamp
/// cords pass through the posts' braces, or the posts' caps stand out past
/// the lintel), the arch piers (the guidance sill drawn every frame across
/// the gate's foot, and in depth the caps again), the
/// shopfronts, counters and shop roofs (one arcade is drawn over all
/// three, so no box has a piece of its own), the canopy (the chime wire
/// drawn with its frame is tied to both shop roofs, and a dye stand stands
/// under it), and every place and lantern gate.
const STREET_KEYS: [&str; 2] = ["solid.arch_deck.center[1]", "solid.arch_deck.size[1]"];

/// The numbers of `aviary.toml` a reload may change: the balcony rails,
/// with their bars and the posts between the rules' posts, and the rail
/// posts, each with its branch, hoop, lamp and birds. The window re-bakes
/// the aviary from the run's court.
///
/// Refused by key (`docs/tuning.md` has the short list): the rail posts'
/// count (a post more or less has no piece drawn for it), the gates (the
/// fitting's curtains and glass rods), the practice post (its reed and
/// fish), the bench (the pattern paper) and the perch (the beetle bowl and
/// cups), each drawn every frame on the box as built; the galleries and
/// their roofs (one balcony is drawn over both, with the streamers and
/// warp cords tied across); and every place.
const AVIARY_KEYS: [&str; 13] = [
    "mirrored.rail.center[0]",
    "mirrored.rail.center[1]",
    "mirrored.rail.center[2]",
    "mirrored.rail.size[0]",
    "mirrored.rail.size[1]",
    "mirrored.rail.size[2]",
    "rail_posts.x",
    "rail_posts.y",
    "rail_posts.first_z",
    "rail_posts.spacing",
    "rail_posts.size[0]",
    "rail_posts.size[1]",
    "rail_posts.size[2]",
];

/// Whether a changed number may apply at the next restart. `leaf` names an
/// array element as `key[i]`.
fn follows_a_restart(file: &str, leaf: &str) -> bool {
    match file {
        "square.toml" => SQUARE_KEYS.contains(&leaf),
        "opera.toml" => OPERA_KEYS.contains(&leaf),
        "garden.toml" => GARDEN_KEYS.contains(&leaf),
        "canal.toml" => CANAL_KEYS.contains(&leaf),
        "street.toml" => STREET_KEYS.contains(&leaf),
        "aviary.toml" => AVIARY_KEYS.contains(&leaf),
        _ => false,
    }
}

/// Whether a reload may change any number of table `table` in `file`.
#[cfg(test)]
fn reloads_some_of(file: &str, table: &str) -> bool {
    let keys: &[&str] = match file {
        "square.toml" => &SQUARE_KEYS,
        "opera.toml" => &OPERA_KEYS,
        "garden.toml" => &GARDEN_KEYS,
        "canal.toml" => &CANAL_KEYS,
        "street.toml" => &STREET_KEYS,
        "aviary.toml" => &AVIARY_KEYS,
        _ => &[],
    };
    keys.iter().any(|k| {
        k.strip_prefix(table)
            .is_some_and(|rest| rest.starts_with('.'))
    })
}

/// Each number of a value, flattened, or `None` for text.
fn flat(value: &toml::Value) -> Option<Vec<&toml::Value>> {
    match value {
        toml::Value::Number { .. } => Some(vec![value]),
        toml::Value::List(items) => {
            let mut out = Vec::new();
            for item in items {
                out.extend(flat(item)?);
            }
            Some(out)
        }
        toml::Value::Text(_) => None,
    }
}

/// Numbers whose value differs between two parseable files, in file order.
/// An array element is named `key[i]`; a value whose shape changed is
/// named by its key.
fn changed_keys(edited: &str, built: &str) -> Vec<String> {
    let (Ok(a), Ok(b)) = (toml::parse(edited), toml::parse(built)) else {
        return vec![String::from("(file)")];
    };
    let mut out: Vec<String> = Vec::new();
    for e in &a.entries {
        let Some(f) = b.entries.iter().find(|f| f.key == e.key) else {
            out.push(e.key.clone());
            continue;
        };
        match (flat(&e.value), flat(&f.value)) {
            (Some(x), Some(y)) if x.len() == y.len() && matches!(e.value, toml::Value::List(_)) => {
                for (i, (x, y)) in x.iter().zip(&y).enumerate() {
                    if !same(x, y) {
                        out.push(format!("{}[{i}]", e.key));
                    }
                }
            }
            _ if same(&e.value, &f.value) => {}
            _ => out.push(e.key.clone()),
        }
    }
    for f in &b.entries {
        if !a.entries.iter().any(|e| e.key == f.key) {
            out.push(f.key.clone());
        }
    }
    out
}

/// Equal values, comparing numbers by value so `7.1` and `7.10` agree.
fn same(a: &toml::Value, b: &toml::Value) -> bool {
    use toml::Value::{List, Number, Text};
    match (a, b) {
        (Number { text: x, .. }, Number { text: y, .. }) => {
            x.parse::<f64>().ok() == y.parse::<f64>().ok() && x.parse::<f64>().is_ok()
        }
        (Text(x), Text(y)) => x == y,
        (List(x), List(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        _ => false,
    }
}

/// Read at most [`MAX_BYTES`] from a tuning file.
fn read_capped(name: &str, path: &Path) -> Result<String, Error> {
    let fail = |message: String| Error::at(0, Some(name), message);
    let file = std::fs::File::open(path).map_err(|e| fail(format!("could not open: {e}")))?;
    // Read bytes, so a character split by the limit reports the size.
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| fail(format!("could not read: {e}")))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(fail(format!("is larger than {MAX_BYTES} bytes")));
    }
    String::from_utf8(bytes).map_err(|_| fail("is not UTF-8 text".into()))
}

fn digest(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

impl Session {
    /// Apply one edited file. Returns the note to show the player.
    pub(super) fn apply_tuning(&mut self, name: &str, source: &str) -> Result<&'static str, Error> {
        match name {
            "camera.toml" => {
                self.camera.tune = camera::Tuning::parse(source)?;
                self.reclamp_zoom();
                Ok("Camera tuning applied")
            }
            "flight.toml" => {
                self.feel = Feel::parse(source)?;
                Ok("Rules tuning applies at the next restart")
            }
            _ => Err(Error::at(0, None, format!("{name} is not a tuning file"))),
        }
    }

    /// Apply an edited layout set, given in [`layout::FILES`] order.
    ///
    /// The rule: a layout edit is accepted only when the next restart can
    /// show it truthfully. The numbers [`follows_a_restart`] lists for each
    /// district qualify, because the rules build its court from the run's
    /// layout and the window re-bakes the court-drawn scenery from that
    /// court when the run starts, fitting each piece onto its box. Every other number is
    /// compiled into the rules' places, rings and gates or into drawing code
    /// baked once, so an edit to it is refused by name and nothing is
    /// applied.
    /// An error names the file and key it concerns.
    pub(super) fn apply_layout(
        &mut self,
        sources: &[(&str, &str); layout::FILES.len()],
    ) -> Result<&'static str, (String, Error)> {
        self.apply_layout_under(sources, &follows_a_restart)
    }

    /// [`Session::apply_layout`] under a given rule for which keys may
    /// change live. Tests plant a wrong rule to prove the guard sees it.
    fn apply_layout_under(
        &mut self,
        sources: &[(&str, &str); layout::FILES.len()],
        live: &dyn Fn(&str, &str) -> bool,
    ) -> Result<&'static str, (String, Error)> {
        let (_, parsed) = Layout::parse(sources)?;
        let mut fixed = Vec::new();
        for ((name, edited), (_, built)) in sources.iter().zip(BUILT_LAYOUT) {
            for key in changed_keys(edited, built) {
                if !key.starts_with("lighting.") && !live(name, &key) {
                    fixed.push(format!("{name} {key}"));
                }
            }
        }
        if let Some((first, rest)) = fixed.split_first() {
            let (file, key) = first.split_once(' ').unwrap_or((first, ""));
            let mut message = String::from("changes only with a new build");
            if !rest.is_empty() {
                message += &format!("; so do {}", rest.join(", "));
            }
            return Err((file.to_owned(), Error::at(0, Some(key), message)));
        }
        self.layout = parsed;
        Ok("Layout applies at the next restart, collision and scenery together")
    }

    /// Apply edited tuning files. Returns true when the picture may change.
    pub(super) fn poll_tuning(&mut self) -> bool {
        self.poll_tuning_at(Instant::now())
    }

    fn poll_tuning_at(&mut self, now: Instant) -> bool {
        let mut redraw = false;
        let changed = self.watch.changed(now);
        let layout: Vec<usize> = changed
            .iter()
            .map(|c| c.0)
            .filter(|&i| i >= LAYOUT)
            .collect();
        if !layout.is_empty() {
            redraw |= self.poll_layout(&layout);
        }
        for (i, path) in changed.into_iter().filter(|c| c.0 < LAYOUT) {
            let name = FILES[i];
            // An unreadable or oversized file has no digest. Retry it next look.
            let (seen, result) = match read_capped(name, &path) {
                Ok(source) => {
                    let seen = digest(&source);
                    if self.watch.rejected[i] == Some(seen) {
                        continue;
                    }
                    (seen, self.apply_tuning(name, &source))
                }
                Err(_) if self.watch.rejected[i] == Some(0) => continue,
                Err(error) => (0, Err(error)),
            };
            redraw = true;
            match result {
                Ok(note) => {
                    self.watch.rejected[i] = None;
                    eprintln!("Tuning: {note} from {}.", path.display());
                    self.tell(note);
                }
                Err(error) => {
                    self.watch.rejected[i] = Some(seen);
                    // A read error already names the file; a parse error names a key.
                    let named = error.key.as_deref() == Some(name);
                    let place = if named {
                        String::new()
                    } else {
                        format!("{name} ")
                    };
                    eprintln!("Tuning: kept the previous values. {place}{error}");
                    self.tell("Tuning file rejected, see the terminal");
                }
            }
        }
        redraw
    }

    /// Read the whole layout set when any of its files changed.
    fn poll_layout(&mut self, changed: &[usize]) -> bool {
        let dir = self.watch.dir();
        let mut texts = Vec::with_capacity(layout::FILES.len());
        for name in layout::FILES {
            match read_capped(name, &dir.join("layout").join(name)) {
                Ok(text) => texts.push(text),
                Err(error) => return self.reject_layout(changed, 0, &(name.to_owned(), error)),
            }
        }
        let seen = digest(&texts.concat());
        if changed
            .iter()
            .all(|&i| self.watch.rejected[i] == Some(seen))
        {
            return false;
        }
        let mut sources = layout::FILES.map(|name| (name, ""));
        for (pair, text) in sources.iter_mut().zip(&texts) {
            pair.1 = text.as_str();
        }
        match self.apply_layout(&sources) {
            Ok(note) => {
                for i in LAYOUT..FILES.len() {
                    self.watch.rejected[i] = None;
                }
                eprintln!("Tuning: {note} from {}.", dir.join("layout").display());
                self.tell(note);
                true
            }
            Err(error) => self.reject_layout(changed, seen, &error),
        }
    }

    fn reject_layout(
        &mut self,
        changed: &[usize],
        seen: u64,
        (file, error): &(String, Error),
    ) -> bool {
        if changed
            .iter()
            .all(|&i| self.watch.rejected[i] == Some(seen))
        {
            return false;
        }
        for &i in changed {
            self.watch.rejected[i] = Some(seen);
        }
        let named = error.key.as_deref() == Some(file.as_str());
        let place = if named {
            String::new()
        } else {
            format!("layout/{file} ")
        };
        eprintln!("Tuning: kept the previous layout. {place}{error}");
        self.tell("Tuning file rejected, see the terminal");
        true
    }
}

#[cfg(test)]
mod attach;
#[cfg(test)]
mod guard;
#[cfg(test)]
mod plants;

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::{Input, feel, journey::Progress};

    const CAMERA: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/tuning/camera.toml"
    ));
    const FLIGHT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/tuning/flight.toml"
    ));
    const LAYOUT_FILES: [(&str, &str); layout::FILES.len()] = BUILT_LAYOUT;
    /// The square's west-of-centre pier, moved two metres east.
    const PIER: &str = "center = [7.1, 2.155, -2.0]";
    const MOVED_PIER: &str = "center = [9.1, 2.155, -2.0]";
    /// Just above that pier's top and under the deck.
    const ON_THE_PIER: glam::Vec3 = glam::vec3(7.1, 4.4, -2.0);

    fn edited_layout(file: &str, from: &str, to: &str) -> Vec<(&'static str, String)> {
        LAYOUT_FILES
            .iter()
            .map(|&(name, text)| {
                let text = if name == file {
                    text.replacen(from, to, 1)
                } else {
                    text.to_owned()
                };
                (name, text)
            })
            .collect()
    }

    fn apply(s: &mut Session, files: &[(&'static str, String)]) -> Result<&'static str, String> {
        let mut sources = layout::FILES.map(|name| (name, ""));
        for (pair, (name, text)) in sources.iter_mut().zip(files) {
            assert_eq!(pair.0, *name);
            pair.1 = text.as_str();
        }
        s.apply_layout(&sources)
            .map_err(|(file, e)| format!("{file}: {e}"))
    }

    fn jump(s: &mut Session, ticks: u32) -> f32 {
        let mut top = 0f32;
        for t in 0..ticks {
            s.game.step(Input {
                jump: t % 50 == 5,
                ..Input::default()
            });
            top = top.max(s.game.pose.feet.y - s.game.court.floor(s.game.pose.feet, 0.3, 0.));
        }
        top
    }

    #[test]
    fn a_rules_reload_waits_for_the_next_run() -> Result<(), Error> {
        let mut s = Session::default();
        s.restart();
        let mut reference = Session::default();
        reference.restart();
        let before = jump(&mut s, 30);
        assert_eq!(before, jump(&mut reference, 30));
        let note = s.apply_tuning(
            "flight.toml",
            &FLIGHT.replacen("jump_speed = 9.4 ", "jump_speed = 18.0 ", 1),
        )?;
        assert_eq!(note, "Rules tuning applies at the next restart");
        // The run in progress keeps its rules, so it plays out identically.
        assert_eq!(s.game.feel, feel::EMBEDDED);
        assert_eq!(jump(&mut s, 150), jump(&mut reference, 150));
        assert_eq!(s.game.pose, reference.game.pose);
        // A restart, a lantern run or a new scene takes the edit.
        s.reset();
        assert_eq!(s.game.feel.motion.jump_speed, 18.);
        let restarted = jump(&mut s, 60);
        assert!(restarted > before * 3., "{restarted} against {before}");
        s.resume_journey(Progress::default());
        assert_eq!(s.game.feel.motion.jump_speed, 18.);
        Ok(())
    }

    #[test]
    fn a_camera_reload_applies_at_once_and_survives_a_restart() -> Result<(), Error> {
        let mut s = Session::default();
        s.restart();
        s.apply_tuning(
            "camera.toml",
            &CAMERA.replacen("fov = 55.0 ", "fov = 62.0 ", 1),
        )?;
        assert_eq!(s.camera.tune.lens.fov, 62.);
        s.reset();
        assert_eq!(s.camera.tune.lens.fov, 62.);
        s.resume_journey(Progress::default());
        assert_eq!(s.camera.tune.lens.fov, 62.);
        Ok(())
    }

    #[test]
    fn a_rejected_file_keeps_the_previous_values() {
        let mut s = Session::default();
        let edited = FLIGHT.replacen("run = 8.9 ", "run = 99.0 ", 1);
        let error = s
            .apply_tuning("flight.toml", &edited)
            .map_err(|e| e.to_string());
        assert_eq!(
            error,
            Err("line 10: motion.run: 99.0 is outside the range 1 to 30".into())
        );
        assert_eq!(s.feel, feel::EMBEDDED);
        let error = s.apply_tuning("camera.toml", "[lens]\nfov = 55.0 # deg\n");
        assert!(error.is_err());
        assert_eq!(s.camera.tune, camera::Tuning::default());
    }

    // A live session can widen the zoom range and save a zoom inside it.
    // The save reads back unchanged, and opens within the running range.
    #[test]
    fn a_saved_zoom_from_a_wider_range_opens_within_the_running_range() -> Result<(), Error> {
        let mut s = Session::default();
        s.apply_tuning(
            "camera.toml",
            &CAMERA.replacen("max = 9.5 ", "max = 12.0 ", 1),
        )?;
        s.camera.distance = 11.;
        let profile = s.profile();
        assert_eq!(profile.distance, 11.);
        let opened = Session::welcome(profile, None);
        assert_eq!(
            opened.camera.distance,
            camera::Tuning::default().distance.max
        );
        Ok(())
    }

    #[test]
    fn the_watched_layout_files_are_the_rules_layout_files() {
        let watched: Vec<&str> = FILES[LAYOUT..]
            .iter()
            .map(|f| f.trim_start_matches("layout/"))
            .collect();
        assert_eq!(watched, layout::FILES);
        assert_eq!(LAYOUT_FILES.map(|f| f.0), layout::FILES);
    }

    #[test]
    fn lanterns_follow_the_run_without_changing_the_court() -> Result<(), String> {
        let mut s = Session::default();
        s.restart();
        let solids = s.game.court.solids.clone();
        apply(
            &mut s,
            &edited_layout("square.toml", "radius = [1.0", "radius = [2.0"),
        )?;
        assert_eq!(s.game.layout.square.lighting.radius[0], 1.);
        s.reset();
        assert_eq!(s.game.layout.square.lighting.radius[0], 2.);
        assert_eq!(s.game.court.solids.len(), solids.len());
        for (a, b) in s.game.court.solids.iter().zip(solids) {
            assert_eq!((a.min, a.max, a.kind), (b.min, b.max, b.kind));
        }
        assert!(
            apply(
                &mut s,
                &edited_layout("square.toml", "radius = [1.0", "radius = [0.0")
            )
            .is_err()
        );
        assert_eq!(s.layout.square.lighting.radius[0], 2.);
        Ok(())
    }
    #[test]
    fn a_layout_reload_waits_for_the_next_run() -> Result<(), String> {
        let mut s = Session::default();
        s.restart();
        assert_eq!(s.game.court.floor(ON_THE_PIER, 0.3, 0.), 4.31);
        let note = apply(&mut s, &edited_layout("square.toml", PIER, MOVED_PIER))?;
        assert_eq!(
            note,
            "Layout applies at the next restart, collision and scenery together"
        );
        // The run in progress keeps the court it started with.
        assert_eq!(s.game.layout, layout::EMBEDDED);
        assert_eq!(s.game.court.floor(ON_THE_PIER, 0.3, 0.), 4.31);
        // A restart takes the edit and the mask can no longer stand there.
        s.reset();
        assert_eq!(s.game.layout, s.layout);
        assert_eq!(s.game.court.floor(ON_THE_PIER, 0.3, 0.), 0.);
        // So do a journey, a lantern run and the bell comparison.
        s.resume_journey(Progress::default());
        assert_eq!(s.game.layout, s.layout);
        s.start_run(cf_gameplay::flight::journey::Place::Canal);
        assert_eq!(s.game.layout, s.layout);
        s.compare(super::super::gesture::Style::Carry);
        assert_eq!(s.game.layout, s.layout);
        Ok(())
    }

    #[test]
    fn a_malformed_layout_keeps_the_previous_one() {
        let mut s = Session::default();
        let refused = |s: &mut Session, file: &str, from: &str, to: &str| {
            apply(s, &edited_layout(file, from, to))
                .err()
                .unwrap_or_default()
        };
        assert_eq!(
            refused(
                &mut s,
                "square.toml",
                "size = [1.65, 4.31, 2.35]",
                "size = [1.65, 0.0, 2.35]"
            ),
            "square.toml: line 45: mirrored.pier.size: 0.0 is outside the range 0.001 to 100"
        );
        assert_eq!(
            refused(&mut s, "world.toml", "ceiling = 17.0", "ceiling = 19.0"),
            "world.toml: bounds.ceiling: changes only with a new build"
        );
        assert_eq!(s.layout, layout::EMBEDDED);
    }

    fn positions(m: &crate::flight::mesh::Mesh) -> Vec<[f32; 3]> {
        m.vertices.iter().map(|v| v.position).collect()
    }

    // The accepted path: a square box moves in the rules and in the picture
    // at the same restart, and not before.
    #[test]
    fn an_accepted_square_layout_redraws_the_square_at_the_restart() -> Result<(), String> {
        use crate::flight::districts::{FROM_THE_COURT, bake, bake_in};
        let mut s = Session::default();
        s.restart();
        apply(&mut s, &edited_layout("square.toml", PIER, MOVED_PIER))?;
        // The window re-bakes from the running layout, still the built one.
        for place in FROM_THE_COURT {
            assert_eq!(
                positions(&bake_in(place, &s.game.layout)),
                positions(&bake(place))
            );
        }
        s.reset();
        assert_eq!(s.game.court.floor(ON_THE_PIER, 0.3, 0.), 0.);
        let free = bake_in(None, &s.game.layout);
        assert_ne!(positions(&free), positions(&bake(None)));
        // The drawn pier now stands where the collision does.
        let moved = s.game.court.solids[1];
        let drawn = free.vertices.iter().any(|v| {
            let [x, _, z] = v.position;
            (x - moved.min.x).abs() < 1e-4 && (moved.min.z..=moved.max.z).contains(&z)
        });
        assert!(drawn, "{moved:?}");
        Ok(())
    }

    // The refused path: an edit a restart cannot draw is named and nothing
    // is applied, even the square box edited alongside it.
    #[test]
    fn an_edit_the_picture_cannot_follow_is_refused_by_name() {
        let mut s = Session::default();
        let ox = apply(
            &mut s,
            &edited_layout(
                "square.toml",
                "ox = [11.2, 0.0, -15.8]",
                "ox = [11.8, 0.0, -15.8]",
            ),
        );
        assert_eq!(
            ox,
            Err("square.toml: place.ox[0]: changes only with a new build".into())
        );
        // The city's kerb and edge rails lie along a terrace and the
        // crowd stands on it, none of them drawn for it: refused.
        let tall = apply(
            &mut s,
            &edited_layout(
                "square.toml",
                "center = [20.5, 0.84, 12.0]",
                "center = [20.5, 0.99, 12.0]",
            ),
        );
        assert_eq!(
            tall,
            Err("square.toml: mirrored.terrace.center[1]: changes only with a new build".into())
        );
        // The Ox's body box collides but is drawn by the Ox's own model.
        let body = apply(
            &mut s,
            &edited_layout("square.toml", "lift = 2.03", "lift = 2.28"),
        );
        assert_eq!(
            body,
            Err("square.toml: ox_body.lift: changes only with a new build".into())
        );
        let mut both = edited_layout("square.toml", PIER, MOVED_PIER);
        both[5].1 = both[5].1.replacen(
            "center = [0.0, 3.7, 0.0]           # m",
            "center = [0.0, 3.9, 0.0]           # m",
            1,
        );
        assert_eq!(
            apply(&mut s, &both),
            Err("canal.toml: solid.bridge_deck.center[1]: changes only with a new build".into())
        );
        assert_eq!(s.layout, layout::EMBEDDED);
        // Rewriting a number in another form is not an edit.
        let same = edited_layout("canal.toml", "reach = 7.915", "reach = 7.9150");
        assert!(apply(&mut s, &same).is_ok());
    }

    /// A scratch directory for watcher tests, removed by exact path.
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(tag: &str) -> std::io::Result<Self> {
            let dir = std::env::temp_dir().join(format!("cf-tuning-{tag}-{}", std::process::id()));
            std::fs::create_dir_all(&dir)?;
            Ok(Self(dir))
        }
        fn write(&self, name: &str, text: &str) -> std::io::Result<()> {
            std::fs::write(self.0.join(name), text)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            for name in FILES {
                let _ = std::fs::remove_file(self.0.join(name));
            }
            let _ = std::fs::remove_dir(self.0.join("layout"));
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn an_override_directory_loads_on_the_first_look() -> std::io::Result<()> {
        let dir = Scratch::new("first")?;
        dir.write(
            "camera.toml",
            &CAMERA.replacen("fov = 55.0 ", "fov = 61.0 ", 1),
        )?;
        let mut s = Session::default();
        s.watch = Watch::at(dir.0.clone());
        assert!(s.poll_tuning_at(Instant::now()));
        assert_eq!(s.camera.tune.lens.fov, 61.);
        Ok(())
    }

    #[test]
    fn an_edited_layout_set_is_read_together_and_a_bad_one_reported_once() -> std::io::Result<()> {
        let dir = Scratch::new("layout")?;
        std::fs::create_dir_all(dir.0.join("layout"))?;
        let write = |files: &[(&str, String)]| -> std::io::Result<()> {
            for (name, text) in files {
                dir.write(&format!("layout/{name}"), text)?;
            }
            Ok(())
        };
        let mut s = Session::default();
        s.watch = Watch::at(dir.0.clone());
        let start = Instant::now();
        write(&edited_layout(
            "square.toml",
            "size = [1.65, 4.31, 2.35]",
            "size = [0.0, 4.31, 2.35]",
        ))?;
        assert!(s.poll_tuning_at(start));
        assert_eq!(s.layout, layout::EMBEDDED);
        assert!(!s.poll_tuning_at(start + INTERVAL));
        write(&edited_layout("square.toml", PIER, MOVED_PIER))?;
        assert!(s.poll_tuning_at(start + INTERVAL * 2));
        assert_eq!(s.layout.square.mirrored.pier.center[0], 9.1);
        Ok(())
    }

    #[test]
    fn a_rejected_file_is_read_again_even_with_the_same_time() -> std::io::Result<()> {
        let dir = Scratch::new("retry")?;
        let path = dir.0.join("camera.toml");
        let mut s = Session::default();
        s.watch = Watch::at(dir.0.clone());
        let start = Instant::now();
        dir.write(
            "camera.toml",
            &CAMERA.replacen("fov = 55.0 ", "fov = 15.0 ", 1),
        )?;
        assert!(s.poll_tuning_at(start));
        assert_eq!(s.camera.tune.lens.fov, 55.);
        // The same bad text is not reported again.
        assert!(!s.poll_tuning_at(start + INTERVAL));
        // A rewrite of the same length that keeps the same time still applies.
        let stamp = std::fs::metadata(&path)?.modified()?;
        dir.write(
            "camera.toml",
            &CAMERA.replacen("fov = 55.0 ", "fov = 57.0 ", 1),
        )?;
        std::fs::File::options()
            .write(true)
            .open(&path)?
            .set_modified(stamp)?;
        assert!(s.poll_tuning_at(start + INTERVAL * 2));
        assert_eq!(s.camera.tune.lens.fov, 57.);
        Ok(())
    }

    #[test]
    fn an_oversized_file_is_refused_by_name() -> std::io::Result<()> {
        let dir = Scratch::new("large")?;
        dir.write(
            "flight.toml",
            &format!("{FLIGHT}\n{}", "# padding\n".repeat(8000)),
        )?;
        let error =
            read_capped("flight.toml", &dir.0.join("flight.toml")).map_err(|e| e.to_string());
        assert_eq!(error, Err("flight.toml: is larger than 65536 bytes".into()));
        // A multi-byte character split by the limit still reports the size.
        dir.write("flight.toml", &("#".repeat(MAX_BYTES as usize) + "é"))?;
        let error =
            read_capped("flight.toml", &dir.0.join("flight.toml")).map_err(|e| e.to_string());
        assert_eq!(error, Err("flight.toml: is larger than 65536 bytes".into()));
        let mut s = Session::default();
        s.watch = Watch::at(dir.0.clone());
        s.poll_tuning_at(Instant::now());
        assert_eq!(s.feel, feel::EMBEDDED);
        Ok(())
    }
}

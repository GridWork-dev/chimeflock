//! Independent local records. Automatic writes keep the last good copy.
//! Never replace an unknown version or another running copy's changes.
use super::{
    bindings::Bindings, gpu::Effects, guidance::Level, levels::Levels, panel::Options,
    records::Records,
};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    ceremony::Lesson,
    journey::{Chapter, Lead, Outfit, Outing, Place, Progress},
};
pub(super) use cf_runtime::save::{Issue, Record};
use cf_runtime::save::{Slot, Status as Notice, checksum};
use std::{
    ops::{Deref, DerefMut},
    path::PathBuf,
};

const FILE: &str = "adventure.cf";
const BACKUP: &str = "adventure.previous";
const MAGIC: &[u8; 4] = b"CFAV";
const VERSION: u8 = 3;
// The first 42 bytes retain the original offsets. Version two appends
// spider slots, two Opera rewards and a little-endian race time in ticks.
// Version three keeps that length. Option bits 3 and 4 hold the guidance
// level as a number instead of the two separate guidance toggles.
const ORIGINAL: usize = 42;
const PAYLOAD: usize = ORIGINAL + 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Profile {
    pub journey: Option<Progress>,
    pub options: Options,
    pub keys: Bindings,
    pub distance: f32,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            journey: None,
            options: Options::default(),
            keys: Bindings::default(),
            distance: super::camera::Tuning::default().distance.initial,
        }
    }
}

// The engine stores the bytes. The client names what each problem means.
fn issue_note(issue: Issue) -> &'static str {
    match issue {
        Issue::Unknown => "Different save version. Playing without saving.",
        Issue::Corrupt => "Unreadable save preserved. Saving is off.",
        Issue::Access => "Save folder unavailable. Progress is temporary.",
        Issue::Busy => "Checkpoint pending. Retrying.",
        Issue::Changed => "Another copy saved. This session is read-only.",
    }
}
fn flags(bits: &[bool]) -> u16 {
    bits.iter()
        .enumerate()
        .fold(0, |v, (i, b)| v | (u16::from(*b) << i))
}

// The adventure has its own pair and lock. First-night files are never
// candidates for loading, recovery or replacement.
impl Record for Profile {
    const NAME: &'static str = FILE;
    const PRIOR: &'static str = BACKUP;
    const LOCK: &'static str = ".adventure-writing";

    fn bytes(self) -> Vec<u8> {
        let mut b = Vec::with_capacity(PAYLOAD + 4);
        b.extend(MAGIC);
        b.push(VERSION);
        let o = self.options;
        let e = o.effects;
        let level = o.guidance.code();
        b.extend(
            flags(&[
                o.muted,
                o.steady,
                o.invert,
                level & 1 != 0,
                level & 2 != 0,
                e.bloom,
                e.reflections,
                e.rim,
                e.particles,
            ])
            .to_le_bytes(),
        );
        b.extend(o.sensitivity.to_le_bytes());
        b.extend(self.distance.to_le_bytes());
        self.keys.write(&mut b);
        let j = self.journey.unwrap_or_default();
        b.push(self.journey.map_or(0, |j| j.place.code()));
        b.push(flags(&[
            j.fitted, j.through, j.toy, j.trusted, j.upstream, j.finished,
        ]) as u8);
        b.extend(j.wins.to_le_bytes());
        b.push(match j.lesson {
            Lesson::Charge => 0,
            Lesson::Sweep => 1,
            Lesson::Final => 2,
        });
        b.push(flags(&j.groups.map(|s| s == Species::Beetle)) as u8);
        let a = j.outing;
        b.push(a.chapter as u8);
        b.push(flags(&[
            a.curve, a.tight, a.song, a.fish, a.roof, a.weaver, a.score, a.secret,
        ]) as u8);
        b.extend([
            a.outfit.mask,
            a.outfit.mantle,
            a.outfit.sash,
            a.outfit.dye,
            a.pin as u8,
        ]);
        b.push(flags(&j.groups.map(|s| s == Species::Spider)) as u8);
        b.push(flags(&[a.silk, a.encore]) as u8);
        b.extend(a.rain_best.to_le_bytes());
        b.extend(checksum(&b).to_le_bytes());
        b
    }
    fn parse(b: &[u8]) -> Result<Self, Issue> {
        if !b.starts_with(MAGIC) || b.len() == MAGIC.len() {
            return Err(Issue::Corrupt);
        }
        let end = match b[4] {
            1 => ORIGINAL,
            2 | VERSION => PAYLOAD,
            _ => return Err(Issue::Unknown),
        };
        if b.len() != end + 4 || b[end..] != checksum(&b[..end]).to_le_bytes() {
            return Err(Issue::Corrupt);
        }
        // A version-one checksum occupies exactly the new fields' offsets.
        // Decode the extension only after validating the original length.
        let (spiders, rewards, rain_best) = if end == ORIGINAL {
            if b[41] > Lead::Ox as u8 {
                return Err(Issue::Corrupt);
            }
            (0, 0, 0)
        } else {
            (b[42], b[43], u16::from_le_bytes([b[44], b[45]]))
        };
        let raw = u16::from_le_bytes([b[5], b[6]]);
        let on = |i| raw & (1u16 << i) != 0u16;
        // Older files open at the nearest level to their two toggles.
        let guidance = if b[4] < VERSION {
            Level::from_toggles(on(3), on(4))
        } else {
            Level::from_code(((raw >> 3) & 3) as u8).ok_or(Issue::Corrupt)?
        };
        let read = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let sensitivity = read(7);
        // A retune or a live tuning session can move the zoom range. Any
        // finite zoom is a good save; the camera that opens it clamps it to
        // the range it runs with, so writing and reading back always agree.
        let distance = read(11);
        let keys = Bindings::read(&b[15..29]).ok_or(Issue::Corrupt)?;
        if raw > 511
            || !(0.2..=2.5).contains(&sensitivity)
            || !distance.is_finite()
            || b[30] >= 64
            || b[34] > 7
            || spiders > 7
            || spiders & b[34] != 0
            || rewards > 3
        {
            return Err(Issue::Corrupt);
        }
        let journey = if b[29] == 0 {
            if b[30..end].iter().any(|v| *v != 0) {
                return Err(Issue::Corrupt);
            }
            None
        } else {
            let flag = |i| b[30] & (1u8 << i) != 0u8;
            let outing_flag = |i| b[36] & (1u8 << i) != 0u8;
            let p = Progress {
                place: Place::from_code(b[29]).ok_or(Issue::Corrupt)?,
                fitted: flag(0),
                through: flag(1),
                toy: flag(2),
                trusted: flag(3),
                upstream: flag(4),
                finished: flag(5),
                wins: u16::from_le_bytes([b[31], b[32]]),
                lesson: match b[33] {
                    0 => Lesson::Charge,
                    1 => Lesson::Sweep,
                    2 => Lesson::Final,
                    _ => return Err(Issue::Corrupt),
                },
                groups: std::array::from_fn(|i| {
                    if spiders & (1 << i) != 0 {
                        Species::Spider
                    } else {
                        Species::original(b[34] & (1 << i) != 0)
                    }
                }),
                outing: Outing {
                    chapter: *Chapter::ALL.get(usize::from(b[35])).ok_or(Issue::Corrupt)?,
                    curve: outing_flag(0),
                    tight: outing_flag(1),
                    song: outing_flag(2),
                    fish: outing_flag(3),
                    roof: outing_flag(4),
                    weaver: outing_flag(5),
                    score: outing_flag(6),
                    secret: outing_flag(7),
                    silk: rewards & 1 != 0,
                    encore: rewards & 2 != 0,
                    // Kept beside this file. See `Danced`.
                    danced: false,
                    rain_best,
                    outfit: Outfit {
                        mask: b[37],
                        mantle: b[38],
                        sash: b[39],
                        dye: b[40],
                    },
                    pin: *Lead::ALL.get(usize::from(b[41])).ok_or(Issue::Corrupt)?,
                },
            };
            if !p.valid() {
                return Err(Issue::Corrupt);
            }
            Some(p)
        };
        Ok(Self {
            journey,
            distance,
            keys,
            options: Options {
                muted: on(0),
                steady: on(1),
                invert: on(2),
                guidance,
                sensitivity,
                effects: Effects {
                    bloom: on(5),
                    reflections: on(6),
                    rim: on(7),
                    particles: on(8),
                    inspection: false,
                },
            },
        })
    }
}

impl Record for Records {
    const NAME: &'static str = "lantern-runs.cf";
    const PRIOR: &'static str = "lantern-runs.previous";
    const LOCK: &'static str = ".lantern-runs-writing";

    fn bytes(self) -> Vec<u8> {
        let mut b = b"CFRL\x01".to_vec();
        b.push(flags(&[
            self.free_look,
            self.kite,
            self.toy,
            self.parade,
            self.lotus,
            self.encore,
        ]) as u8);
        for ticks in self.best {
            b.extend(ticks.to_le_bytes());
        }
        b.extend(checksum(&b).to_le_bytes());
        b
    }
    fn parse(b: &[u8]) -> Result<Self, Issue> {
        if !b.starts_with(b"CFRL") || b.len() < 5 {
            return Err(Issue::Corrupt);
        }
        if b[4] != 1 {
            return Err(Issue::Unknown);
        }
        if b.len() != 18 || b[5] & !0b11_1111 != 0 {
            return Err(Issue::Corrupt);
        }
        let value = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        if checksum(&b[..14]) != value(14) {
            return Err(Issue::Corrupt);
        }
        Ok(Self {
            free_look: b[5] & 1 != 0,
            kite: b[5] & 2 != 0,
            toy: b[5] & 4 != 0,
            parade: b[5] & 8 != 0,
            lotus: b[5] & 16 != 0,
            encore: b[5] & 32 != 0,
            best: [value(6), value(10)],
        })
    }
}

// Sound levels have their own small file. Every bit the adventure format
// leaves free is one an older build rejects, and a newer version locks it out
// of the whole journey. Beside the adventure they cost an older build nothing:
// it never opens this file and plays the authored mix.
impl Record for Levels {
    const NAME: &'static str = "sound-levels.cf";
    const PRIOR: &'static str = "sound-levels.previous";
    const LOCK: &'static str = ".sound-levels-writing";

    fn bytes(self) -> Vec<u8> {
        let mut b = b"CFSL\x01".to_vec();
        b.extend(self.codes());
        b.extend(checksum(&b).to_le_bytes());
        b
    }
    fn parse(b: &[u8]) -> Result<Self, Issue> {
        if !b.starts_with(b"CFSL") || b.len() < 5 {
            return Err(Issue::Corrupt);
        }
        if b[4] != 1 {
            return Err(Issue::Unknown);
        }
        if b.len() != 12 || b[8..] != checksum(&b[..8]).to_le_bytes() {
            return Err(Issue::Corrupt);
        }
        Self::from_codes([b[5], b[6], b[7]]).ok_or(Issue::Corrupt)
    }
}

/// Whether this adventure's closing dance is done. The adventure format has no
/// room an older build would accept, so the answer sits beside it. Losing this
/// file only lets the square gather once more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Danced(pub bool);

impl Danced {
    /// Only a finished second outing can have danced. A New game, an older
    /// backup or another build's fresh adventure starts without it.
    pub fn of(journey: Option<Progress>, stored: Self) -> Self {
        Self(stored.0 && journey.is_some_and(|p| p.outing.chapter == Chapter::Home))
    }
}

impl Record for Danced {
    const NAME: &'static str = "last-dance.cf";
    const PRIOR: &'static str = "last-dance.previous";
    const LOCK: &'static str = ".last-dance-writing";

    fn bytes(self) -> Vec<u8> {
        let mut b = b"CFLD\x01".to_vec();
        b.push(u8::from(self.0));
        b.extend(checksum(&b).to_le_bytes());
        b
    }
    fn parse(b: &[u8]) -> Result<Self, Issue> {
        if !b.starts_with(b"CFLD") || b.len() < 5 {
            return Err(Issue::Corrupt);
        }
        if b[4] != 1 {
            return Err(Issue::Unknown);
        }
        if b.len() != 10 || b[5] > 1 || b[6..] != checksum(&b[..6]).to_le_bytes() {
            return Err(Issue::Corrupt);
        }
        Ok(Self(b[5] == 1))
    }
}

pub(super) type Archive = Store<Profile>;
pub(super) type DanceStore = Store<Danced>;
pub(super) type RecordStore = Store<Records>;
pub(super) type LevelStore = Store<Levels>;

/// An engine save slot in the game's folder, with the game's messages.
pub(super) struct Store<T>(Slot<T>);
impl<T> Deref for Store<T> {
    type Target = Slot<T>;
    fn deref(&self) -> &Slot<T> {
        &self.0
    }
}
impl<T> DerefMut for Store<T> {
    fn deref_mut(&mut self) -> &mut Slot<T> {
        &mut self.0
    }
}
impl<T: Record> Store<T> {
    pub fn local() -> Self {
        let Some(home) = std::env::home_dir() else {
            return Self(Slot::unavailable(Issue::Access));
        };
        Self::open(home.join("Library/Application Support/Chimeflock"))
    }
    pub fn open(folder: PathBuf) -> Self {
        Self(Slot::open(folder))
    }
    // Forward the calls that take the stored record back as an argument.
    pub fn profile(&self) -> T {
        self.0.profile()
    }
    pub fn sync(&mut self, p: T) {
        self.0.sync(p);
    }
    pub fn flush(&mut self, p: T) {
        self.0.flush(p);
    }
    pub fn notice(&self) -> Option<&'static str> {
        self.blocked().map(issue_note).or_else(|| {
            if self.pending() {
                Some(issue_note(Issue::Busy))
            } else {
                self.recovered().then_some(RESTORED)
            }
        })
    }
}

impl Store<Danced> {
    /// The dance belongs to the adventure beside it, so that file goes
    /// first. While it is refused, still waiting to be written or no longer
    /// ours, leave this one as it was too.
    pub fn follow(&mut self, story: &mut Archive, danced: Danced, closing: bool) {
        let kept = self.profile() == danced && !self.pending() && !self.recovered();
        if kept || self.blocked().is_some() {
            return;
        }
        // Dancing changes nothing in the adventure, so its own save would
        // not notice another copy's. Ask the disk before the rare write.
        if story.pending() || story.recovered() || !story.confirm() {
            return;
        }
        if closing {
            self.flush(danced);
        } else {
            self.sync(danced);
        }
    }
}

const RESTORED: &str = "Restored your last intact checkpoint.";
const RECORDS_RESTORED: &str = "Restored times, stamps and flight steering.";

impl Store<Profile> {
    /// Keep a completed repair on the opening title until the player
    /// leaves. A real pending or blocked write stays visible on every visit.
    /// A still menu only needs a redraw when the displayed message changes.
    pub fn update_notice(
        &mut self,
        book: &mut RecordStore,
        levels: &mut LevelStore,
        title: bool,
        shown: &mut Option<&'static str>,
    ) -> bool {
        if !title {
            self.dismiss_repair();
            book.dismiss_repair();
            levels.dismiss_repair();
        }
        let next = self
            .combined_notice(book, title)
            .or_else(|| levels.level_note(title));
        std::mem::replace(shown, next) != next
    }

    /// A warning wins over a recovery for the same slot. Keep the opening
    /// recovery visible after automatic repair, even if the other slot failed.
    pub fn combined_notice(&self, book: &RecordStore, title: bool) -> Option<&'static str> {
        use Notice::*;
        match (self.status(title), book.status(title)) {
            (None, None) => None,
            (Some(Restored), None) => Some(RESTORED),
            (None, Some(Restored)) => Some(RECORDS_RESTORED),
            (_, None) => self.notice(),
            (None, _) => book.record_note(),
            (Some(a), Some(b)) => Some(match (a, b) {
                (Blocked, Blocked) => "Checkpoints and records are temporary.",
                (Blocked, Pending) => "Checkpoint read-only. Records pending.",
                (Blocked, Restored) => "Checkpoint read-only. Records restored.",
                (Pending, Blocked) => "Checkpoint pending. Records are temporary.",
                (Pending, Pending) => "Saving delayed. Retrying both files.",
                (Pending, Restored) => "Checkpoint pending. Records restored.",
                (Restored, Blocked) => "Checkpoint restored. Records are temporary.",
                (Restored, Pending) => "Checkpoint restored. Records pending.",
                (Restored, Restored) => "Checkpoint and records restored.",
            }),
        }
    }
}

impl Store<Records> {
    pub fn record_note(&self) -> Option<&'static str> {
        self.status(false).map(|status| match status {
            Notice::Blocked => "Times, stamps and flight steering are temporary.",
            Notice::Pending => "Records pending. Retrying.",
            Notice::Restored => RECORDS_RESTORED,
        })
    }
}

impl Store<Levels> {
    /// The least important of the three. Shown only when the journey and the
    /// route book have nothing to report.
    fn level_note(&self, title: bool) -> Option<&'static str> {
        self.status(title).map(|status| match status {
            Notice::Blocked => "Sound levels are temporary.",
            Notice::Pending => "Sound levels pending. Retrying.",
            Notice::Restored => "Restored your sound levels.",
        })
    }
}

#[cfg(test)]
mod tests {
    mod adventure;
    mod dance;
    mod levels;
    mod recovery;
    use super::*;
    use cf_runtime::save::{LIMIT as SNAPSHOT_LIMIT, replace};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::{
        fs::{self, File},
        io,
        path::Path,
        time::{Duration, Instant},
    };
    struct Folder(PathBuf);
    impl Folder {
        fn new() -> io::Result<Self> {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/night-tests");
            fs::create_dir_all(&here)?;
            let root = here.join(format!(
                "{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root)?;
            Ok(Self(root))
        }
        fn open(&self) -> Archive {
            Archive::open(self.0.clone())
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn an_adventure_and_its_place_codes_round_trip() {
        let bytes = [
            67, 70, 65, 86, 3, 195, 1, 0, 0, 128, 63, 205, 204, 204, 64, 0, 1, 2, 3, 11, 5, 6, 7,
            8, 9, 3, 1, 2, 0, 5, 63, 3, 0, 2, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 219, 255, 58, 31,
        ];
        let restored = Profile::parse(&bytes).ok();
        assert_eq!(
            restored.and_then(|p| p.journey).map(|j| j.place),
            Some(Place::Canal)
        );
        assert_eq!(
            restored.map(Profile::bytes).as_deref(),
            Some(bytes.as_slice())
        );
        for (place, code) in [
            (Place::Aviary, 1),
            (Place::Street, 2),
            (Place::Square, 3),
            (Place::Garden, 4),
            (Place::Canal, 5),
            (Place::Opera, 6),
        ] {
            assert_eq!(place.code(), code);
            assert_eq!(Place::from_code(code), Some(place));
        }
        assert_eq!(Place::from_code(7), None);
    }
    fn trip() -> Profile {
        let mut settings = Profile {
            journey: Some(Progress {
                fitted: true,
                through: true,
                place: Place::Canal,
                lesson: Lesson::Final,
                wins: 3,
                toy: true,
                trusted: true,
                finished: true,
                groups: [Species::Starling, Species::Beetle, Species::Beetle],
                upstream: true,
                outing: Outing::default(),
            }),
            distance: 6.4,
            ..Profile::default()
        };
        settings.options.muted = true;
        settings.options.steady = true;
        settings.options.effects.bloom = false;
        settings.keys.bind_key(4, winit::keyboard::KeyCode::KeyG);
        settings.keys.bind_pad(3, gilrs::Button::South);
        settings
    }
    #[test]
    fn the_route_book_keeps_each_festival_stamp_independent_of_aim_and_times() {
        let mut bytes = Records::default().bytes();
        assert_eq!(bytes.len(), 18);
        for marks in 0u8..=255 {
            bytes[5] = marks;
            let sum = checksum(&bytes[..14]).to_le_bytes();
            bytes[14..].copy_from_slice(&sum);
            let result = Records::parse(&bytes);
            if marks < 64 {
                assert_eq!(
                    result.map(Records::bytes),
                    Ok(bytes.clone()),
                    "unreadable marks: {marks}"
                );
            } else {
                assert_eq!(
                    result,
                    Err(Issue::Corrupt),
                    "ignored unrecognized flags: {marks}"
                );
            }
        }
    }

    #[test]
    fn records_are_independent_of_the_story_and_recover_the_previous_run() -> io::Result<()> {
        let dir = Folder::new()?;
        dir.open().sync(trip());
        let open = || RecordStore::open(dir.0.clone());
        let mut stale = open();
        let mut books = open();
        let book = Records {
            best: [924, 0],
            free_look: true,
            kite: true,
            lotus: true,
            ..Records::default()
        };
        books.sync(book);
        let route = dir.0.join(Records::NAME);
        let bytes = fs::read(&route)?;
        for i in 0..bytes.len() {
            let mut altered = bytes.clone();
            altered[i] ^= 1;
            assert!(
                Records::parse(&altered).is_err(),
                "unchecked record byte {i}"
            );
            assert!(Records::parse(&bytes[..i]).is_err());
        }
        stale.sync(book);
        assert_eq!(stale.blocked(), Some(Issue::Changed));
        assert_eq!(open().profile(), book);
        books.sync(Records {
            best: [905, 1038],
            ..book
        });
        fs::write(&route, b"CFRL\x01torn")?;
        assert_eq!(open().profile(), book);
        fs::write(&route, b"CFRL\x02future")?;
        let mut future = open();
        future.sync(book);
        assert_eq!(future.blocked(), Some(Issue::Unknown));
        assert_eq!(fs::read(&route)?, b"CFRL\x02future");
        assert_eq!(fs::read(dir.0.join(FILE))?, trip().bytes());
        assert!(!dir.0.join(BACKUP).exists());
        Ok(())
    }

    #[test]
    fn every_byte_is_checked_and_impossible_progress_is_rejected() {
        let p = trip();
        let bytes = p.bytes();
        assert_eq!(Profile::parse(&bytes), Ok(p));
        for i in 0..bytes.len() {
            let mut bad = bytes.clone();
            bad[i] ^= 1;
            assert!(Profile::parse(&bad).is_err());
            assert!(Profile::parse(&bytes[..i]).is_err());
        }
        let mut p = p;
        if let Some(j) = &mut p.journey {
            j.wins = 0;
        }
        assert_eq!(Profile::parse(&p.bytes()), Err(Issue::Corrupt));
        let mut p = trip();
        p.distance = f32::NAN;
        assert_eq!(Profile::parse(&p.bytes()), Err(Issue::Corrupt));
    }
    // The zoom range lives in content/tuning/camera.toml and a development
    // build can widen it live. A save made under any range reads back exactly,
    // so the store check passes; the camera clamps it when the save opens.
    #[test]
    fn a_zoom_outside_the_tuned_range_is_kept_not_corrupt() {
        let zoom = super::super::camera::Tuning::default().distance;
        assert_eq!(Profile::default().distance, zoom.initial);
        for saved in [12., 1.5, 6.4] {
            let p = Profile {
                distance: saved,
                ..trip()
            };
            assert_eq!(Profile::parse(&p.bytes()), Ok(p));
        }
        let p = Profile {
            distance: f32::INFINITY,
            ..trip()
        };
        assert_eq!(Profile::parse(&p.bytes()), Err(Issue::Corrupt));
    }
    #[test]
    fn a_newer_version_or_unreadable_only_file_never_gets_replaced() -> io::Result<()> {
        let path = Folder::new()?;
        let primary = path.0.join(FILE);
        // The newer file must be refused as unknown, not as a short one.
        for (original, issue) in [
            (&b"CFAV\x04future"[..], Issue::Unknown),
            (b"unexpected", Issue::Corrupt),
        ] {
            fs::write(&primary, original)?;
            let mut a = path.open();
            assert!(a.notice().is_some());
            assert_eq!(a.blocked(), Some(issue));
            a.sync(trip());
            assert_eq!(fs::read(&primary)?, original);
        }
        Ok(())
    }
    #[test]
    fn a_story_write_cannot_lose_a_concurrent_personal_best() -> io::Result<()> {
        let path = Folder::new()?;
        let mut book = RecordStore::open(path.0.clone());
        let mut records = book.profile();
        assert!(records.finish(Place::Street, 915));
        let guard = File::create_new(path.0.join(Profile::LOCK))?;
        guard.try_lock()?;
        book.sync(records);
        drop(guard);
        assert_eq!(book.record_note(), None);
        assert_eq!(RecordStore::open(path.0.clone()).profile(), records);
        assert_eq!(path.open().profile(), Profile::default());
        Ok(())
    }
    #[test]
    fn stale_instance_cannot_replace_the_live_checkpoint() -> io::Result<()> {
        let path = Folder::new()?;
        let mut a = path.open();
        let mut b = path.open();
        a.sync(trip());
        assert_eq!(a.notice(), None);
        b.sync(Profile {
            distance: 8.,
            ..Profile::default()
        });
        assert_eq!(b.blocked(), Some(Issue::Changed));
        assert_eq!(path.open().profile(), trip());
        Ok(())
    }
    #[test]
    fn a_partial_update_preserves_the_backup_and_all_saved_settings() -> io::Result<()> {
        let path = Folder::new()?;
        let mut a = path.open();
        let p = trip();
        a.sync(p);
        assert_eq!(a.notice(), None);
        assert_eq!(path.open().profile(), p);
        fs::write(path.0.join(".staging-interrupted"), &p.bytes()[..8])?;
        assert_eq!(path.open().profile(), p);
        let next = Profile { distance: 5., ..p };
        a.sync(next);
        assert_eq!(path.open().profile(), next);
        fs::write(path.0.join(FILE), b"CFAV\x01partial")?;
        let mut restored = path.open();
        assert!(restored.recovered());
        assert_eq!(restored.profile(), p);
        restored.sync(p);
        assert_eq!(path.open().notice(), None);
        assert_eq!(fs::read(path.0.join(BACKUP))?, p.bytes());
        assert_eq!(path.open().profile(), p);
        Ok(())
    }
}

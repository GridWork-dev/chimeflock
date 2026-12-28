//! Small binary records saved as a primary and a previous copy. Writes go
//! to a sibling file that is synced and renamed into place, so a failure
//! never truncates the primary. Before a write the slot takes a lock file
//! and checks that both copies still hold the bytes it last saw, so a stale
//! process cannot replace another's progress. A newer version is never
//! replaced: an `Unknown` copy blocks the slot. The host supplies each
//! record's encoding, names and messages.
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// The default read limit for a record, in bytes.
pub const LIMIT: usize = 1024;

/// Why a record cannot be read or written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    /// A version this build does not know. Never replaced.
    Unknown,
    /// Unreadable or inconsistent bytes.
    Corrupt,
    /// The folder or a file cannot be used.
    Access,
    /// Another writer holds the lock for now.
    Busy,
    /// Another writer changed a copy since this slot read it.
    Changed,
}

/// What a slot has to report, most important first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Blocked,
    Pending,
    Restored,
}

// A corruption check, independent of device byte order and Rust layout.
/// 32-bit FNV-1a.
pub fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2166136261u32, |a, b| {
        (a ^ u32::from(*b)).wrapping_mul(16777619)
    })
}

/// One kind of saved record: its file names, lock and encoding.
pub trait Record: Copy + Default + PartialEq {
    const NAME: &'static str;
    const PRIOR: &'static str;
    const LOCK: &'static str;
    /// Copies longer than this are never authorized for replacement.
    const LIMIT: usize = LIMIT;
    fn bytes(self) -> Vec<u8>;
    fn parse(bytes: &[u8]) -> Result<Self, Issue>;
}

/// Read at most `LIMIT + 1` bytes of a regular file. A missing file is
/// `None`; anything else that is not a readable file is `Access`.
pub fn read(path: &Path) -> Result<Option<Vec<u8>>, Issue> {
    read_limited(path, LIMIT)
}

fn read_limited(path: &Path, limit: usize) -> Result<Option<Vec<u8>>, Issue> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Ok(m) if m.is_file() => {}
        _ => return Err(Issue::Access),
    }
    // One extra byte distinguishes a full snapshot from a prefix. A prefix
    // can identify a future version but must never authorize a replacement.
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take((limit + 1) as u64).read_to_end(&mut bytes))
        .map_err(|_| Issue::Access)?;
    Ok(Some(bytes))
}

/// Atomically replace `folder/name` with `bytes` through [`stage`].
pub fn replace(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    stage(folder, name, bytes, |tmp| {
        fs::rename(tmp, folder.join(name))
    })
}
/// Write `bytes` to a new sibling file, sync it, then let `install` move it
/// into place. On any failure the sibling is removed and nothing else is
/// touched.
pub fn stage(
    folder: &Path,
    name: &str,
    bytes: &[u8],
    install: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    // The sibling file is never a candidate on load. A failed write cannot
    // truncate the active file. Leave an interrupted sibling alone.
    // A reused process ID must not search an unbounded list of old
    // names on the input thread. create_new still arbitrates collisions.
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = folder.join(format!(".staging-{}-{stamp}-{name}", std::process::id()));
    let mut file = File::create_new(&tmp)?;
    let result = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| install(&tmp));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// One record's primary and previous copies in a folder, with the bytes
/// last seen on disk. See the module notes for the rules it keeps.
pub struct Slot<T> {
    folder: PathBuf,
    primary: Option<Vec<u8>>,
    backup: Option<Vec<u8>>,
    last: T,
    blocked: Option<Issue>,
    retry_at: Option<Instant>,
    recovered: bool,
    repaired: bool,
}
impl<T: Record> Slot<T> {
    /// A slot that never reads or writes, reporting `problem`.
    pub fn unavailable(problem: Issue) -> Self {
        Self {
            folder: PathBuf::new(),
            primary: None,
            backup: None,
            last: T::default(),
            blocked: Some(problem),
            retry_at: None,
            recovered: false,
            repaired: false,
        }
    }
    /// Read both copies from `folder`. A slot that cannot load is blocked.
    pub fn open(folder: PathBuf) -> Self {
        match Self::load(folder) {
            Ok(a) => a,
            Err(reason) => Self::unavailable(reason),
        }
    }
    fn load(folder: PathBuf) -> Result<Self, Issue> {
        let primary = read_limited(&folder.join(T::NAME), T::LIMIT)?;
        let other = read_limited(&folder.join(T::PRIOR), T::LIMIT)?;
        let older = other.as_deref().map(T::parse).transpose();
        let current = primary.as_deref().map(T::parse).transpose();
        let (last, recovered) = match current {
            Ok(Some(p)) => (p, false),
            Err(Issue::Unknown) => return Err(Issue::Unknown),
            Ok(None) if other.is_none() => (T::default(), false),
            _ => (older?.ok_or(Issue::Corrupt)?, true),
        };
        // Either intact copy may still be played when its sibling exceeds
        // the read limit. Keep both files read-only in that case.
        let oversized = primary
            .iter()
            .chain(&other)
            .any(|bytes| bytes.len() > T::LIMIT);
        let blocked = match older {
            Err(Issue::Unknown) => Some(Issue::Unknown),
            _ if oversized => Some(Issue::Corrupt),
            _ => None,
        };
        Ok(Self {
            folder,
            primary,
            backup: other,
            last,
            blocked,
            retry_at: None,
            recovered,
            repaired: false,
        })
    }
    /// The record as last loaded or stored.
    pub fn profile(&self) -> T {
        self.last
    }
    /// Why the slot no longer writes, if it stopped.
    pub fn blocked(&self) -> Option<Issue> {
        self.blocked
    }
    /// Look at the disk without writing. True while both copies are still the
    /// ones this slot last saw. A rival's write blocks the slot, as finding
    /// it during a save would. An unreadable folder says nothing either way.
    pub fn confirm(&mut self) -> bool {
        if self.blocked.is_some() {
            return false;
        }
        let same = |name, seen: &Option<Vec<u8>>| {
            read_limited(&self.folder.join(name), T::LIMIT).map(|now| now == *seen)
        };
        match (same(T::NAME, &self.primary), same(T::PRIOR, &self.backup)) {
            (Ok(true), Ok(true)) => true,
            (Ok(_), Ok(_)) => {
                self.blocked = Some(Issue::Changed);
                false
            }
            _ => false,
        }
    }
    /// A write is waiting for a retry.
    pub fn pending(&self) -> bool {
        self.retry_at.is_some()
    }
    /// The record came from the previous copy and is not yet stored again.
    pub fn recovered(&self) -> bool {
        self.recovered
    }
    /// A recovered record has since been stored as the primary.
    pub fn repaired(&self) -> bool {
        self.repaired
    }
    /// Stop reporting a completed repair.
    pub fn dismiss_repair(&mut self) {
        self.repaired = false;
    }
    /// The most important state to report. A completed repair counts only
    /// when `with_repair` is set.
    pub fn status(&self, with_repair: bool) -> Option<Status> {
        if self.blocked.is_some() {
            Some(Status::Blocked)
        } else if self.retry_at.is_some() {
            Some(Status::Pending)
        } else if self.recovered || (with_repair && self.repaired) {
            Some(Status::Restored)
        } else {
            None
        }
    }
    /// Test hooks: inspect or move the next retry.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn retry_at(&self) -> Option<Instant> {
        self.retry_at
    }
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn set_retry_at(&mut self, due: Option<Instant>) {
        self.retry_at = due;
    }
    /// Test hook: rotate and publish an already staged file, as a write does.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn install_staged(&mut self, directory: &File, staged: &Path) -> io::Result<()> {
        self.install(directory, staged)
    }
    /// Give the latest state one last nonblocking attempt on exit.
    pub fn flush(&mut self, p: T) {
        self.attempt(p, true);
    }
    pub fn sync(&mut self, p: T) {
        self.attempt(p, false);
    }
    fn attempt(&mut self, p: T, closing: bool) {
        if self.blocked.is_some() {
            return;
        }
        // Reverting a pending preference change on a fresh install must
        // not create an empty profile. A renamed file may still need fsync.
        if self.last == p && !self.recovered && (self.retry_at.is_none() || self.primary.is_none())
        {
            self.retry_at = None;
            return;
        }
        if !closing && self.retry_at.is_some_and(|due| Instant::now() < due) {
            return;
        }
        // Retry a momentary lock on the next redraw. Persistent contention
        // and disk errors back off without sleeping in the input thread.
        self.retry_at = match self.store(p) {
            Ok(()) => None,
            Err(Issue::Busy) if self.retry_at.is_none() => Some(Instant::now()),
            Err(Issue::Busy) => Some(Instant::now() + Duration::from_millis(150)),
            Err(Issue::Access) => Some(Instant::now() + Duration::from_secs(1)),
            Err(e) => {
                self.blocked = Some(e);
                None
            }
        };
    }
    fn store(&mut self, p: T) -> Result<(), Issue> {
        let bytes = p.bytes();
        if T::parse(&bytes)? != p {
            return Err(Issue::Corrupt);
        }
        fs::create_dir_all(&self.folder).map_err(|_| Issue::Access)?;
        let guard = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.folder.join(T::LOCK))
            .map_err(|_| Issue::Access)?;
        guard.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Issue::Busy,
            TryLockError::Error(_) => Issue::Access,
        })?;
        if read_limited(&self.folder.join(T::NAME), T::LIMIT)? != self.primary
            || read_limited(&self.folder.join(T::PRIOR), T::LIMIT)? != self.backup
        {
            return Err(Issue::Changed);
        }
        // A successful rename already changed what a later writer will
        // read, even if syncing the directory fails afterwards. Track it
        // immediately so a retry never mistakes our own rename for a rival.
        let directory = File::open(&self.folder).map_err(|_| Issue::Access)?;
        // A reverted change can leave a retry pending on an older encoding.
        // Compare profiles so neither generation is rewritten just to upgrade
        // the format. A post-rename retry must still sync the directory.
        if self.last != p || self.recovered {
            // Finish writing the next primary before touching either generation.
            let folder = self.folder.clone();
            stage(&folder, T::NAME, &bytes, |tmp| {
                self.install(&directory, tmp)
            })
            .map_err(|_| Issue::Access)?;
            self.primary = Some(bytes);
            self.last = p;
            self.repaired |= self.recovered;
            self.recovered = false;
        }
        directory.sync_all().map_err(|_| Issue::Access)?;
        Ok(())
    }

    fn install(&mut self, directory: &File, staged: &Path) -> io::Result<()> {
        let publish = || fs::rename(staged, self.folder.join(T::NAME));
        let Some(previous) = self.primary.as_deref().filter(|_| !self.recovered) else {
            return publish();
        };
        let rotated = self.backup.as_deref() != Some(previous);
        if rotated {
            replace(&self.folder, T::PRIOR, previous)?;
        }
        let result = directory.sync_all().and_then(|()| publish());
        if rotated {
            // Preserve a distinct earlier generation if the new primary
            // never landed. If rollback itself fails, the duplicate of
            // the current good primary is still safe to use on retry.
            if result.is_err()
                && let Some(older) = &self.backup
                && replace(&self.folder, T::PRIOR, older).is_ok()
            {
                let _ = directory.sync_all();
            } else {
                self.backup = Some(previous.to_vec());
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One byte behind a magic, a version and a checksum.
    #[derive(Clone, Copy, Default, PartialEq, Debug)]
    struct Count(u8);
    impl Record for Count {
        const NAME: &'static str = "count.bin";
        const PRIOR: &'static str = "count.previous";
        const LOCK: &'static str = ".count-writing";
        fn bytes(self) -> Vec<u8> {
            let mut b = vec![b'C', 1, self.0];
            b.extend(checksum(&b).to_le_bytes());
            b
        }
        fn parse(b: &[u8]) -> Result<Self, Issue> {
            match b {
                [b'C', 1, n, sum @ ..] if sum == checksum(&b[..3]).to_le_bytes() => Ok(Self(*n)),
                [b'C', 1, ..] | [] | [_] => Err(Issue::Corrupt),
                [b'C', _, ..] => Err(Issue::Unknown),
                _ => Err(Issue::Corrupt),
            }
        }
    }

    struct Folder(PathBuf);
    impl Folder {
        fn new(tag: &str) -> io::Result<Self> {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path =
                std::env::temp_dir().join(format!("cf-save-{tag}-{}-{stamp}", std::process::id()));
            fs::create_dir(&path)?;
            Ok(Self(path))
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn checksum_is_32_bit_fnv_1a() {
        assert_eq!(checksum(b""), 0x811c_9dc5);
        assert_eq!(checksum(b"a"), 0xe40c_292c);
    }

    #[test]
    fn each_write_keeps_the_previous_generation() -> io::Result<()> {
        let dir = Folder::new("rotate")?;
        let mut slot = Slot::<Count>::open(dir.0.clone());
        for n in 1..=3 {
            slot.sync(Count(n));
        }
        assert_eq!(slot.status(true), None);
        assert_eq!(fs::read(dir.0.join(Count::NAME))?, Count(3).bytes());
        assert_eq!(fs::read(dir.0.join(Count::PRIOR))?, Count(2).bytes());
        fs::write(dir.0.join(Count::NAME), b"C\x01torn")?;
        let mut restored = Slot::<Count>::open(dir.0.clone());
        assert!(restored.recovered());
        assert_eq!(restored.profile(), Count(2));
        restored.sync(Count(2));
        assert!(restored.repaired());
        assert_eq!(restored.status(true), Some(Status::Restored));
        restored.dismiss_repair();
        assert_eq!(restored.status(true), None);
        Ok(())
    }

    #[test]
    fn an_unknown_version_blocks_the_slot_and_is_never_replaced() -> io::Result<()> {
        let dir = Folder::new("future")?;
        let future = b"C\x02later".to_vec();
        fs::write(dir.0.join(Count::NAME), &future)?;
        let mut slot = Slot::<Count>::open(dir.0.clone());
        assert_eq!(slot.blocked(), Some(Issue::Unknown));
        slot.sync(Count(9));
        assert_eq!(fs::read(dir.0.join(Count::NAME))?, future);
        assert!(!dir.0.join(Count::PRIOR).exists());
        Ok(())
    }

    #[test]
    fn a_stale_slot_cannot_replace_a_newer_write() -> io::Result<()> {
        let dir = Folder::new("stale")?;
        let mut first = Slot::<Count>::open(dir.0.clone());
        let mut second = Slot::<Count>::open(dir.0.clone());
        first.sync(Count(1));
        second.sync(Count(2));
        assert_eq!(second.blocked(), Some(Issue::Changed));
        assert_eq!(Slot::<Count>::open(dir.0.clone()).profile(), Count(1));
        Ok(())
    }

    #[test]
    fn a_slot_can_notice_a_newer_write_without_making_one() -> io::Result<()> {
        let dir = Folder::new("confirm")?;
        let mut first = Slot::<Count>::open(dir.0.clone());
        let mut second = Slot::<Count>::open(dir.0.clone());
        assert!(first.confirm() && second.confirm());
        first.sync(Count(1));
        assert!(first.confirm() && !second.confirm());
        assert_eq!(second.blocked(), Some(Issue::Changed));
        assert_eq!(fs::read(dir.0.join(Count::NAME))?, Count(1).bytes());
        Ok(())
    }
}

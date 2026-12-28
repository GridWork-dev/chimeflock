//! Defer only wheel-driven camera distance saves while a scroll is in progress.
use super::super::archive::Profile;
use super::{Archive, Duration, Instant, Session};

const QUIET: Duration = Duration::from_millis(150);

#[derive(Default)]
pub(in crate::flight) struct WheelSave {
    pending: Option<(f32, Instant)>,
}

impl WheelSave {
    pub(in crate::flight) fn scroll(&mut self, s: &mut Session, step: f32, now: Instant) {
        let before = s.camera.distance;
        s.scroll(step);
        if s.camera.distance != before {
            self.pending = Some((s.camera.distance, now + QUIET));
        }
    }

    pub(in crate::flight) fn sync(
        &mut self,
        archive: &mut Archive,
        profile: Profile,
        now: Instant,
    ) {
        // The host already syncs on idle wake. Repairs and retries keep the
        // archive's own schedule, and any other change takes the latest zoom.
        if let Some((distance, due)) = self.pending
            && now < due
            && archive.notice().is_none()
        {
            let saved = archive.profile();
            if distance != saved.distance && profile == (Profile { distance, ..saved }) {
                return;
            }
        }
        self.pending = None;
        archive.sync(profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::archive::Record;
    use std::{
        fs, io,
        path::{Path, PathBuf},
    };

    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> io::Result<Self> {
            let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/night-tests");
            fs::create_dir_all(&base)?;
            let path = base.join(format!("zoom-{name}-{}", std::process::id()));
            fs::create_dir(&path)?;
            Ok(Self(path))
        }
        fn open(&self) -> Archive {
            Archive::open(self.0.clone())
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn every_packet_moves_the_camera_but_only_the_settled_distance_is_saved() -> io::Result<()> {
        let dir = Scratch::new("burst")?;
        let mut archive = dir.open();
        let mut s = Session::default();
        let mut wheel = WheelSave::default();
        let mut now = Instant::now();
        for _ in 0..60 {
            now += Duration::from_millis(4);
            let before = s.camera.distance;
            wheel.scroll(&mut s, 0.03, now);
            assert!(s.camera.distance < before);
            wheel.sync(&mut archive, s.profile(), now);
            assert_eq!(archive.profile().distance, Profile::default().distance);
        }
        wheel.sync(
            &mut archive,
            s.profile(),
            now + QUIET - Duration::from_millis(1),
        );
        assert!(!dir.0.join(Profile::NAME).exists());
        wheel.sync(&mut archive, s.profile(), now + QUIET);
        assert_eq!(dir.open().profile(), s.profile());
        assert!(!dir.0.join(Profile::PRIOR).exists());
        Ok(())
    }

    #[test]
    fn settings_story_direct_zoom_and_exit_save_immediately() -> io::Result<()> {
        let dir = Scratch::new("changes")?;
        let mut archive = dir.open();
        let mut s = Session::default();
        let mut wheel = WheelSave::default();
        let now = Instant::now();
        for change in 0..3 {
            wheel.scroll(&mut s, 0.25, now);
            wheel.sync(&mut archive, s.profile(), now);
            assert_ne!(archive.profile().distance, s.camera.distance);
            match change {
                0 => s.options.muted = !s.options.muted,
                1 => s.resume_journey(Default::default()),
                _ => s.camera.scroll(-1.),
            }
            wheel.sync(&mut archive, s.profile(), now);
            assert_eq!(archive.profile(), s.profile());
        }
        let previous = archive.profile();
        wheel.scroll(&mut s, 0.25, now);
        wheel.sync(&mut archive, s.profile(), now);
        archive.flush(s.profile());
        assert_eq!(dir.open().profile(), s.profile());
        assert_eq!(fs::read(dir.0.join(Profile::PRIOR))?, previous.bytes());
        Ok(())
    }

    #[test]
    fn another_packet_cannot_delay_a_pending_first_write() -> io::Result<()> {
        let dir = Scratch::new("busy")?;
        let mut archive = dir.open();
        let lock = fs::File::create_new(dir.0.join(Profile::LOCK))?;
        lock.try_lock()?;
        let mut s = Session::default();
        let mut wheel = WheelSave::default();
        let now = Instant::now();
        wheel.scroll(&mut s, 0.25, now);
        wheel.sync(&mut archive, s.profile(), now);
        assert!(archive.notice().is_none());
        wheel.sync(&mut archive, s.profile(), now + QUIET);
        assert!(archive.notice().is_some());
        drop(lock);
        wheel.scroll(&mut s, 0.25, now + QUIET);
        wheel.sync(&mut archive, s.profile(), now + QUIET);
        assert!(archive.notice().is_none());
        assert_eq!(dir.open().profile(), s.profile());
        Ok(())
    }
}

//! Two live plates. Only explicit viewer actions touch the local preset files.
#[cfg(feature = "dev-viewer")]
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug)]
pub(in crate::flight) struct Tuning {
    pub banks: [[u8; 10]; 2],
    pub active: usize,
}
impl Default for Tuning {
    fn default() -> Self {
        Self {
            banks: [[10; 10]; 2],
            active: 0,
        }
    }
}
impl Tuning {
    #[cfg(feature = "dev-viewer")]
    pub const LABELS: [&'static str; 5] = ["Moon", "Lanterns", "Mist", "Response", "Type size"];
    pub fn cut(self, quiet: bool) -> super::super::dancer::Cut {
        let b = self.banks[self.active];
        let motion = if quiet { 0. } else { 0.1 };
        super::super::dancer::Cut {
            revised: b[5] != 0,
            robe: motion * f32::from(b[6]),
            plumes: motion * f32::from(b[7]),
            thread: f32::from(b[8]) * 0.1,
            arc: f32::from(b[9]) * 0.1,
        }
    }
    pub fn light(self) -> [f32; 4] {
        std::array::from_fn(|i| f32::from(self.banks[self.active][i]) * 0.1)
    }
    pub fn size(self) -> f32 {
        0.5 + f32::from(self.banks[self.active][4]) * 0.05
    }
    #[cfg(feature = "dev-viewer")]
    pub fn adjust(&mut self, index: usize, delta: i8) {
        let slot = &mut self.banks[self.active][index];
        *slot = if index == 5 {
            if delta < 0 { 0 } else { 10 }
        } else {
            slot.saturating_add_signed(delta).min(20)
        };
    }
    #[cfg(feature = "dev-viewer")]
    /// Run a viewer preset action on `plate`, the copy taken at the press.
    /// Only a successful load writes back, so a failed one keeps any
    /// adjustment made since.
    pub fn local(&mut self, plate: Self, save: bool) -> &'static str {
        let Some(home) = std::env::home_dir() else {
            return "No local folder";
        };
        match self.apply(
            &home.join("Library/Application Support/Chimeflock Dev/Print"),
            plate,
            save,
        ) {
            Ok(()) if save => "Preset saved",
            Ok(()) => "Preset loaded",
            Err(_) if save => "Save failed",
            Err(_) => "No valid preset",
        }
    }
    #[cfg(feature = "dev-viewer")]
    fn apply(&mut self, dir: &Path, mut plate: Self, save: bool) -> io::Result<()> {
        plate.preset(dir, save)?;
        if !save {
            self.banks[plate.active] = plate.banks[plate.active];
        }
        Ok(())
    }
    #[cfg(feature = "dev-viewer")]
    fn preset(&mut self, dir: &Path, save: bool) -> io::Result<()> {
        let path = dir.join(["A.cfp", "B.cfp"][self.active]);
        let values = &mut self.banks[self.active];
        if save {
            fs::create_dir_all(dir)?;
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            let mut file = fs::File::create_new(&tmp)?;
            let result = (|| {
                // Preserve the original preset format for light-only plates.
                if values[5..] == [10; 5] {
                    file.write_all(b"CFP1")?;
                    file.write_all(&values[..5])?;
                } else {
                    file.write_all(b"CFP2")?;
                    file.write_all(values)?;
                }
                file.sync_all()?;
                fs::rename(&tmp, path)
            })();
            if result.is_err() {
                let _ = fs::remove_file(tmp);
            }
            result
        } else {
            let mut bytes = [10; 10];
            let mut magic = [0; 4];
            let mut file = fs::File::open(path)?;
            file.read_exact(&mut magic)?;
            match &magic {
                b"CFP1" => file.read_exact(&mut bytes[..5])?,
                b"CFP2" => file.read_exact(&mut bytes)?,
                _ => return Err(io::ErrorKind::InvalidData.into()),
            }
            if !matches!(bytes[5], 0 | 10)
                || bytes.iter().any(|&v| v > 20)
                || file.read(&mut [0])? != 0
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            *values = bytes;
            Ok(())
        }
    }
}
#[cfg(feature = "dev-viewer")]
#[test]
fn presets_validate_before_replacing_one_bank() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("cf-plates-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let mut t = Tuning::default();
    t.preset(&dir, true)?;
    assert_eq!(fs::read(dir.join("A.cfp"))?, b"CFP1\n\n\n\n\n");
    t.adjust(0, 30);
    t.adjust(5, -1);
    t.adjust(7, 4);
    t.preset(&dir, true)?;
    t.adjust(0, -30);
    t.adjust(5, 1);
    t.adjust(7, -4);
    assert_eq!(t.light()[0], 0.);
    t.preset(&dir, false)?;
    assert_eq!(t.light()[0], 2.);
    assert!(!t.cut(false).revised);
    assert_eq!(t.banks[0][7], 14);
    t.active = 1;
    assert!(t.preset(&dir, false).is_err());
    fs::write(dir.join("B.cfp"), b"CFP1\x00\x01\x02\x03\xff")?;
    assert!(t.preset(&dir, false).is_err());
    for bad in [
        &b"CFP2"[..],
        b"CFP2\x01\x02\x03\x04\x05\x01\x06\x07\x08\x09",
        b"CFP2\x01\x02\x03\x04\x05\x00\x06\x07\x08\x09x",
    ] {
        fs::write(dir.join("B.cfp"), bad)?;
        assert!(t.preset(&dir, false).is_err());
        assert_eq!(t.banks[1], [10; 10]);
    }
    assert_eq!(t.light(), [1.; 4]);
    fs::remove_file(dir.join("A.cfp"))?;
    fs::remove_file(dir.join("B.cfp"))?;
    fs::remove_dir(dir)
}
#[cfg(feature = "dev-viewer")]
#[test]
fn a_failed_load_keeps_an_adjustment_made_after_the_press() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("cf-plates-late-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let mut live = Tuning {
        active: 1,
        ..Tuning::default()
    };
    live.adjust(1, 4);
    let plate = live;
    live.adjust(1, 3);
    assert!(live.apply(&dir, plate, false).is_err());
    assert_eq!(
        live.banks,
        [[10; 10], [10, 17, 10, 10, 10, 10, 10, 10, 10, 10]]
    );
    // A good file still replaces the pressed bank, and only that bank.
    fs::write(dir.join("B.cfp"), b"CFP1\x01\x02\x03\x04\x05")?;
    live.apply(&dir, plate, false)?;
    assert_eq!(live.banks, [[10; 10], [1, 2, 3, 4, 5, 10, 10, 10, 10, 10]]);
    fs::remove_file(dir.join("B.cfp"))?;
    fs::remove_dir(dir)
}

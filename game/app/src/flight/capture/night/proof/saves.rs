//! All files under a unique Scratch folder. Resume each earned state by
//! taking Continue, so a successful decode alone cannot pass the proof.
use super::super::{encore, runs, tap};
use super::{Key, Panel, Place, Profile, Record, Records, Result, Scratch, Session, fs, recover};
use crate::flight::panel::Choice::{self, *};

fn choose(s: &mut Session, choices: &[Choice]) -> Result<()> {
    for &choice in choices {
        runs::select(s, choice)?;
    }
    Ok(())
}

impl Scratch {
    fn title(&self, profile: Profile, records: Records) -> Result<Session> {
        let slot = self.read();
        let book = self.book();
        if slot.profile() != profile
            || book.profile() != records
            || slot.notice().is_some()
            || book.record_note().is_some()
        {
            return Err("The saved journey or journal failed to reload cleanly".into());
        }
        let s = Session::welcome_with_records(slot.profile(), book.profile(), None);
        if s.panel != Panel::Title || s.profile() != profile || s.records != records {
            return Err("The title changed the checkpoint or journal".into());
        }
        Ok(s)
    }

    fn save(&self, s: &Session) -> Result<Session> {
        let mut slot = self.read();
        let mut book = self.book();
        slot.sync(s.profile());
        book.sync(s.records);
        if slot.notice().is_some() || book.record_note().is_some() {
            return Err("The temporary checkpoint or journal could not be written".into());
        }
        self.title(s.profile(), s.records)
    }

    fn damage_and_restore(&self, profile: Profile, records: Records) -> Result<Session> {
        // The spare copies must be two genuine, older writes. Corrupt the
        // current versions only after reading back both pairs.
        for (main, backup, expected) in [
            (Profile::NAME, Profile::PRIOR, profile.bytes()),
            (Records::NAME, Records::PRIOR, records.bytes()),
        ] {
            let primary = self.0.join(main);
            if fs::read(&primary)? == expected || fs::read(self.0.join(backup))? != expected {
                return Err(format!("Missing distinct prior copy for {main}").into());
            }
            fs::write(primary, b"torn")?;
        }
        let mut slot = self.read();
        let mut book = self.book();
        if slot.profile() != profile
            || book.profile() != records
            || slot.notice().is_none()
            || book.record_note().is_none()
        {
            return Err("The two prior copies were not recovered and reported".into());
        }
        let mut s = Session::welcome_with_records(
            slot.profile(),
            book.profile(),
            slot.combined_notice(&book, true),
        );
        resume(&mut s)?;
        slot.sync(s.profile());
        book.sync(s.records);
        if fs::read(self.0.join(Profile::PRIOR))? != profile.bytes()
            || fs::read(self.0.join(Records::PRIOR))? != records.bytes()
        {
            return Err("Repair replaced an intact backup".into());
        }
        self.title(profile, records)
    }
}

fn resume(s: &mut Session) -> Result<()> {
    let profile = s.profile();
    let progress = profile.journey.ok_or("Missing story before Continue")?;
    let records = s.records;
    tap(s, Key::Enter);
    if s.title
        || s.menu.is_some()
        || s.profile() != profile
        || s.records != records
        || s.night
            .as_ref()
            .is_none_or(|n| n.progress != progress || n.mask != 3)
        || s.game.groups != progress.groups
    {
        return Err("Continue changed the saved route, mask or colony".into());
    }
    Ok(())
}

fn replace_night(storage: &Scratch, mut s: Session) -> Result<()> {
    // Change each file through live controls and retain those settings
    // while starting a fresh journey with a full journal.
    choose(
        &mut s,
        &[
            Settings,
            Picture,
            Motion,
            Zoom,
            Back,
            Controls,
            Look,
            Pilot,
            Keys,
            Bind(4),
        ],
    )?;
    tap(&mut s, Key::KeyG);
    choose(&mut s, &[Back, Back, Back])?;
    let expected = s.profile();
    let records = s.records;
    if !records.free_look
        || !expected.options.steady
        || expected.distance == Profile::default().distance
        || expected.options.sensitivity <= 1.
        || expected.keys.key(Key::KeyG) != Some(Key::ShiftLeft)
    {
        return Err("The title did not apply camera, controls and flight settings".into());
    }
    let mut latest = storage.save(&s)?;
    choose(
        &mut latest,
        &[Settings, Controls, Guidance, Pilot, Back, Back],
    )?;
    storage.save(&latest)?;
    let mut repaired = storage.damage_and_restore(expected, records)?;
    choose(&mut repaired, &[New])?;
    if repaired.panel != Panel::Replace {
        return Err("New game skipped the confirmation".into());
    }
    tap(&mut repaired, Key::Enter);
    if repaired.panel != Panel::Title
        || repaired.profile() != expected
        || repaired.records != records
    {
        return Err("The default confirmation choice replaced a journey".into());
    }
    choose(&mut repaired, &[New, Confirm])?;
    let fresh = Profile {
        journey: Some(Default::default()),
        ..expected
    };
    if repaired.title || repaired.profile() != fresh || repaired.records != records {
        return Err("New game changed controls, camera, journal or best times".into());
    }
    let mut restored = storage.save(&repaired)?;
    resume(&mut restored)
}

pub(super) fn exercise(
    storage: &Scratch,
    first: Profile,
    profile: Profile,
    stamps: Records,
) -> Result<()> {
    for home in [false, true] {
        let after = recover(None, home)?;
        let mut restarted = Scratch::create()?.save(&after)?;
        resume(&mut restarted)?;
    }
    encore::sleeve(first, None)?;
    let mut s = storage.title(profile, stamps)?;
    resume(&mut s)?;
    encore::rematch(&mut s, None)?;
    let mut night = storage.save(&s)?;
    let full = Records {
        encore: true,
        ..stamps
    };
    if night.records != full || night.checkpoint.is_none_or(|p| p.wins != 2 || !p.mixed()) {
        return Err("Fifth stamp, second bow or mixed group missing on disk".into());
    }
    resume(&mut night)?;
    runs::courses(&mut night, None)?;
    let timed = storage.save(&night)?;
    if [Place::Canal, Place::Street]
        .into_iter()
        .any(|p| timed.records.time(p).is_none())
        || timed.records
            != (Records {
                best: timed.records.best,
                ..full
            })
        || timed.profile() != s.profile()
    {
        return Err("The two best times did not survive with the full festival journal".into());
    }
    replace_night(storage, timed)?;
    eprintln!(
        "PASS Saved night. Broken mask home, five stamps, two best times, both backups and confirmed New game."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{LENGTH, Performance};
    use super::*;

    #[test]
    fn the_entire_save_proof_works_without_a_renderer() -> Result<()> {
        let mut s = Session::welcome(Default::default(), None);
        let mut run = Performance::new(true);
        let mut first = None;
        for _ in 0..LENGTH {
            run.step(&mut s, |_, _, _| {})?;
            if s.checkpoint.is_some_and(|p| p.place == Place::Square) {
                first.get_or_insert(s.profile());
            }
        }
        run.check(&s)?;
        let storage = Scratch::create()?;
        storage.save(&s)?;
        exercise(
            &storage,
            first.ok_or("Missed first charge")?,
            s.profile(),
            s.records,
        )
    }
}

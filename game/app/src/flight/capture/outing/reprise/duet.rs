//! Play the sisters' duet twice in one Home save. The boat race interrupts
//! the first, and a ferry ride discards a half-finished third.
use super::*;

type Pulls = [Option<f32>; 2];

fn visit() -> Result<Trip> {
    let mut progress = super::super::veteran(Place::Opera);
    progress.outing.chapter = Chapter::Home;
    let mut s = Session::default();
    s.resume_journey(progress);
    let mut t = Trip {
        s,
        tick: 0,
        cues: Vec::new(),
    };
    t.wait(60);
    t.stage(Place::Opera, Chapter::Home)?;
    Ok(t)
}

fn pulls(t: &Trip) -> Result<Pulls> {
    Ok(t.s.night.as_ref().ok_or("Missing stage")?.hall.pulls)
}

fn swapped(t: &Trip) -> bool {
    t.s.night.as_ref().is_some_and(|n| n.hall.swapped)
}

fn invite(t: &mut Trip, verse: Act) -> Result<()> {
    t.walk(Hall::SISTERS)?;
    t.answer();
    t.check(
        act(t) == Some(verse),
        &format!("invite the sisters to {verse:?}"),
    )
}

fn west(t: &mut Trip) -> Result<Pulls> {
    invite(t, Act::West)?;
    t.check(
        pulls(t)? == [None; 2],
        "begin a performance with both ropes slack",
    )?;
    t.rope(Hall::WEST, Cue::Rope)?;
    let caught = pulls(t)?;
    t.check(
        caught[0].is_none() && caught[1].is_some() && act(t) == Some(Act::East),
        "catch only the west rope",
    )?;
    Ok(caught)
}

fn east(t: &mut Trip, west: Pulls) -> Result<()> {
    t.rope(Hall::EAST, Cue::Moon)?;
    let caught = pulls(t)?;
    t.check(
        caught[0].is_some()
            && caught[1] == west[1]
            && act(t) == Some(Act::Idle)
            && t.s
                .checkpoint
                .is_some_and(|p| p.outing.encore && p.outing.pin == Lead::Story),
        "finish both verses and save the encore",
    )
}

fn race_detour(t: &mut Trip, west: Pulls) -> Result<()> {
    rain(t, &mut |_, _| Ok(()))?;
    t.check(
        pulls(t)? == west,
        "keep the west catch through the boat race",
    )?;
    t.walk(Vec3::new(-4.5, 0., -1.4))?;
    t.walk(Vec3::new(0., 0., -1.4))?;
    invite(t, Act::East)?;
    t.check(pulls(t)? == west, "resume with the same west catch")
}

fn ferry_there_and_back(t: &mut Trip) -> Result<()> {
    t.walk(OPERA_EXIT)?;
    t.answer();
    t.stage(Place::Canal, Chapter::Home)?;
    t.walk(DOCK)?;
    t.answer();
    t.stage(Place::Opera, Chapter::Home)?;
    t.check(
        act(t) == Some(Act::Idle)
            && pulls(t)? == [None; 2]
            && t.s
                .night
                .as_ref()
                .is_some_and(|n| n.hall.invitation.is_none()),
        "clear the unfinished west verse on the ferry",
    )
}

pub(super) fn verify() -> Result<()> {
    let mut t = visit()?;
    let records = t.s.records;

    let first = west(&mut t)?;
    let first_sides = swapped(&t);
    race_detour(&mut t, first)?;
    east(&mut t, first)?;
    let saved = t.s.profile();
    t.check(
        saved
            .journey
            .is_some_and(|p| p.outing.encore && p.outing.rain_best > 0),
        "save both the race and the duet",
    )?;

    let second = west(&mut t)?;
    t.check(swapped(&t) != first_sides, "open an entire new performance")?;
    east(&mut t, second)?;
    t.check(
        t.s.profile() == saved
            && t.s.records == records
            && Profile::parse(&saved.bytes()) == Ok(saved),
        "leave the saved rewards unchanged by a second performance",
    )?;

    west(&mut t)?;
    ferry_there_and_back(&mut t)?;
    invite(&mut t, Act::West)?;
    t.check(
        pulls(&t)? == [None; 2] && t.s.profile() == saved && t.s.records == records,
        "start the duet over with the same saved rewards",
    )?;
    eprintln!(
        "PASS Opera duet. West held through the boat race, two whole performances, unchanged rewards and a ferry reset."
    );
    Ok(())
}

#[test]
fn a_detour_two_duets_and_a_ferry_reset() -> Result<()> {
    verify()
}

use super::*;
use crate::flight::{Flight, Input, journey::Place};
use glam::Vec2;

const SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../content/tuning/flight.toml"
));

// The build and a reload read the same digits into the same bits.
#[test]
fn reload_of_the_tracked_file_matches_the_build() -> Result<(), Error> {
    let parsed = Feel::parse(SOURCE)?;
    assert_eq!(format!("{parsed:?}"), format!("{EMBEDDED:?}"));
    assert_eq!(parsed, EMBEDDED);
    Ok(())
}

#[test]
fn a_bad_value_names_its_key() {
    let check = |from: &str, to: &str, want: &str| {
        let edit = SOURCE.replacen(from, to, 1);
        assert_ne!(edit, SOURCE, "{from}");
        let got = Feel::parse(&edit).map(|_| ()).map_err(|e| e.to_string());
        assert_eq!(got, Err(want.to_owned()));
    };
    check(
        "fly = 19.5 ",
        "fly = 190.5 ",
        "line 11: motion.fly: 190.5 is outside the range 1 to 60",
    );
    check(
        "charge = 2.5 ",
        "charge = 2.5.0 ",
        "line 64: ox.charge: unexpected character in a number",
    );
    check("warn = 0.56 ", "warm = 0.56 ", "ox.warn: is missing");
    check(
        "return_delays = [0, 10, 22]",
        "return_delays = [0, 30, 22]",
        "motion.return_delays: must not decrease",
    );
    check(
        "flash = 54 ",
        "flash = 54.0 ",
        "line 95: lantern.flash: expected a whole number, found 54.0",
    );
}

/// Hold a forward run from the Aviary spawn and report where the feet end.
fn run_for(feel: Feel, ticks: u32) -> glam::Vec3 {
    let (feet, yaw) = Place::Aviary.spawn(false);
    let mut game = Flight {
        feel,
        ..Flight::at(feet, yaw, Place::Aviary.court())
    };
    let input = Input {
        movement: Vec2::Y,
        ..Input::default()
    };
    for _ in 0..ticks {
        game.step(input);
    }
    game.pose.feet
}

#[test]
fn a_retuned_rule_changes_the_outcome() -> Result<(), Error> {
    let shipped = run_for(EMBEDDED, 120);
    assert_eq!(shipped, run_for(Feel::default(), 120));
    let quick = Feel::parse(&SOURCE.replacen("run = 8.9 ", "run = 12.5 ", 1))?;
    let faster = run_for(quick, 120);
    // One second at 8.9 m/s against one at 12.5 m/s, less the first stride.
    assert!(shipped.z - faster.z > 3., "{shipped} {faster}");
    Ok(())
}

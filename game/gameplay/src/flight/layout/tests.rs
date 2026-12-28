use super::*;
use crate::flight::course::Court;
use crate::flight::journey::Place;
use glam::vec3;

fn files() -> [(&'static str, &'static str); FILES.len()] {
    SOURCES
}

/// Parse the tracked files with one exact text replaced in one of them.
fn parse_with(file: &str, from: &str, to: &str) -> Result<(World, Layout), (String, Error)> {
    let tracked = files();
    let edited: Vec<String> = tracked
        .iter()
        .map(|(name, text)| {
            if *name == file {
                assert_eq!(text.matches(from).count(), 1, "{file}: {from}");
                text.replacen(from, to, 1)
            } else {
                (*text).to_owned()
            }
        })
        .collect();
    let mut pairs: [(&str, &str); FILES.len()] = tracked.map(|(name, _)| (name, ""));
    for (pair, text) in pairs.iter_mut().zip(&edited) {
        pair.1 = text.as_str();
    }
    Layout::parse(&pairs)
}

fn refused(file: &str, from: &str, to: &str) -> (String, Error) {
    match parse_with(file, from, to) {
        Ok(_) => (String::new(), Error::at(0, None, "accepted")),
        Err(e) => e,
    }
}

#[test]
fn the_tracked_files_reload_as_built() {
    assert_eq!(FILES, files().map(|f| f.0));
    assert_eq!(Layout::parse(&files()), Ok((WORLD, EMBEDDED)));
}

#[test]
fn moving_one_solid_changes_where_the_mask_can_stand() -> Result<(), String> {
    // Just above the west-of-centre pier top (4.31 m) and under the deck.
    let probe = vec3(7.1, 4.4, -2.0);
    let shipped = Court::square(&EMBEDDED.square);
    assert_eq!(shipped.floor(probe, 0.3, 0.), 4.31);

    let moved = parse_with(
        "square.toml",
        "center = [7.1, 2.155, -2.0]",
        "center = [9.1, 2.155, -2.0]",
    );
    let (_, moved) = moved.map_err(|e| format!("{e:?}"))?;
    let court = Court::square(&moved.square);
    assert_eq!(court.solids.len(), shipped.solids.len());
    assert_eq!(court.floor(probe, 0.3, 0.), 0.);
    // The order of every other solid is unchanged.
    let changed = court
        .solids
        .iter()
        .zip(&shipped.solids)
        .filter(|(a, b)| a.min != b.min || a.max != b.max)
        .count();
    assert_eq!(changed, 2, "the pier and its mirror");
    Ok(())
}

#[test]
fn a_district_court_follows_the_layout_it_is_given() -> Result<(), String> {
    let shipped = Place::Canal.court_in(&EMBEDDED);
    assert_eq!(Place::Canal.court().solids.len(), shipped.solids.len());
    let moved = parse_with(
        "canal.toml",
        "[solid.bridge_deck]\ncenter = [0.0, 3.7, 0.0]",
        "[solid.bridge_deck]\ncenter = [1.0, 3.7, 0.0]",
    );
    let (_, moved) = moved.map_err(|e| format!("{e:?}"))?;
    let court = Place::Canal.court_in(&moved);
    let differs = court
        .solids
        .iter()
        .zip(&shipped.solids)
        .any(|(a, b)| a.min != b.min);
    assert!(differs);
    Ok(())
}

#[test]
fn a_missing_world_box_is_refused_by_key() {
    let (file, e) = refused("world.toml", "[bounds]", "[unused]");
    assert_eq!(file, "world.toml");
    assert_eq!(e.key.as_deref(), Some("bounds.half_width"), "{e:?}");
    assert_eq!(e.message, "is missing");
}

#[test]
fn a_ring_outside_the_world_is_refused_by_key() {
    let (file, e) = refused(
        "square.toml",
        "center = [0.0, 3.48, 12.0]",
        "center = [0.0, 3.48, 40.0]",
    );
    assert_eq!(file, "square.toml");
    assert_eq!(e.key.as_deref(), Some("ring.approach.center"), "{e:?}");
    assert!(e.message.contains("outside the world"), "{e:?}");
}

#[test]
fn a_solid_of_no_size_is_refused_by_key() {
    let (file, e) = refused(
        "square.toml",
        "size = [1.65, 4.31, 2.35]",
        "size = [0.0, 4.31, 2.35]",
    );
    assert_eq!(file, "square.toml");
    assert_eq!(e.key.as_deref(), Some("mirrored.pier.size"), "{e:?}");
}

#[test]
fn a_duplicate_identifier_is_refused_by_key() {
    let (file, e) = refused(
        "square.toml",
        "[mirrored.tower]",
        "[mirrored.pier]\ncenter = [7.1, 2.155, -2.0]\nsize = [1.0, 1.0, 1.0]\n[mirrored.tower]",
    );
    assert_eq!(file, "square.toml");
    assert_eq!(e.key.as_deref(), Some("mirrored.pier"), "{e:?}");
}

#[test]
fn a_lantern_gate_outside_the_world_is_refused_by_key() {
    let gate = STREET.lantern.gates[2];
    let from = format!("[{:?}, {:?}, {:?}]", gate[0], gate[1], gate[2]);
    let (file, e) = refused("street.toml", &from, "[0.0, 2.0, -45.0]");
    assert_eq!(file, "street.toml");
    assert_eq!(e.key.as_deref(), Some("lantern.gates.2"), "{e:?}");
}

#[test]
fn the_shipped_layout_passes_the_built_court_check() {
    let found = built::describe(&problems(&EMBEDDED, &WORLD));
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The file and key an edit is refused with, and the message.
fn refused_at(file: &str, from: &str, to: &str) -> (String, String, String) {
    let (file, e) = refused(file, from, to);
    (file, e.key.unwrap_or_default(), e.message)
}

#[test]
fn a_ring_that_points_nowhere_is_refused_by_key() {
    let (file, key, _) = refused_at(
        "square.toml",
        "normal = [0.0, 0.0, 1.0]     # direction the ring faces",
        "normal = [0.0, 0.0, 0.0]     # direction the ring faces",
    );
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("square.toml", "ring.approach.normal")
    );
}

// Every number below is in range on its own. Only the built result is wrong.
#[test]
fn an_inverted_canopy_is_refused_by_key() {
    let (file, key, _) = refused_at(
        "street.toml",
        "min = [3.7, 5.21, -17.1]",
        "min = [3.7, 5.61, -17.1]",
    );
    assert_eq!((file.as_str(), key.as_str()), ("street.toml", "canopy.min"));
}

#[test]
fn a_bridge_rail_that_ends_before_its_cap_is_refused_by_key() {
    let (file, key, _) = refused_at("canal.toml", "reach = 7.915", "reach = 2.75 ");
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("canal.toml", "bridge_rail.reach")
    );
}

#[test]
fn a_shop_roof_with_no_height_is_refused_by_key() {
    let (file, key, _) = refused_at("canal.toml", "step_rise = 0.27", "step_rise = -5.0");
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("canal.toml", "shop_roof.rise")
    );
}

#[test]
fn a_derived_canal_place_outside_the_world_is_refused_by_key() {
    let (file, key, _) = refused_at("canal.toml", "balcony_bay = -1.5 ", "balcony_bay = -9.5 ");
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("canal.toml", "place.balcony")
    );
}

#[test]
fn a_spawn_inside_a_solid_is_refused_by_key() {
    let (file, key, message) = refused_at(
        "aviary.toml",
        "spawn = [0.0, 0.0, 21.0]",
        "spawn = [0.0, 0.0, 0.0] ",
    );
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("aviary.toml", "place.spawn")
    );
    assert_eq!(message, "stands inside a solid");
}

#[test]
fn a_ring_above_the_reach_of_the_mask_is_refused_by_key() {
    let (file, key, message) = refused_at(
        "square.toml",
        "center = [-13.0, 10.0, -4.5]",
        "center = [-13.0, 16.9, -4.5]",
    );
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("square.toml", "ring.high_west.center")
    );
    assert_eq!(message, "cannot be reached under the ceiling");
}

#[test]
fn a_box_moved_out_of_the_district_is_refused_with_its_court_index() {
    let (file, key, message) = refused_at(
        "aviary.toml",
        "center = [-5.3, 0.52, 17.0]",
        "center = [-40.0, 0.52, 17.0]",
    );
    assert_eq!(file, "aviary.toml");
    assert!(key.starts_with("court."), "{key}");
    assert!(
        message.contains("Tower box lies outside the world bounds"),
        "{message}"
    );
}

/// The first problem `check` finds in an edited copy of the built layout.
fn first_problem(edit: impl Fn(&mut Layout)) -> Option<(String, String, String)> {
    let mut l = EMBEDDED;
    edit(&mut l);
    l.check(&WORLD)
        .err()
        .map(|(file, e)| (file, e.key.unwrap_or_default(), e.message))
}

// Called directly, the check refuses NaN and infinity on its own rather than
// relying on the parser to have refused them first.
#[test]
fn the_check_refuses_numbers_that_are_not_finite() {
    let bench = first_problem(|l| l.aviary.solid.bench.size[0] = f32::NAN);
    assert!(
        bench.as_ref().is_some_and(|(f, k, m)| f == "aviary.toml"
            && k.starts_with("court.")
            && m.contains("not finite")),
        "{bench:?}"
    );
    let tower = first_problem(|l| l.square.mirrored.tower.size[1] = f32::INFINITY);
    assert!(
        tower
            .as_ref()
            .is_some_and(|(f, _, m)| f == "square.toml" && m.contains("not finite")),
        "{tower:?}"
    );
    let roof = first_problem(|l| l.canal.shop_roof.rise = f32::NAN);
    assert_eq!(roof.map(|p| p.1), Some("shop_roof.rise".into()));
    let gate = first_problem(|l| l.street.lantern.gates[0][1] = f32::NAN);
    assert_eq!(gate.map(|p| p.1), Some("lantern.gates.0".into()));
    let spawn = first_problem(|l| l.garden.place.spawn[2] = f32::INFINITY);
    assert_eq!(spawn.map(|p| p.1), Some("place.spawn".into()));
}

#[test]
fn a_ring_inside_a_solid_is_refused_by_key() {
    // Inside the square's span.
    let (file, key, message) = refused_at(
        "square.toml",
        "center = [0.0, 3.48, 12.0]",
        "center = [0.0, 4.8, -2.0] ",
    );
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("square.toml", "ring.approach.center")
    );
    assert_eq!(message, "lies inside a solid");
}

#[test]
fn a_ring_facing_a_wall_is_refused_by_key() {
    // Clear of the east tower, but facing it from just in front.
    let (file, key, message) = refused_at(
        "square.toml",
        "center = [0.0, 3.48, 12.0]   # m\nnormal = [0.0, 0.0, 1.0]",
        "center = [16.5, 3.0, -7.6]   # m\nnormal = [1.0, 0.0, 0.0]",
    );
    assert_eq!(
        (file.as_str(), key.as_str()),
        ("square.toml", "ring.approach.center")
    );
    assert_eq!(message, "is blocked by a solid along its axis");
}

// Called directly, a ring that points nowhere is named by its normal.
#[test]
fn the_check_names_a_ring_normal_that_points_nowhere() {
    for normal in [[0., 0., 0.], [f32::NAN, 0., 1.]] {
        let found = first_problem(|l| l.square.ring.approach.normal = normal);
        assert_eq!(
            found.map(|(f, k, _)| (f, k)),
            Some(("square.toml".into(), "ring.approach.normal".into())),
            "{normal:?}"
        );
    }
}

#[test]
fn district_light_errors_name_the_bad_field() {
    for (old, new, key) in [
        ("count = 3  # active rows", "count = 4", "count"),
        ("[22.7, 2.25, 0.0]", "[25.0, 2.25, 0.0]", "positions"),
        ("spacing = [7.5", "spacing = [0.0", "spacing"),
        ("horizon = [0.112", "horizon = [2.0", "horizon"),
        ("wash = [0.24", "wash = [-2.0", "wash"),
        ("radius = [1.0", "radius = [0.0", "radius"),
        ("colours = [ [3.05", "colours = [ [10.0", "colours"),
    ] {
        let (file, e) = refused("street.toml", old, new);
        assert_eq!(file, "street.toml");
        assert!(
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with(&format!("lighting.{key}"))),
            "{e:?}"
        );
    }
}

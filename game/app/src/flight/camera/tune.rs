//! Chase camera values from `content/tuning/camera.toml`. The build embeds
//! the tracked file. A development build can swap in an edited copy, which
//! applies on the next frame.
use cf_gameplay::tuning_tables;

tuning_tables! {
    #[derive(Copy)]
    Tuning {
        lens: Lens = table(),
        distance: Distance = table(),
        pitch: Pitch = table(),
        follow: Follow = table(),
        boom: Boom = table(),
        recenter: Recenter = table(),
    }
    #[derive(Copy)]
    Lens {
        fov: f32 = number(20., 100.),
        speed_widen: f32 = number(0., 30.),
        flight_widen: f32 = number(0., 30.),
        full_speed: f32 = number(1., 60.),
        rate: f32 = number(0.1, 100.),
    }
    #[derive(Copy)]
    Distance {
        initial: f32 = number(1., 20.),
        scroll_step: f32 = number(0.01, 5.),
        min: f32 = number(1., 20.),
        max: f32 = number(1., 20.),
        flight: f32 = number(0., 5.),
        speed: f32 = number(0., 5.),
    }
    #[derive(Copy)]
    Pitch {
        min: f32 = number(-1.5, 0.),
        max: f32 = number(0., 1.5),
        view_min: f32 = number(-1.55, 0.),
        view_max: f32 = number(0., 1.55),
        climb_tilt: f32 = number(-0.05, 0.05),
        tilt_min: f32 = number(-0.5, 0.),
        tilt_max: f32 = number(0., 0.5),
        tilt_rate: f32 = number(0.1, 100.),
        low_arm_height: f32 = number(0.1, 10.),
        low_arm_rate: f32 = number(0.1, 100.),
        low_arm_relief: f32 = number(0., 1.),
    }
    #[derive(Copy)]
    Follow {
        height: f32 = number(-1., 2.),
        flight_height: f32 = number(-1., 2.),
        look_ahead: f32 = number(0., 0.2),
        look_ahead_rate: f32 = number(0.1, 100.),
        step_limit: f32 = number(0., 1.),
        step_rate: f32 = number(0.1, 100.),
    }
    #[derive(Copy)]
    Boom {
        retract_rate: f32 = number(0.1, 200.),
        extend_rate: f32 = number(0.1, 200.),
        prediction: f32 = number(0.01, 0.39),
        // The bend divides by this. Zero would stop the arm bending at all.
        bend_max: f32 = number(0.05, 1.57),
        bend_in: f32 = number(0.1, 50.),
        bend_out: f32 = number(0.1, 50.),
        level_in: f32 = number(0.1, 50.),
        level_out: f32 = number(0.1, 50.),
    }
    #[derive(Copy)]
    Recenter {
        rate: f32 = number(0.1, 100.),
        pan: f32 = number(0.1, 30.),
        tilt: f32 = number(0.1, 30.),
        ramp: f32 = number(0.1, 200.),
        framing_tilt: f32 = number(0.1, 30.),
        track_time: f32 = number(0., 2.),
        track_distance: f32 = number(0., 20.),
        shoulder_limit: f32 = number(0., 1.),
        shoulder_rate: f32 = number(0.1, 50.),
    }
}

/// The tracked file, as built.
pub(in crate::flight) const EMBEDDED: Tuning = include!(concat!(env!("OUT_DIR"), "/camera.rs"));

impl Default for Tuning {
    fn default() -> Self {
        EMBEDDED
    }
}

impl Tuning {
    #[cfg(any(debug_assertions, feature = "live-tuning", test))]
    /// Parse an edited copy. Ranges that depend on each other are checked
    /// here so a bad pair names its key like any other error.
    pub(in crate::flight) fn parse(source: &str) -> Result<Self, cf_gameplay::tuning::Error> {
        let t: Self = cf_gameplay::tuning::read(source)?;
        let order = |key: &str, ok: bool| {
            if ok {
                Ok(())
            } else {
                Err(cf_gameplay::tuning::Error::at(
                    0,
                    Some(key),
                    "must lie between min and max",
                ))
            }
        };
        let d = t.distance;
        order("distance.max", d.min <= d.max)?;
        order("distance.initial", (d.min..=d.max).contains(&d.initial))?;
        order("pitch.view_min", t.pitch.view_min <= t.pitch.min)?;
        order("pitch.view_max", t.pitch.view_max >= t.pitch.max)?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/tuning/camera.toml"
    ));

    // The build and a reload read the same digits into the same bits.
    #[test]
    fn reload_of_the_tracked_file_matches_the_build() -> Result<(), cf_gameplay::tuning::Error> {
        let parsed = Tuning::parse(SOURCE)?;
        assert_eq!(format!("{parsed:?}"), format!("{EMBEDDED:?}"));
        assert_eq!(parsed, EMBEDDED);
        Ok(())
    }

    #[test]
    fn a_bad_value_names_its_key() {
        let edit = SOURCE.replace("fov = 55.0", "fov = 155.0");
        let error = Tuning::parse(&edit).map(|_| ()).map_err(|e| e.to_string());
        assert_eq!(
            error,
            Err("line 7: lens.fov: 155.0 is outside the range 20 to 100".into())
        );
        let edit = SOURCE.replace("min = 3.35", "min = 9.8");
        let error = Tuning::parse(&edit).map(|_| ()).map_err(|e| e.to_string());
        assert_eq!(
            error,
            Err("distance.max: must lie between min and max".into())
        );
        let edit = SOURCE.replace("bend_max = 1.49", "bend_max = 0.0");
        let error = Tuning::parse(&edit).map(|_| ()).map_err(|e| e.to_string());
        assert_eq!(
            error,
            Err("line 46: boom.bend_max: 0.0 is outside the range 0.05 to 1.57".into())
        );
    }
}

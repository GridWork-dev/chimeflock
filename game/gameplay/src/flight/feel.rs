//! Rules feel from `content/tuning/flight.toml`. The build embeds the tracked
//! file as [`EMBEDDED`]. A run copies its [`Feel`] when it starts, so an
//! edited file can only change the next run. Parsing happens outside the
//! step loop and nothing here keeps state.
use crate::tuning::{self, Error};

crate::tuning_tables! {
    /// Every rules value a designer can tune.
    #[derive(Copy)]
    Feel {
        motion: Motion = table(),
        launch: Launch = table(),
        colony: Colony = table(),
        ox: Ox = table(),
        drill: Drill = table(),
        lantern: Lantern = table(),
    }
    /// The Saint's running, flight, jump and fall.
    #[derive(Copy)]
    Motion {
        run: f32 = number(1., 30.),
        fly: f32 = number(1., 60.),
        climb: f32 = number(1., 60.),
        dive: f32 = number(1., 60.),
        dive_gain: f32 = number(0., 20.),
        open_time: f32 = number(0.01, 1.),
        ground_grace: f32 = number(0., 1.),
        jump_buffer: f32 = number(0., 1.),
        launch_buffer: f32 = number(0., 1.),
        jump_speed: f32 = number(0., 30.),
        air_turn: f32 = number(0.1, 100.),
        air_reverse: f32 = number(0., 100.),
        air_neutral: f32 = number(0.1, 100.),
        launch_rate: f32 = number(0.1, 100.),
        launch_boost: f32 = number(0., 2.),
        run_rate: f32 = number(0.1, 100.),
        return_glide: f32 = number(0., 60.),
        yaw_air: f32 = number(0.1, 100.),
        yaw_ground: f32 = number(0.1, 100.),
        pitch_rate: f32 = number(0.1, 100.),
        pitch_min: f32 = number(-1.5, 0.),
        pitch_max: f32 = number(0., 1.5),
        bank_gain: f32 = number(0., 5.),
        bank_limit: f32 = number(0., 1.5),
        bank_ground: f32 = number(0., 1.),
        bank_rate: f32 = number(0.1, 100.),
        gravity: f32 = number(1., 100.),
        return_gravity: f32 = number(1., 100.),
        fall_limit: f32 = number(1., 100.),
        dive_fall: f32 = number(1., 100.),
        dive_rate: f32 = number(0.1, 200.),
        return_delays: [u16; 3] = list(0, 240),
    }
    /// Launch and wingbeat boosts.
    #[derive(Copy)]
    Launch {
        thrust: f32 = number(0., 30.),
        windup_thrust: f32 = number(0., 30.),
        beat_thrust: f32 = number(0., 30.),
    }
    /// The three groups. Per-species arrays read starling, beetle, spider.
    #[derive(Copy)]
    Colony {
        bat_wait: f32 = number(0., 1.),
        bat_speed: f32 = number(1., 80.),
        return_speed: [f32; 3] = list(1., 80.),
        late_start: [u16; 3] = list(0, 120),
        return_carry: f32 = number(0., 2.),
        group_speed: f32 = number(1., 80.),
        formation_rate: [f32; 3] = list(0.1, 100.),
        beetle_formation_rate: f32 = number(0.1, 100.),
        silk_hold: f32 = number(0., 5.),
        silk_bank: f32 = number(0.01, 1.5),
        silk_sustain: f32 = number(0.01, 1.5),
        silk_commit: i8 = number(1, 120),
    }
    /// Bell Ox phase timings and the windows it gives the pilot.
    #[derive(Copy)]
    Ox {
        tell: [f32; 2] = list(0.5, 20.),
        charge: f32 = number(0.5, 20.),
        pivot: f32 = number(0.5, 20.),
        sweep: f32 = number(0.5, 20.),
        rematch_tell: [f32; 2] = list(0.5, 20.),
        rematch_charge: f32 = number(0.5, 20.),
        rematch_pivot: f32 = number(0.5, 20.),
        rematch_sweep: f32 = number(0.5, 20.),
        recover: f32 = number(0.5, 20.),
        bow: f32 = number(0.5, 20.),
        meet: f32 = number(0., 20.),
        warn: f32 = number(0., 5.),
        first_rush: f32 = number(0., 10.),
        send_time: f32 = number(0., 5.),
        rescue: f32 = number(0.05, 5.),
        double_tell: f32 = number(0.5, 20.),
        double_plant: f32 = number(1., 20.),
        double_recover: f32 = number(0.5, 20.),
        hoof_launch: f32 = number(0.05, 5.),
        hoof_launch_silk: f32 = number(0.05, 5.),
        hoof_carry: f32 = number(0.05, 5.),
        starling_room: f32 = number(0., 2.),
        beetle_reach: f32 = number(0., 3.),
    }
    /// Bell practice timings.
    #[derive(Copy)]
    Drill {
        windup: f32 = number(0.5, 20.),
        pulse: f32 = number(0.1, 10.),
        recover: f32 = number(0.1, 10.),
        wave_speed: f32 = number(1., 60.),
    }
    /// Lantern run gate feedback.
    #[derive(Copy)]
    Lantern {
        flash: u8 = number(1, 240),
    }
}

/// The tracked file, as built.
pub const EMBEDDED: Feel = include!(concat!(env!("OUT_DIR"), "/flight.rs"));

impl Default for Feel {
    fn default() -> Self {
        EMBEDDED
    }
}

impl Feel {
    /// Parse an edited copy of `content/tuning/flight.toml`.
    pub fn parse(source: &str) -> Result<Self, Error> {
        let feel: Self = tuning::read(source)?;
        let m = feel.motion;
        if m.return_delays[0] > m.return_delays[1] || m.return_delays[1] > m.return_delays[2] {
            return Err(Error::at(
                0,
                Some("motion.return_delays"),
                "must not decrease",
            ));
        }
        if feel.ox.meet > feel.ox.bow {
            return Err(Error::at(
                0,
                Some("ox.meet"),
                "must come before the end of the bow",
            ));
        }
        if feel.ox.double_plant >= feel.ox.double_tell {
            return Err(Error::at(
                0,
                Some("ox.double_plant"),
                "must come before the end of the double tell",
            ));
        }
        if feel.ox.hoof_launch.max(feel.ox.hoof_launch_silk) > feel.ox.hoof_carry {
            return Err(Error::at(
                0,
                Some("ox.hoof_carry"),
                "must not end before a launch window",
            ));
        }
        Ok(feel)
    }
}

impl Motion {
    /// Lift input to hold a slope in open air at cruise speed. Dive speed
    /// also grows in the horizontal plane. Launch and braking are transient.
    pub fn cruising_lift(&self, slope: f32) -> f32 {
        if slope >= 0. {
            (slope * self.fly / self.climb).min(1.)
        } else {
            let speed = (self.dive + slope * self.dive_gain).max(1.);
            (slope * self.fly / speed).max(-1.)
        }
    }
}

#[cfg(test)]
mod tests;

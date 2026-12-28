//! An early tap, a running step and the heavier sole of a full return.
//! Choose the same surface for the foot that lands and the next stride.

use super::{Mixer, Strike, Theme, white};

#[derive(PartialEq, Eq)]
enum Floor {
    Wood,
    Stone,
    Water,
}

impl Mixer {
    fn floor(&self) -> Floor {
        match self.room() {
            Theme::Aviary | Theme::Home => Floor::Wood,
            Theme::Garden | Theme::Canal | Theme::CanalSong | Theme::Opera | Theme::OperaScore => {
                Floor::Water
            }
            _ => Floor::Stone,
        }
    }

    pub(super) fn step(&mut self, hit: Strike, strength: f32) {
        // The shorter walking stride puts less weight on the heel. Leave
        // the sole and any splash intact. By 2.5 m/s the full heel is back.
        let load = (strength * 4.).clamp(0.8, 1.);
        let grain = white(&mut self.rng);
        let heel = if hit.pan < 0.0 { 1.08 } else { 0.92 };
        let pitch = 1. + 0.13 * grain;
        let sole = 0.025 - 0.012 * strength + 0.005 * grain;
        let floor = self.floor();
        let wood = floor == Floor::Wood;
        let base = match floor {
            Floor::Wood => 168.,
            Floor::Water => 105.,
            Floor::Stone => 123.,
        };
        self.tone(
            hit.layer(0.086 * heel * load, 0., 0.),
            base * pitch,
            56.,
            0.002,
            0.021 * load,
        );
        self.tone(
            hit.layer(if wood { 0.022 } else { 0.011 }, 0.004, 0.),
            base * 2.39 * pitch,
            87.,
            0.002,
            if wood { 0.018 } else { 0.009 },
        );
        self.friction(
            hit.layer((0.235 + 0.038 * grain) * heel, 0., 0.),
            [91., 1170. * pitch],
            [0.0016, 0.018],
            0.,
        );
        self.friction(
            hit.layer(0.093 + 0.034 * grain, sole, 0.015),
            [447., 2820. * pitch],
            [0.004, 0.019 + 0.005 * grain],
            0.,
        );
        if floor == Floor::Water {
            // A thin displaced sheet followed by an occasional
            // rising droplet, with pitch independent of the melody.
            let splash = white(&mut self.rng);
            self.friction(
                hit.layer(0.063 + 0.025 * splash, sole + 0.005, 0.039),
                [670., 4100. * pitch],
                [0.014, 0.043 + 0.009 * grain],
                12.,
            );
            if splash > 0.13 {
                self.tone(
                    hit.layer(0.014, sole + 0.025 * splash, -hit.pan * 1.8),
                    1290. + 1170. * splash,
                    -750.,
                    0.003,
                    0.009,
                );
            }
        }
    }

    pub(super) fn light_land(&mut self, hit: Strike) {
        // Pin the sole to the instant of impact. A short glassy edge is
        // clear of the first incoming wing, even on a very low dive.
        self.tone(hit.layer(0.191, 0., 0.), 206., 87., 0.001, 0.017);
        self.tone(hit.layer(0.132, 0., 0.), 2376., 24., 0.0006, 0.006);
        self.tone(hit.layer(0.055, 0., 0.), 3543., 31., 0.0005, 0.004);
        self.friction(
            hit.layer(0.65, 0., -0.07),
            [190., 2200.],
            [0.001, 0.016],
            0.,
        );
        self.friction(
            hit.layer(0.17, 0.004, 0.09),
            [1100., 4700.],
            [0.005, 0.016],
            0.,
        );
    }

    pub(super) fn land(&mut self, hit: Strike, strength: f32) {
        let weight = strength * strength;
        self.drum(
            hit.layer(0.206 + 0.407 * weight, 0.0, 0.0),
            96.0 - weight * 36.0,
            50.0,
            0.073 + 0.068 * weight,
        );
        self.tone(
            hit.layer(0.13 + 0.068 * weight, 0.003, 0.),
            176. - weight * 28.,
            49.,
            0.004,
            0.086,
        );
        self.tone(hit.layer(0.064, 0.007, 0.), 305., 31., 0.0025, 0.048);
        self.ceramic(hit.layer(0.056, 0.006, 0.0), 738.0 - 81.0 * strength);
        self.friction(
            hit.layer(0.39 + 0.22 * weight, 0.004, -0.08),
            [190.0, 2300.0],
            [0.004, 0.054],
            0.0,
        );
        self.surface_response(hit, weight);
    }

    fn surface_response(&mut self, hit: Strike, weight: f32) {
        // Full weight excites the surface after the sole. Reserve this
        // little wash for a landing so a running step stays short.
        let seat = hit.layer(0.48 + 0.52 * weight, 0.018, 0.);
        let floor = self.floor();
        if floor == Floor::Wood {
            self.tone(seat.layer(0.096, 0., 0.), 403., 6., 0.004, 0.068);
            self.tone(seat.layer(0.039, 0.009, -0.18), 801., 9., 0.004, 0.048);
        } else {
            let wet = floor == Floor::Water;
            let mist = if wet { 0.18 } else { 0.083 };
            for (side, delay) in [(-0.47, 0.005), (0.47, 0.019)] {
                self.friction(
                    seat.layer(mist, delay, side),
                    [830., 5300.],
                    [0.023, 0.051],
                    0.,
                );
            }
            if wet {
                self.tone(seat.layer(0.036, 0.051, 0.36), 2450., -830., 0.003, 0.015);
            }
        }
    }
}

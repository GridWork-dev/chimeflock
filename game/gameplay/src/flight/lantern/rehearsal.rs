//! Input-only pilot for the test and the film. Hold forward, bank
//! under a turn-rate limit, and tap climb or dive in twelfths of a second.
use super::{DT, Flight, Input, Place, Run};
use crate::flight::wrap;
use glam::Vec2;

#[derive(Default)]
pub struct Pilot {
    yaw: f32,
    lift: f32,
}

impl Pilot {
    pub fn input(&mut self, run: &Run, game: &Flight) -> Input {
        if run.complete() {
            return Input {
                yaw: self.yaw,
                ..Default::default()
            };
        }
        let line = run.target() - game.pose.center();
        if line.with_y(0.).length() > 1.5 {
            let error = wrap((-line.x).atan2(-line.z) - self.yaw);
            self.yaw = wrap(self.yaw + (error * 0.13).clamp(-5. * DT, 5. * DT));
        }
        if run.ticks.is_multiple_of(10) {
            // Both first canal openings fit a hands-off skim below the bridge.
            let height = if run.place == Place::Canal && run.next < 2 {
                0.
            } else {
                line.y - 0.048 * game.pose.velocity.y
            };
            self.lift = if height > 0.75 {
                1.
            } else if height < -0.95 {
                -1.
            } else {
                0.
            };
        }
        Input {
            movement: Vec2::Y,
            yaw: self.yaw,
            launch: run.ticks == 0,
            held: !run.landing(),
            lift: self.lift,
            ..Default::default()
        }
    }
}

//! Ordered lantern runs use the district's own flight, float and collision
//! rules. No journey steps, campaign gates or checkpoint changes occur here.
pub mod rehearsal;

use super::{
    Chime, DT, Events, Flight, Input,
    journey::{Place, cart},
};
use glam::Vec3;

use super::layout::{self, v};

// Climb over the float, thread the eaves, turn across the north arch and
// dive back between the shops. The return arc leads into the running stride.
const STREET: [Vec3; 7] = {
    let g = layout::STREET.lantern.gates;
    [
        v(g[0]),
        v(g[1]),
        v(g[2]),
        v(g[3]),
        v(g[4]),
        v(g[5]),
        v(g[6]),
    ]
};

// The low approach under the bridge comes first. Rise along the right
// bank, turn across the bows of the boats and skim down the opposite side,
// leaving room to turn around the moored boat before the last dive.
const CANAL: [Vec3; 8] = {
    let g = layout::CANAL.lantern.gates;
    [
        v(g[0]),
        v(g[1]),
        v(g[2]),
        v(g[3]),
        v(g[4]),
        v(g[5]),
        v(g[6]),
        v(g[7]),
    ]
};

pub const FINISH_RADIUS: f32 = 3.4;

#[derive(Clone, Debug)]
pub struct Run {
    pub place: Place,
    pub age: f32,
    pub ticks: u32,
    pub next: usize,
    finished: bool,
    ringing: u8,
    /// Gate flash length from the run's tuning, copied on each step.
    flash_ticks: u8,
}
impl Run {
    pub fn new(place: Place) -> Self {
        Self {
            place,
            age: 0.,
            ticks: 0,
            next: 0,
            finished: false,
            ringing: 0,
            flash_ticks: super::feel::EMBEDDED.lantern.flash,
        }
    }
    fn gates(&self) -> &'static [Vec3] {
        match self.place {
            Place::Street => &STREET,
            Place::Canal => &CANAL,
            _ => &[],
        }
    }
    pub fn count(&self) -> usize {
        self.gates().len()
    }
    pub fn complete(&self) -> bool {
        self.finished
    }
    pub fn landing(&self) -> bool {
        self.next > 0 && self.next == self.count()
    }
    pub fn flash(&self) -> f32 {
        f32::from(self.ringing) / f32::from(self.flash_ticks)
    }
    pub fn finish(&self) -> Vec3 {
        if self.place == Place::Street {
            v(layout::STREET.lantern.finish)
        } else {
            v(layout::CANAL.lantern.finish)
        }
    }
    pub fn target(&self) -> Vec3 {
        self.gates()
            .get(self.next)
            .copied()
            .unwrap_or_else(|| self.finish())
    }
    /// Face each opening along the bisector of its two legs. A missed
    /// opening remains crossable from either side, even at a hairpin.
    pub fn gate(&self, i: usize) -> Option<Chime> {
        let gates = self.gates();
        let center = *gates.get(i)?;
        let previous = if i == 0 {
            self.place.spawn(false).0
        } else {
            gates[i - 1]
        };
        let next = gates.get(i + 1).copied().unwrap_or_else(|| self.finish());
        let incoming = (center - previous).with_y(0.).normalize();
        let outgoing = (next - center).with_y(0.).normalize();
        Some(Chime {
            center,
            normal: (incoming + outgoing).normalize(),
        })
    }

    pub fn step(&mut self, game: &mut Flight, input: Input) -> Events {
        // A pilot may look, aim or read the route for as long as they like.
        // The moving float always starts in the same place on the first input.
        if self.ticks > 0 || input.jump || input.launch || input.movement.length_squared() > 0. {
            if !self.finished {
                self.ticks = self.ticks.saturating_add(1);
            }
            self.age += DT;
            if self.place == Place::Street {
                game.set_float(Some(cart(self.age)));
            }
        }
        self.flash_ticks = game.feel.lantern.flash;
        let before = game.pose.center();
        let mut events = game.step(input);
        // The square's free-flight chimes share these coordinates.
        events.rings = 0;
        events.complete = false;
        self.ringing = self.ringing.saturating_sub(1);
        if self.finished {
            return events;
        }
        let after = game.pose.center();
        if let Some(gate) = self.gate(self.next) {
            // Releasing on the crossing tick still counts as a clean pass.
            if (game.slipping() || events.recall) && gate.crossed(before, after) {
                events.rings = 1 << self.next;
                self.next += 1;
                self.ringing = self.flash_ticks;
            }
        } else if self.landing()
            && game.grounded()
            && game.home() == 3
            && game.pose.horizontal_speed() >= 2.
            && after.distance(self.finish()) <= FINISH_RADIUS
        {
            self.finished = true;
            events.complete = true;
        }
        events
    }
}

#[cfg(test)]
mod tests;

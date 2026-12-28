//! Control state belongs to the player, independent of story progress and
//! comparison scores. A physical hold winds Launch. A logical hold keeps
//! the mask flying between takeoff and an explicit call.
use super::session::Session;
use cf_gameplay::flight::{DT, Impulse, Input};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Style {
    Carry,
    Launch,
    Wingbeat,
}

impl Style {
    pub const ALL: [Self; 3] = [Self::Carry, Self::Launch, Self::Wingbeat];
    pub fn name(self) -> &'static str {
        match self {
            Self::Carry => "Carry",
            Self::Launch => "Launch",
            Self::Wingbeat => "Wingbeat",
        }
    }
    pub fn separate(self) -> bool {
        self != Self::Carry
    }
}

#[derive(Clone, Default)]
pub(super) struct Gesture {
    pub wind: f32,
    // The cloth can still settle after the player lets a draw go. Keep this
    // motion out of the gauge, speed curve and launch buffer.
    stance: [f32; 2],
    unwind: f32,
    charging: Option<u16>,
    held: bool,
    flying: bool,
}

impl Gesture {
    pub fn flying(&self) -> bool {
        self.flying
    }

    pub fn cancel_preparation(&mut self) {
        // A key-up in a menu must never start the next flight.
        self.charging = None;
        self.wind = 0.;
    }

    pub fn stance(&self, fraction: f32) -> f32 {
        let [a, b] = self.stance;
        a + (b - a) * fraction.clamp(0., 1.)
    }

    pub fn charging(&self) -> bool {
        self.charging.is_some()
    }

    pub fn drive(&mut self, style: Style, input: &mut Input, call: bool) {
        let pressed = input.launch;
        let held = input.held;
        if self.charging.is_none() {
            self.wind = (self.wind - DT / 0.1).max(0.);
        }
        if input.land || (call && style.separate()) {
            // A new grip may already be down as the current flock is
            // called. Wind the next jump without taking away this recall.
            let next = style == Style::Launch && self.flying && held && !input.land;
            self.cancel_preparation();
            if next {
                self.charging = Some(0);
            }
            self.flying = false;
            input.launch = false;
            input.cancel_launch = call;
            input.held = false;
        } else {
            match style {
                Style::Carry => {
                    if !held && (self.held || pressed) {
                        input.impulse = Impulse::Carry;
                    }
                }
                Style::Launch => {
                    input.launch = false;
                    if pressed && !self.flying {
                        self.wind = 0.;
                        self.charging = Some(0);
                    }
                    if let Some(ticks) = self.charging {
                        if held {
                            let elapsed = ticks.saturating_add(1);
                            self.charging = Some(elapsed);
                            let t = (f32::from(elapsed) * DT / 0.42).min(1.);
                            self.wind = t * t * (3. - 2. * t);
                        } else {
                            // A press and release between steps is still a
                            // real launch, with no stored acceleration.
                            input.launch = true;
                            input.impulse = Impulse::Launch(self.wind);
                            self.flying = true;
                            self.charging = None;
                        }
                    }
                    input.held = self.flying;
                }
                Style::Wingbeat => {
                    if pressed && self.flying {
                        input.impulse = Impulse::Beat;
                        input.launch = false;
                    }
                    self.flying |= pressed;
                    input.held = self.flying;
                }
            }
        }
        self.held = held;
        // Restore the shoulders over 150 ms, even when a quick right click
        // cleared the actual charge in one tick. Re-gripping starts at zero.
        self.unwind = self.wind.max(self.unwind - DT / 0.15);
        let u = self.unwind;
        let eased = u * u * (3. - 2. * u);
        self.stance = [self.stance[1], eased];
    }
}

impl Session {
    pub(super) fn style(&self) -> Style {
        self.comparison.as_ref().map_or(Style::Launch, |c| c.style)
    }
    pub(super) fn separate_call(&self) -> bool {
        self.style().separate()
    }
    pub(super) fn mouse_aim(&self) -> bool {
        self.comparison.is_some() || !self.records.free_look
    }
}

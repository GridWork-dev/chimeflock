//! The gesture belongs to the visit, never to the durable reward. Record its
//! start at the scoring tick. Pausing, inspecting and redrawing only sample it.
use super::{BANK, Journey, Place, Pose, Tick, Vec3, ease};
use cf_gameplay::flight::journey::{OutingCue, waters::FISH};

#[derive(Clone, Debug, Default)]
pub(in crate::flight) struct Visits {
    out: [bool; 3],
    cups: [Option<f32>; 3],
    beetle: Option<f32>,
    mend: Option<(Vec3, f32)>,
    recognition: Option<f32>,
}

#[derive(Clone, Copy, Default)]
pub(in crate::flight) struct Reply {
    pub cups: [f32; 3],
    pub sleeve: f32,
    pub mend: Option<(Vec3, f32)>,
    pub tug: f32,
}

fn beat(age: f32, rise: f32, fall: f32) -> f32 {
    ease(age / rise) * (1. - ease((age - rise) / fall))
}

// Ease into a small, sustained gesture. Retain the event's original end
// time so changing motion settings cannot start a second response.
fn gesture(age: f32, rise: f32, fall: f32, steady: bool) -> f32 {
    if steady {
        let end = rise + fall;
        let edge = end * 0.3;
        0.52 * ease(age / edge) * ease((end - age) / edge)
    } else {
        beat(age, rise, fall)
    }
}

impl Visits {
    pub(super) fn observe(&mut self, n: &Journey, tick: Tick, p: Pose) {
        let state = n.progress;
        let t = n.age;
        match state.place {
            Place::Aviary if state.trusted => {
                for (slot, out) in self.out.iter_mut().enumerate() {
                    if *out && p.home[slot] && tick.flight.wings > 0 {
                        self.cups[slot] = Some(t);
                    }
                    *out = !p.home[slot];
                }
            }
            Place::Street if state.mixed() && state.opened() && tick.shells > 0 => {
                // A second shell on this pass shouldn't restart the same sleeve.
                if self.beetle.is_none_or(|start| t - start > 0.86) {
                    self.beetle = Some(t);
                }
            }
            Place::Garden
                if state.trusted
                    && tick.shells > 0
                    && p.feet.with_y(0.).length_squared() < BANK * BANK =>
            {
                if self.beetle.is_none_or(|start| t - start > 0.7) {
                    self.beetle = Some(t);
                }
            }
            Place::Canal if state.outing.fish && n.waters.chase.is_none() => {
                // Keep the same greeting while hovering on the boundary. A
                // return from across the canal earns a fresh pair of tugs.
                let distance = p.center().distance_squared(FISH);
                if distance > 11. * 11. || state.outing.outfit.sash != 2 {
                    self.recognition = None;
                } else if distance < 7. * 7. {
                    self.recognition.get_or_insert(t);
                }
            }
            Place::Square if tick.outing == Some(OutingCue::Mend) => {
                self.mend = Some((p.center(), t));
            }
            _ => {}
        }
    }

    pub(in crate::flight) fn guide(&self, t: f32, steady: bool) -> f32 {
        self.beetle
            .map_or(0., |at| gesture(t - at - 0.05, 0.16, 0.48, steady))
    }

    pub(in crate::flight) fn sample(&self, t: f32, steady: bool) -> Reply {
        Reply {
            cups: self
                .cups
                .map(|time| time.map_or(0., |at| gesture(t - at, 0.09, 0.39, steady))),
            sleeve: self
                .beetle
                .map_or(0., |at| gesture(t - at - 0.21, 0.15, 0.47, steady)),
            mend: self
                .mend
                .and_then(|(pos, at)| ((0.0..0.75).contains(&(t - at))).then_some((pos, t - at))),
            tug: self.recognition.map_or(0., |at| {
                if steady {
                    gesture(t - at - 0.21, 0.22, 0.51, true)
                } else {
                    beat(t - at - 0.21, 0.11, 0.2) + beat(t - at - 0.59, 0.11, 0.24)
                }
            }),
        }
    }
}

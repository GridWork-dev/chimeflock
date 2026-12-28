//! The keeper lets the first seam settle. On a rematch it takes up
//! alternate ends of the sash. A successful call locks that opening while
//! the third group waits its normal delay and makes the real crossing.
use super::{Act, Beat, EYE, Flight, Journey, Pose, Release, SEAM, Tick, Vec3, across};
use crate::flight::{RETURN_DELAYS, ease};

const CATCH: u16 = 18;
const PULL: u16 = 42;
const SETTLE: u16 = 72;
const PERIOD: u16 = 228;
const OPEN: u16 = 76;
const CLOSE: u16 = 154;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slip {
    Early,
    Wide,
    Short,
    Timing,
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    Catch,
    Draw,
    Shift,
    Open,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Keeper {
    pub rematch: bool,
    pub slip: Option<Slip>,
    pub aligned: bool,
    reel: u16,
    ticks: u16,
}

impl Keeper {
    pub(super) fn begin(rematch: bool) -> Self {
        Self {
            rematch,
            ..Self::default()
        }
    }

    fn advance(&mut self) {
        self.ticks += 1;
        // Hold as long as the player needs, even through a long hover.
        if self.ticks == PULL + 2 * PERIOD {
            self.ticks = PULL;
        }
        if !self.rematch {
            self.ticks = self.ticks.min(SETTLE);
        }
    }

    fn beat(self) -> u16 {
        self.ticks.saturating_sub(PULL) % PERIOD
    }

    pub fn phase(self) -> Pull {
        if self.ticks < CATCH {
            Pull::Catch
        } else if self.ticks < PULL {
            Pull::Draw
        } else if self.rematch {
            if (OPEN..CLOSE).contains(&self.beat()) {
                Pull::Open
            } else {
                Pull::Shift
            }
        } else if self.ticks < SETTLE {
            Pull::Shift
        } else {
            Pull::Open
        }
    }

    pub fn tension(self) -> f32 {
        ease(f32::from(self.ticks) / f32::from(CATCH))
    }

    /// Position of the two hems. They rest together on the scoring
    /// plane during the open beat, staying there through the recall.
    pub fn seam(self) -> Vec3 {
        SEAM + Vec3::Y * self.displacement() * 2.22
    }

    /// Signed height of the cloth in units of its full travel.
    pub fn displacement(self) -> f32 {
        let ramp = |t: u16, start: u16, end: u16| {
            ease(f32::from(t.saturating_sub(start)) / f32::from(end - start))
        };
        let height = if self.ticks < PULL {
            ramp(self.ticks, CATCH, PULL)
        } else if !self.rematch {
            1. - ramp(self.ticks, PULL, SETTLE)
        } else {
            let t = self.beat();
            let sign = if self.ticks < PULL + PERIOD { 1. } else { -1. };
            sign * (1. - ramp(t, 16, OPEN) - ramp(t, CLOSE, PERIOD - 16))
        };
        // A first catch can be recalled during the short pull. Centre
        // the cloth during the scout's wait at the pearl, before it flies.
        height * (1. - ramp(self.reel, 0, RETURN_DELAYS[SCOUT]))
    }

    /// Zero when the keeper raises the cloth, one on the first open tick.
    /// The same dial works as a still readout with motion reduced.
    pub fn window(self) -> f32 {
        let t = self.beat();
        if self.ticks < PULL || t < OPEN {
            0.
        } else {
            f32::from(CLOSE.saturating_sub(t)) / f32::from(CLOSE - OPEN)
        }
    }

    pub(super) fn forecast(&mut self, game: &Flight, line: Release) -> bool {
        self.aligned = can_stitch(game, line);
        self.aligned && self.phase() == Pull::Open
    }
}

const SCOUT: usize = 2;

fn crossed_seam(g: &Flight, before: Pose) -> bool {
    let from = before.flock[SCOUT];
    let to = g.pose.flock[SCOUT];
    if !g.homing(SCOUT) || from.x <= SEAM.x || to.x > SEAM.x || g.pose.center().x >= SEAM.x {
        return false;
    }
    let hit = from.lerp(to, (from.x - SEAM.x) / (from.x - to.x));
    hit.distance(SEAM) < 1.95
}

/// Check the recall the player is about to make. A beetle can
/// swing wide even when the mask is inside the far tassel's circle.
fn can_stitch(g: &Flight, mut input: Release) -> bool {
    if !across(g.pose) || g.opening() || g.pose.flock[SCOUT].x <= SEAM.x {
        return false;
    }
    let mut preview = g.clone();
    for _ in 0..120 {
        let before = preview.pose;
        let event = preview.step(input.advance());
        if event.short_slip || event.split {
            return false;
        }
        if crossed_seam(&preview, before) {
            return true;
        }
        if preview.pose.home[SCOUT] {
            break;
        }
    }
    false
}

pub(super) fn step(n: &mut Journey, g: &Flight, before: Pose, tick: &mut Tick) {
    let h = &mut n.hall;
    let p = g.pose;
    let at = p.flock[SCOUT];
    let miss = match h.act {
        Act::Cast if tick.flight.recall || !g.slipping() => Slip::Early,
        // An oblique shot can curve back in. Only the endpoint counts.
        Act::Cast
            if g.feint_target()
                .is_some_and(|end| end.distance_squared(at) < 1e-6) =>
        {
            if at.distance(EYE) < 1.85 {
                h.act = Act::Braced;
                h.beat(n.age, tick, Beat::Braced);
                return;
            }
            Slip::Wide
        }
        Act::Cast if h.last_result(n.age).is_none() => Slip::Wide,
        Act::Braced if tick.flight.recall => {
            if tick.flight.short_slip || !across(before) || before.flock[SCOUT].x <= SEAM.x {
                Slip::Short
            } else if h.keeper.rematch && h.keeper.phase() != Pull::Open {
                Slip::Timing
            } else {
                // Judge the beat the player saw, before advancing time.
                // A first-time player may anticipate the final short pull.
                h.act = Act::Reel;
                return;
            }
        }
        Act::Reel => {
            h.keeper.reel = (h.keeper.reel + 1).min(RETURN_DELAYS[SCOUT]);
            if crossed_seam(g, before) {
                n.progress.outing.silk = true;
                h.act = Act::Idle;
                h.beat(n.age, tick, Beat::Mended);
                return;
            }
            if !p.home[SCOUT] && !tick.flight.split {
                return;
            }
            Slip::Line
        }
        _ if tick.flight.split || !g.slipping() => Slip::Early,
        Act::Braced => {
            h.keeper.advance();
            return;
        }
        _ => return,
    };
    h.keeper.slip = Some(miss);
    h.act = Act::Idle;
    h.beat(n.age, tick, Beat::Slipped);
}

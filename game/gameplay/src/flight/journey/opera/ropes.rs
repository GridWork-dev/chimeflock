//! Only the real return can move the rope. Preview the same crossing with
//! held steering, including the last group's coast and the falling mask.
use super::Release;
use super::{Act, Beat, Chapter, Flight, Hall, Journey, OutingCue, Pose, Tick, Vec3};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Adjustment {
    #[default]
    Near,
    Room,
    Steady,
    Low,
    High,
    Wide,
}

impl Adjustment {
    pub const ALL: [Self; 6] = [
        Self::Near,
        Self::Room,
        Self::Steady,
        Self::Low,
        Self::High,
        Self::Wide,
    ];
}

pub(super) fn loop_at(chapter: Chapter) -> Option<(Vec3, usize)> {
    match chapter {
        Chapter::Audience => Some((Hall::EAST, 0)),
        Chapter::East => Some((Hall::WEST, 1)),
        _ => None,
    }
}

/// A slide along the silk and a wing already in its plane do not count.
pub(super) fn crossing(a: Vec3, b: Vec3, center: Vec3) -> Option<Vec3> {
    let d = b.z - a.z;
    if d.abs() < 1e-5 {
        return None;
    }
    let u = (center.z - a.z) / d;
    (u > 0. && u <= 1.).then(|| a.lerp(b, u))
}

#[derive(Default, Clone, Debug)]
pub(super) struct Return {
    side: [f32; 3],
    straddled: bool,
    near: Option<Vec3>,
    crossing: Option<(f32, Vec3)>,
}

impl Return {
    fn begin(before: Pose, at: Vec3, short: bool) -> Self {
        // Commit the side before delayed wings coast. A near-side call
        // cannot be rescued by the scout drifting through after release.
        let side = before.flock.map(|p| {
            let z = p.z - at.z;
            if short || z.abs() < 0.18 {
                0.
            } else {
                z.signum()
            }
        });
        let straddled = side.iter().any(|&s| (before.center().z - at.z) * s < -0.18);
        Self {
            side,
            straddled,
            ..Self::default()
        }
    }

    fn caught(&mut self, game: &Flight, before: Pose, at: Vec3, age: f32) -> bool {
        let p = game.pose;
        for (i, from) in before.flock.into_iter().enumerate() {
            if !game.homing(i) {
                continue;
            }
            let to = p.flock[i];
            if (p.center().z - at.z) * self.side[i] < -0.18
                && let Some(point) = crossing(from, to, at)
            {
                let gap = point.distance_squared(at);
                if gap < Hall::LIP.powi(2) {
                    return true;
                }
                if self
                    .crossing
                    .is_none_or(|(_, old)| gap < old.distance_squared(at))
                {
                    self.crossing = Some((age, point));
                }
            }
            let gap = to.distance_squared(at);
            if gap < 36. && self.near.is_none_or(|old| gap < old.distance_squared(at)) {
                self.near = Some(to);
            }
        }
        false
    }

    fn adjustment(&self, at: Vec3) -> Adjustment {
        let Some((_, point)) = self.crossing else {
            // A group was already across at the call. The mask can drift
            // into the silk during that group's delay and erase the crossing.
            return if self.straddled {
                Adjustment::Room
            } else {
                Adjustment::Near
            };
        };
        let offset = point - at;
        if offset.x.abs() > offset.y.abs() {
            Adjustment::Wide
        } else if offset.y < 0. {
            Adjustment::Low
        } else {
            Adjustment::High
        }
    }
}

impl Hall {
    /// The tassel moves on the actual crossing, before the flock is home.
    pub fn low_pass(&self, at: Vec3) -> Option<f32> {
        let (when, point) = self.returning.crossing?;
        (self.returning.adjustment(at) == Adjustment::Low && point.distance(at) < 5.)
            .then_some(when)
    }

    fn preview(&mut self, game: &Flight, at: Vec3, mut returning: Release) {
        self.aligned = false;
        self.setup = None;
        let p = game.pose;
        if !game.slipping() || game.opening() || p.center().distance_squared(at) > 14. * 14. {
            return;
        }
        let mut line = Return::begin(p, at, false);
        if !line.straddled {
            return;
        }
        // A bank can carry the mask more than a lip width during one
        // return. Show the setup until steering settles into a hover.
        if p.horizontal_speed() > Hall::LIP {
            self.setup = Some(Adjustment::Steady);
            return;
        }
        // One second bounds the work even if the player has left a scout
        // across the hall. No clocks, discoveries or events leave this copy.
        let mut preview = game.clone();
        for _ in 0..120 {
            let before = preview.pose;
            let e = preview.step(returning.advance());
            if e.short_slip {
                return;
            }
            if line.caught(&preview, before, at, 0.) {
                self.aligned = true;
                return;
            }
            if preview.home() == 3 {
                break;
            }
        }
        self.setup = Some(line.adjustment(at));
    }
}

pub(super) fn step(
    n: &mut Journey,
    game: &Flight,
    before: Pose,
    returning: Release,
    tick: &mut Tick,
) {
    let Some((at, index)) = n.hall.active_loop(n.progress.outing.chapter) else {
        return;
    };
    let hall = &mut n.hall;
    hall.preview(game, at, returning);
    if tick.flight.split {
        hall.returning = Return::default();
        hall.miss = None;
    }
    if tick.flight.recall {
        hall.returning = Return::begin(before, at, tick.flight.short_slip);
        let center = game.pose.center();
        hall.returning.near = (center.distance(at) < 7.8).then_some(center);
    }
    if hall.returning.caught(game, before, at, n.age) {
        hall.pulls[index] = Some(n.age);
        hall.reset_return();
        if matches!(hall.act, Act::West | Act::East) {
            if hall.act == Act::West {
                hall.act = Act::East;
                hall.beat(n.age, tick, Beat::Shadow);
            } else {
                n.progress.outing.encore = true;
                hall.act = Act::Idle;
                hall.beat(n.age, tick, Beat::Curtain);
            }
            return;
        }
        let (chapter, cue) = if index == 0 {
            (Chapter::East, OutingCue::East)
        } else {
            (Chapter::Moon, OutingCue::Moon)
        };
        n.progress.outing.chapter = chapter;
        tick.outing = Some(cue);
    } else if game.home() == 3
        && let Some(near) = hall.returning.near.take()
    {
        hall.miss = Some((n.age, near));
        hall.retry = hall.returning.adjustment(at);
        tick.hint(OutingCue::Miss);
    }
}

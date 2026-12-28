//! Glass minnows. Skim the living crescent, climb across the page and
//! brush it with a returning group before it settles into the next row.
use super::{Flight, Hall, Journey, Objective, OutingCue, Pose, Tick, Vec3, vec3};
use crate::flight::{DT, ease};

const RUSH: f32 = 1.85;
const SUSPENDED: f32 = 3.4;

impl Hall {
    /// The fish separate down the aisle when the mask cuts the surface.
    /// The shadow follows late and never breaks water.
    pub fn crescent(&self, time: f32, echo: bool) -> Vec3 {
        let t = time - if echo { 0.63 } else { 0. };
        let swim = Self::SHOAL + vec3(0.56 * (1.6 * t).sin(), 0., 0.83 * (1.27 * t).cos());
        let rush = self.split.map_or(0., |start| ease((t - start) / RUSH));
        let p = swim.lerp(self.sheet(), rush);
        if echo { p + Vec3::X * 4.55 } else { p }
    }

    fn sheet(&self) -> Vec3 {
        vec3(-11., 0.18, 8. - 1.55 * f32::from(self.row))
    }

    /// The real paper and the visible cue share the same curve, including
    /// its brief rise and fall. A save after recovery puts it on the rail.
    pub fn page(&self, t: f32, saved: bool) -> Vec3 {
        let now = t;
        let shelf = Self::STAND;
        if saved && self.recovered.is_none() {
            return shelf;
        }
        let t = self.recovered.unwrap_or(t);
        let base = self.sheet();
        let mut p = base + vec3(0.24 * (t * 1.47).sin(), 0., 0.28 * (t * 1.1).sin());
        if let Some(lift) = self.lift {
            let u = t - lift;
            let height = ease(u / 0.19) * ease((SUSPENDED - u) / 0.46);
            p += Vec3::Y * height * (2.97 + 0.14 * (u * 3.4).sin());
        }
        self.recovered.map_or(p, |start| {
            let u = ease((now - start) / 1.08);
            p.lerp(shelf, u) + Vec3::Y * ((1. - u) * u * 5.8)
        })
    }

    pub fn parting(&self, t: f32) -> f32 {
        self.split.map_or(0., |start| {
            let u = (t - start) / RUSH;
            ease(u * 6.) * ease((1. - u) * 2.9)
        })
    }
}

fn drop_page(h: &mut Hall, t: f32) {
    h.spill = Some(t);
    h.split = None;
    h.lift = None;
    h.row = (h.row + 1) % 3;
}

pub(super) fn step(n: &mut Journey, game: &mut Flight, before: Pose, tick: &mut Tick) {
    if n.progress.outing.score {
        return;
    }
    let t = n.age;
    let h = &mut n.hall;
    let p = game.pose;
    if let Some(lift) = h.lift {
        let age = t - lift;
        // Test relative motion, so the lift itself cannot teleport the page
        // through a wing. Only active travel home touches the paper.
        let page = h.page(t, false);
        let previous = h.page(t - DT, false);
        let brushed = (0..3).any(|i| {
            if !game.homing(i) {
                return false;
            }
            let a = before.flock[i] - previous;
            let d = (p.flock[i] - page) - a;
            let u = (-a.dot(d) / d.length_squared().max(f32::EPSILON)).clamp(0., 1.);
            (a + d * u).length_squared() < 1.55 * 1.55
        });
        if age > SUSPENDED - 0.14 {
            drop_page(h, t);
            tick.hint(OutingCue::Miss);
        } else if age > 0.08 && brushed {
            n.progress.outing.score = true;
            h.recovered = Some(t);
            tick.outing = Some(OutingCue::Score);
        }
    } else if let Some(split) = h.split {
        let delta = p.center() - h.sheet();
        if t - split > RUSH || tick.flight.recall {
            drop_page(h, t);
            tick.hint(OutingCue::Miss);
        } else if game.slipping()
            && delta.with_y(0.).length() < 2.2
            && (2.35..5.65).contains(&p.center().y)
            && p.velocity.z < -1.8
        {
            h.lift = Some(t);
            tick.hint(OutingCue::Thread);
        }
    } else if game.slipping()
        && p.feet.y < 1.12
        && p.horizontal_speed() > 3.8
        && h.spill.is_none_or(|spill| t - spill > 1.2)
    {
        let close = |at: Vec3| (p.center() - at).with_y(0.).length() < 1.97;
        if close(h.crescent(t, false)) {
            h.split = Some(t);
            tick.hint(OutingCue::Flash);
        } else if close(h.crescent(t, true)) {
            drop_page(h, t);
            tick.spill(game);
            game.pose.velocity.x = 5.;
            game.pose.velocity.z *= 0.35;
        }
    }
}

pub(super) fn goal(n: &Journey) -> (Vec3, Objective) {
    let h = &n.hall;
    if h.lift.is_some() {
        (h.page(n.age, false), Objective::CatchScore)
    } else if h.split.is_some() {
        (h.sheet().with_y(3.1), Objective::ClimbPage)
    } else {
        (h.crescent(n.age, false), Objective::SkimShoal)
    }
}

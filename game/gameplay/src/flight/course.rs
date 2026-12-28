//! One geometric description for the course, player, camera and scene.
//! The numbers live in `content/tuning/layout/world.toml` and `square.toml`.
use super::layout::{self, Ring, SQUARE, Square, WORLD, v};
use glam::{Vec3, vec3};

pub const HALF_WIDTH: f32 = WORLD.bounds.half_width;
pub const HALF_DEPTH: f32 = WORLD.bounds.half_depth;
pub const CEILING: f32 = WORLD.bounds.ceiling;
pub const DECK_TOP: f32 = SQUARE.deck.top;
pub const OX: Vec3 = v(SQUARE.place.ox);
pub const SPAWN: Vec3 = v(SQUARE.place.spawn);
pub const HOOP_RADIUS: f32 = 2.1;
pub const RADIUS: f32 = 0.32;
pub(super) const STEP_HEIGHT: f32 = 0.285;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Deck,
    Pier,
    Step,
    Terrace,
    Ox,
    Tower,
}
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub min: Vec3,
    pub max: Vec3,
    pub kind: Kind,
}
impl Solid {
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }
    pub fn over(self, p: Vec3, r: f32) -> bool {
        p.x > self.min.x - r && p.x < self.max.x + r && p.z > self.min.z - r && p.z < self.max.z + r
    }
    pub fn blocks(self, p: Vec3, height: f32) -> bool {
        self.over(p, RADIUS - 0.0001)
            && p.y < self.max.y - 0.0001
            && p.y + height > self.min.y + 0.0001
    }
    /// Slab test for the camera's swept near plane. Returns the fraction of
    /// the segment available before impact, including parallel rays.
    pub fn clearance(self, from: Vec3, to: Vec3, radius: f32) -> f32 {
        let delta = to - from;
        let mut start = 0.0f32;
        let mut end = 1.0f32;
        for axis in 0..3 {
            let lo = self.min[axis] - radius - from[axis];
            let hi = self.max[axis] + radius - from[axis];
            let d = delta[axis];
            if d.abs() < 1e-6 {
                if lo > 0. || hi < 0. {
                    return 1.;
                }
            } else {
                let a = lo / d;
                let b = hi / d;
                start = start.max(a.min(b));
                end = end.min(a.max(b));
                if start > end {
                    return 1.;
                }
            }
        }
        start
    }
}
#[derive(Clone, Debug)]
pub struct Court {
    pub solids: Vec<Solid>,
}
impl Default for Court {
    fn default() -> Self {
        Self::square(&layout::SQUARE)
    }
}
impl Court {
    /// The whole Festival Square, in a fixed order: deck, then each side's
    /// pier, tower, terrace and steps, then the Ox.
    pub fn square(l: &Square) -> Self {
        let mut solids = Vec::new();
        let mut add = |kind, center: Vec3, size: Vec3| {
            solids.push(Solid {
                kind,
                min: center - size * 0.5,
                max: center + size * 0.5,
            })
        };
        let deck = v(l.deck.size);
        add(
            Kind::Deck,
            vec3(0., l.deck.top - deck.y * 0.5, l.deck.z),
            deck,
        );
        let m = &l.mirrored;
        let st = &l.steps;
        for side in [-1., 1.] {
            let at = |c: [f32; 3]| vec3(side * c[0], c[1], c[2]);
            add(Kind::Pier, at(m.pier.center), v(m.pier.size));
            add(Kind::Tower, at(m.tower.center), v(m.tower.size));
            add(Kind::Terrace, at(m.terrace.center), v(m.terrace.size));
            for i in 0..st.count {
                let h = (i + 1) as f32 * st.rise;
                add(
                    Kind::Step,
                    vec3(side * (st.first_x + st.run * i as f32), h / 2., st.z),
                    vec3(st.run, h, st.depth),
                );
            }
        }
        add(
            Kind::Ox,
            v(l.place.ox) + vec3(0., l.ox_body.lift, 0.),
            v(l.ox_body.size),
        );
        Self { solids }
    }
}
impl Court {
    pub fn floor(&self, p: Vec3, radius: f32, step: f32) -> f32 {
        let mut high = 0f32;
        for &s in &self.solids {
            if s.over(p, radius) && s.max.y <= p.y + step + 0.0001 {
                high = high.max(s.max.y);
            }
        }
        high
    }
    /// Sweep the horizontal ray to the first lip, even when a boosted
    /// look-ahead ends on the far side of a gate. Check the first body
    /// width inside the mouth so the float's side panels still block it.
    pub(super) fn skim_lintel(&self, feet: Vec3, velocity: Vec3) -> Option<f32> {
        let ahead = feet + velocity * 0.18;
        let (entry, excess) = self
            .solids
            .iter()
            .filter_map(|s| {
                let excess = feet.y + super::BODY - s.min.y;
                if s.kind != Kind::Deck
                    || !(0.0..=0.23).contains(&excess)
                    || s.over(feet, RADIUS - 0.0001)
                {
                    return None;
                }
                let y = s.min.y;
                let t = s.clearance(feet.with_y(y), ahead.with_y(y), RADIUS);
                (t < 1.).then_some((t, excess))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let mouth = feet.lerp(ahead, entry) - Vec3::Y * (excess + 0.02);
        let through = mouth + velocity.normalize_or_zero() * (2. * RADIUS);
        (mouth.y >= 0.
            && self
                .solids
                .iter()
                .all(|s| !s.blocks(mouth, super::BODY) && !s.blocks(through, super::BODY)))
        .then_some(excess)
    }

    /// Decide the whole axis move before committing any rise. Both axes
    /// share one height budget measured from the start of the tick.
    pub(super) fn step_over(
        &self,
        mut next: Vec3,
        start_y: f32,
        grounded: bool,
    ) -> Result<Vec3, Solid> {
        let mut top = next.y;
        for &s in &self.solids {
            if !s.blocks(next, super::BODY) {
                continue;
            }
            let rise = if grounded {
                STEP_HEIGHT
            } else if matches!(
                s.kind,
                Kind::Deck | Kind::Step | Kind::Tower | Kind::Terrace
            ) {
                0.18
            } else {
                0.
            };
            if s.max.y > (start_y + rise).min(CEILING) {
                return Err(s);
            }
            top = top.max(s.max.y);
        }
        if top > next.y {
            next.y = top;
            // A beam that cleared our head on the way in may not clear
            // it now. Test even solids encountered before the step.
            if let Some(&blocked) = self.solids.iter().find(|s| s.blocks(next, super::BODY)) {
                return Err(blocked);
            }
        }
        Ok(next)
    }

    pub fn camera_limit(&self, from: Vec3, to: Vec3, radius: f32) -> f32 {
        let mut t = 1.0f32;
        let delta = to - from;
        for &s in &self.solids {
            t = t.min(s.clearance(from, to, radius));
        }
        for (i, limit) in [(0, HALF_WIDTH), (2, HALF_DEPTH)] {
            let d = delta[i];
            if d.abs() > 1e-6 {
                t = t.min(((limit - radius) * d.signum() - from[i]) / d);
            }
        }
        if delta.y < 0. {
            t = t.min((radius - from.y) / delta.y);
        }
        t.clamp(0., 1.)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Chime {
    pub center: Vec3,
    pub normal: Vec3,
}
impl Chime {
    pub fn crossed(self, from: Vec3, to: Vec3) -> bool {
        let a = (from - self.center).dot(self.normal);
        let b = (to - self.center).dot(self.normal);
        if a * b > 0. || (a - b).abs() < 0.0001 {
            return false;
        }
        from.lerp(to, a / (a - b)).distance(self.center) <= HOOP_RADIUS - 0.06
    }
}
const fn chime(r: Ring) -> Chime {
    Chime {
        center: v(r.center),
        normal: v(r.normal),
    }
}
/// The square's free-flight rings, as built, in scoring order.
pub const CHIMES: [Chime; 6] = {
    let r = SQUARE.ring.all();
    [
        chime(r[0]),
        chime(r[1]),
        chime(r[2]),
        chime(r[3]),
        chime(r[4]),
        chime(r[5]),
    ]
};

#[cfg(test)]
mod edges;

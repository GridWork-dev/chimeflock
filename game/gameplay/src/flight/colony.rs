//! Group paths are part of the simulation. Score and render their actual
//! movement, including the time spent clearing the float or the balcony post.
use super::{
    BODY, CEILING, Court, DT, Events, Flight, Form, HALF_DEPTH, HALF_WIDTH, Input, Kind, Pose,
    RADIUS, Solid, Species, damp, ease, seconds,
};
use glam::{Quat, Vec3, vec3};

#[cfg(any(test, feature = "dev-viewer"))]
mod bats;
mod bend;
mod silk;

// The last group to hear a recall takes the risk of the long flight home.
const SCOUT: usize = 2;

pub const FLOAT_WIDTH: f32 = 8.8;
pub const FLOAT_DEPTH: f32 = 2.2;
pub const FLOAT_HEIGHT: f32 = 4.5;
pub const FLOAT_OPENING: f32 = 3.2;
pub const FLOAT_LINTEL: f32 = 3.8;

#[derive(Clone, Default, Debug)]
pub(super) struct Routes {
    #[cfg(any(test, feature = "dev-viewer"))]
    bats: [bool; 3],
    homing: [bool; 3],
    float: Option<Vec3>,
    transport: Vec3,
    post: Option<Solid>,
    // The older flight playground tied momentum to the third arrival.
    // A mixed colony's extra travel time must not alter a dive or landing.
    pub(super) carry: Option<u16>,
    outward: [Vec3; 3],
    feint: Option<Vec3>,
    bend: bend::Guide,
    silk: [u16; 3],
    bank_ticks: i8,
}

fn panels(at: Vec3) -> [Solid; 3] {
    let half = FLOAT_WIDTH / 2.;
    let depth = FLOAT_DEPTH / 2.;
    let gap = FLOAT_OPENING / 2.;
    let panel = |kind, x, right, y, top| Solid {
        kind,
        min: at + vec3(x, y, -depth),
        max: at + vec3(right, top, depth),
    };
    [
        panel(Kind::Pier, -half, -gap, 0., FLOAT_LINTEL),
        panel(Kind::Pier, gap, half, 0., FLOAT_LINTEL),
        panel(Kind::Deck, -half, half, FLOAT_LINTEL, FLOAT_HEIGHT),
    ]
}

#[cfg(not(any(test, feature = "dev-viewer")))]
impl Flight {
    pub fn bats(&self) -> [bool; 3] {
        [false; 3]
    }
}

impl Flight {
    /// Spawn the gathered colony on the supplied course with interpolation
    /// already synchronized. Feet on a raised surface count as grounded.
    /// All colonies in the journey get the same 0.33 s of forward carry.
    pub fn at(feet: Vec3, yaw: f32, court: Court) -> Self {
        let on_ground = (feet.y - court.floor(feet, RADIUS, 0.)).abs() < 0.001;
        let pose = Pose {
            feet,
            yaw,
            flock: [feet + Vec3::Y * 1.16; 3],
            airborne: if on_ground { 0. } else { 1. },
            ..Pose::default()
        };
        Self {
            pose,
            previous: pose,
            grounded: on_ground,
            routes: Routes {
                carry: Some(0),
                // The practice post stands at the origin. Ignore gate supports.
                post: court
                    .solids
                    .iter()
                    .copied()
                    .find(|s| s.kind == Kind::Pier && s.over(Vec3::ZERO, 0.)),
                ..Routes::default()
            },
            court,
            ..Self::default()
        }
    }

    /// True during a group’s active route home on the last tick, including
    /// arrival. An outward glide before a group hears the call cannot ring.
    pub fn homing(&self, group: usize) -> bool {
        self.routes.homing.get(group).copied().unwrap_or(false)
    }

    /// Index into the real flock, while this group is away on a feint.
    pub fn feint_group(&self) -> Option<usize> {
        self.routes.feint.map(|_| SCOUT)
    }

    /// The chosen point stays put when the player turns the mask away.
    pub fn feint_target(&self) -> Option<Vec3> {
        self.routes.feint
    }

    pub(super) fn send_feint(&mut self, c: Input, e: &mut Events) {
        if !self.slipping() || e.split {
            if e.recall && self.feint_bent() {
                // Do not coast through the next corner while the late
                // group waits to hear the one shared recall.
                self.flock_drift[SCOUT] = Vec3::ZERO;
            }
            self.routes.feint = None;
            self.routes.bend.close(e.recall);
        }
        if let Some(goal) = &mut self.routes.feint {
            if !self.recall_pending {
                self.routes.bend.guide(c, goal);
            }
            return;
        }
        if !c.feint
            || !c.held
            || !self.slipping()
            || self.recall_pending
            || !c.yaw.is_finite()
            || !c.lift.is_finite()
        {
            return;
        }
        let from = self.pose.center();
        let y = (from.y.max(2.) + 4. * c.lift.clamp(-1., 1.)).clamp(0.75, CEILING);
        let ahead = (from + Quat::from_rotation_y(c.yaw) * Vec3::NEG_Z * 10.).with_y(y);
        let reach = self.court.camera_limit(from, ahead, MARGIN);
        if reach >= 0.15 {
            self.routes.bend.start(
                c,
                self.pose.flock[SCOUT],
                from,
                ahead,
                reach,
                self.routes.silk[SCOUT] > 0,
            );
            self.routes.feint = Some(from.lerp(ahead, reach));
            e.feint = true;
        }
    }

    pub fn float_center(&self) -> Option<Vec3> {
        self.routes.float
    }

    /// Set the cart's ground anchor before a fixed step. Share the same solids
    /// with player collision, camera queries and the three moving groups.
    pub fn set_float(&mut self, center: Option<Vec3>) {
        let center = center.filter(|c| c.is_finite()).map(|c| c.with_y(0.));
        if center == self.routes.float {
            return;
        }
        self.routes.transport = match (self.routes.float, center) {
            (Some(old), Some(new)) if new.distance(old) <= 0.25 => new - old,
            _ => Vec3::ZERO,
        };
        if let Some(old) = self.routes.float {
            let retired = panels(old);
            let solids = &mut self.court.solids;
            // Remove only the three panels we own. The host may have
            // appended unrelated geometry since the last fixed step.
            for panel in retired {
                if let Some(index) = solids
                    .iter()
                    .rposition(|s| panel.kind == s.kind && panel.min == s.min && panel.max == s.max)
                {
                    solids.remove(index);
                }
            }
        }
        if let Some(anchor) = center {
            self.court.solids.extend(panels(anchor));
        }
        self.routes.float = center;
    }

    pub(super) fn flock(&mut self, e: &mut Events) {
        self.update_silk(e);
        let obstacle = self.routes.obstacle();
        let (motion, colony) = (self.feel.motion, self.feel.colony);
        let top = colony.group_speed * DT;
        let p = &mut self.pose;
        let target = p.center();
        let forward = p.forward();
        let side = forward.cross(Vec3::Y);
        let t = p.time;
        self.routes.homing = [false; 3];
        let slide = |point: Vec3| obstacle.as_ref().map_or(point, |wall| wall.slide(point));
        for i in 0..3 {
            let sign = [-1., 1., -1.][i];
            let beetle = self.groups[i] == Species::Beetle;
            let spider = self.groups[i] == Species::Spider;
            let here = slide(p.flock[i]);
            match (self.form, self.routes.feint) {
                (Form::Gathered, _) => p.flock[i] = target,
                (Form::Slip(_), Some(goal)) if i == SCOUT => {
                    // Depart from this group's real position. The moving cart
                    // can still cross its line after the destination is fixed.
                    let goal = slide(goal);
                    let step = top;
                    let next = self
                        .routes
                        .bend
                        .travel(here, step, &self.court, obstacle.as_ref())
                        .unwrap_or_else(|| match &obstacle {
                            Some(wall) => wall.travel(here, goal, step),
                            None => here + (goal - here).clamp_length_max(step),
                        });
                    self.flock_drift[i] = next - here;
                    p.flock[i] = next;
                }
                (Form::Slip(_), _) if self.routes.silk[i] > 0 => {
                    // A passing panel can push the anchor. No stored position
                    // can pull the group back through it on the next tick.
                    p.flock[i] = here;
                    self.flock_drift[i] = Vec3::ZERO;
                }
                (Form::Slip(age), _) => {
                    let launch = (f32::from(age) * DT * 6.).min(1.);
                    let reach = 0.89 + i as f32 * 0.36;
                    let sideways = if beetle {
                        side * (sign * (reach + 1.45) + p.bank * 1.6)
                    } else {
                        side * reach * sign * (0.82 + 0.21 * (t * 4. + i as f32).sin())
                    };
                    let desired = target + sideways * launch - forward * reach * 0.68
                        + Vec3::Y * (0.29 * (t * 3.1 + i as f32).sin() + 0.33);
                    // Keep the long tail of the V readable at running and flying speeds.
                    let rate = if beetle {
                        colony.beetle_formation_rate
                    } else {
                        colony.formation_rate[i]
                    };
                    let mut next = here.lerp(desired, damp(rate));
                    if let Some(wall) = obstacle.as_ref() {
                        let step = next.distance(here).min(top);
                        // While abreast of an edge the wing slides along it.
                        // Once its own place in formation clears the edge,
                        // catch up along a free route even if slip stays held.
                        if wall.clear(desired, desired) {
                            next = wall.travel(here, desired, step);
                        } else {
                            next = slide(here + (next - here).clamp_length_max(step));
                        }
                    } else if spider {
                        // Unpinning can leave several metres to make up.
                        next = here + (next - here).clamp_length_max(top);
                    }
                    self.flock_drift[i] = (next - here).clamp_length_max(top);
                    p.flock[i] = next;
                }
                #[cfg(any(test, feature = "dev-viewer"))]
                (Form::Returning(age), _)
                    if self.routes.bats[i] && !p.home[i] && age >= motion.return_delays[i] =>
                {
                    if age >= motion.return_delays[i] + seconds(colony.bat_wait) {
                        let step =
                            DT * (colony.bat_speed + p.velocity.length() * colony.return_carry);
                        p.flock[i] = bats::travel(&self.court, here, target, step);
                        self.routes.homing[i] = p.flock[i] != here;
                        if p.flock[i] == target {
                            p.home[i] = true;
                            e.wings += 1;
                        }
                    }
                }
                (Form::Returning(age), _) => {
                    if age == 0 {
                        // Remember the outside of the turn even after the
                        // mask levels off or doubles back through the gap.
                        self.routes.outward[i] = side
                            * if p.bank.abs() > 0.34 {
                                p.bank.signum()
                            } else {
                                sign
                            };
                    }
                    let species = self.groups[i] as usize;
                    let delay = motion.return_delays[i] + colony.late_start[species];
                    if p.home[i] {
                        p.flock[i] = target;
                    } else if age < delay {
                        // Carry the group's own heading until it hears the recall.
                        // A bank after release can now put the group to one side.
                        let arc = if beetle {
                            self.routes.outward[i] * DT * 2.4
                        } else {
                            Vec3::ZERO
                        };
                        p.flock[i] = slide(here + self.flock_drift[i] + arc);
                        self.flock_drift[i] *= 1. - damp(3.4);
                    } else {
                        let speed = colony.return_speed[species];
                        let step = DT * (speed + p.velocity.length() * colony.return_carry);
                        let delta = target - here;
                        if delta.length() <= step
                            || (age > 100
                                && self.routes.carry.is_none()
                                && obstacle.is_none()
                                && self.groups[i] == Species::Starling)
                        {
                            p.flock[i] = target;
                            p.home[i] = true;
                            e.wings += 1;
                        } else {
                            let aim = if beetle {
                                let bend = 1. - ease(f32::from(age - delay) / 18.);
                                slide(target + self.routes.outward[i] * 2.65 * bend)
                            } else {
                                target
                            };
                            p.flock[i] = match &obstacle {
                                Some(wall) => wall.travel(here, aim, step),
                                None if beetle => here + (aim - here).clamp_length_max(step),
                                None => here + delta.normalize_or_zero() * step,
                            };
                        }
                        self.routes.homing[i] =
                            !spider || (p.flock[i] != here && p.flock[i] != self.previous.flock[i]);
                    }
                }
            }
            #[cfg(any(test, feature = "dev-viewer"))]
            if self.routes.bats[i] && !p.home[i] && p.flock[i] != here && !self.routes.homing[i] {
                let to = p.flock[i];
                // The formation can slide inside the routing margin.
                // A departing scout or coasting group must be able to
                // leave that position with the same clearance as a dive.
                let formation = matches!(self.form, Form::Slip(_))
                    && (i != SCOUT || self.routes.feint.is_none());
                let limit = self.court.camera_limit(here, to, MARGIN);
                if limit < 1. && (formation || !bats::clear(&self.court, here, to)) {
                    // A held formation follows the mask past the flank.
                    // The coast before hearing a call has no such target.
                    p.flock[i] = if formation {
                        bats::travel(&self.court, here, target, here.distance(to).min(top))
                    } else {
                        // Keep the tangent of a grazing step. Reuse
                        // the normal drift decay on subsequent ticks.
                        let edge = here.lerp(to, (limit - 0.001).max(0.));
                        [to.with_x(here.x), to.with_y(here.y), to.with_z(here.z)]
                            .into_iter()
                            .filter(|&v| bats::clear(&self.court, here, v))
                            .min_by(|a, b| {
                                a.distance_squared(to).total_cmp(&b.distance_squared(to))
                            })
                            .unwrap_or(edge)
                    };
                    self.flock_drift[i] = p.flock[i] - here;
                }
            }
            p.flock[i].y = p.flock[i].y.max(0.18);
        }
        if let Form::Returning(age) = self.form {
            self.form = if p.home.iter().all(|h| *h) {
                Form::Gathered
            } else {
                Form::Returning(age.saturating_add(1))
            };
        }
    }
}

impl Routes {
    pub(super) fn update_carry(&mut self, events: Events) {
        if let Some(time) = &mut self.carry {
            *time = if events.recall {
                seconds(0.33)
            } else if events.jump || events.split {
                0
            } else {
                time.saturating_sub(1)
            };
        }
    }

    fn obstacle(&self) -> Option<Obstacle> {
        // The cart moves in the street and on the square. The post stays home.
        self.float
            .map(|at| Obstacle::Cart(panels(at)))
            .or_else(|| self.post.map(Obstacle::Post))
    }
}

impl Flight {
    /// A float can move into a stationary player between simulation ticks.
    /// Push toward the closest free horizontal face. Standing on the roof
    /// carries the mask with it, without changing the player's velocity.
    pub(super) fn move_with_cart(&mut self) {
        let Some(center) = self.routes.float else {
            return;
        };
        let [left, right, roof] = panels(center);
        let delta = std::mem::take(&mut self.routes.transport);
        let p = self.pose.feet;
        let free = |v: Vec3| {
            v.x.abs() <= HALF_WIDTH - RADIUS
                && v.z.abs() <= HALF_DEPTH - RADIUS
                && !self.court.solids.iter().any(|s| s.blocks(v, BODY))
        };
        if self.grounded && p.y == roof.max.y && roof.over(p + delta, RADIUS) && free(p + delta) {
            self.pose.feet += delta;
        } else if [left, right, roof].iter().any(|s| s.blocks(p, BODY)) {
            let offsets = [
                p.with_x(left.min.x - RADIUS),
                p.with_x(left.max.x + RADIUS),
                p.with_x(right.min.x - RADIUS),
                p.with_x(right.max.x + RADIUS),
                p.with_z(roof.min.z - RADIUS),
                p.with_z(roof.max.z + RADIUS),
            ];
            if let Some(dst) = offsets
                .into_iter()
                .filter(|&v| free(v))
                .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
            {
                self.pose.feet = dst;
            }
        }
    }
}

const CLEARANCE: f32 = 0.10;
const MARGIN: f32 = CLEARANCE + 0.04;

/// Two opposing faces. Routes can pass around either end, over the top or,
/// in a cart, under the lintel. The same geometry is used in both directions.
enum Obstacle {
    Cart([Solid; 3]),
    Post(Solid),
}

impl Obstacle {
    fn parts(&self) -> &[Solid] {
        match self {
            Self::Cart(s) => s,
            Self::Post(s) => std::slice::from_ref(s),
        }
    }

    fn clear(&self, a: Vec3, b: Vec3) -> bool {
        self.parts()
            .iter()
            .all(|s| s.clearance(a, b, CLEARANCE) >= 1.)
    }

    fn outline(&self) -> Solid {
        match self {
            Self::Cart(parts) => parts[2],
            Self::Post(s) => *s,
        }
    }

    // Clip the outward glide against the moving cloth. Do not ask for a
    // path to the mask until this group actually hears the recall.
    fn slide(&self, p: Vec3) -> Vec3 {
        if self.clear(p, p) {
            return p;
        }
        let hull = self.outline();
        let mut options = [
            p.with_x(hull.min.x - MARGIN),
            p.with_x(hull.max.x + MARGIN),
            p.with_z(hull.min.z - MARGIN),
            p.with_z(hull.max.z + MARGIN),
            p.with_y(hull.max.y + MARGIN),
            p,
        ];
        if let Self::Cart([l, r, top]) = self {
            options[5] = p
                .with_x(p.x.clamp(l.max.x + MARGIN, r.min.x - MARGIN))
                .with_y(p.y.min(top.min.y - MARGIN));
        }
        options
            .into_iter()
            .filter(|&v| self.clear(v, v))
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
            .unwrap_or(p)
    }

    // Project the relevant corners of both faces to the target’s height.
    fn edges(&self, p: Vec3) -> [Vec3; 8] {
        let hull = self.outline();
        let opening = match self {
            Self::Cart([l, r, top]) => p
                .with_x(p.x.clamp(l.max.x + MARGIN, r.min.x - MARGIN))
                .with_y(p.y.min(top.min.y - MARGIN)),
            Self::Post(_) => p.with_y(hull.max.y + MARGIN),
        };
        let cuts = [
            p.with_x(hull.min.x - MARGIN),
            p.with_x(hull.max.x + MARGIN),
            p.with_y(hull.max.y + MARGIN),
            opening,
        ];
        std::array::from_fn(|i| {
            let z = if i < 4 {
                hull.min.z - MARGIN
            } else {
                hull.max.z + MARGIN
            };
            cuts[i % 4].with_z(z)
        })
    }

    // Spend the whole tick even when the first bend lies a few centimetres
    // away. Otherwise a group can keep chasing a moving corner forever.
    fn travel(&self, mut from: Vec3, to: Vec3, mut step: f32) -> Vec3 {
        for _ in 0..3 {
            let via = self.waypoint(from, to);
            let delta = via - from;
            let length = delta.length();
            if length > step {
                return from + (delta / length) * step;
            }
            if via == to {
                return to;
            }
            step -= length;
            from = via;
        }
        from
    }

    /// A direct route costs one slab test per piece. Only when screened,
    /// look for the shortest clear route with one or two bends. Travel the
    /// first leg at a time, so a moving gap can open or close on the next tick.
    fn waypoint(&self, from: Vec3, to: Vec3) -> Vec3 {
        if self.clear(from, to) {
            return to;
        }
        let mut waypoint = from;
        let mut cost = f32::INFINITY;
        // Both bends use the same edges so a group cannot backtrack between
        // corners that would change every tick with its own position.
        let exits = self.edges(to);
        for a in exits {
            let entry = from.distance(a);
            if entry < 0.0001 || entry >= cost || !self.clear(from, a) {
                continue;
            }
            for b in std::iter::once(to).chain(exits) {
                let length = entry + a.distance(b) + b.distance(to);
                if length < cost && self.clear(a, b) && self.clear(b, to) {
                    waypoint = a;
                    cost = length;
                }
            }
        }
        waypoint
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod turns;

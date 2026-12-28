//! Low bearings on Silk Canal. The same stone bounds serve the mask,
//! the camera and the route mark. A high pass keeps its own bearing.
use super::{Journey, Pose, Roof};
use crate::flight::{
    Kind, RADIUS, Solid,
    journey::{BRIDGE, GATE, Place, QUAY_ENDS},
};
use glam::{Vec3, vec3};

const ROOM: f32 = RADIUS + 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    Bridge(Vec3),
    Pier(Vec3),
}

fn clearance(wall: Solid, from: Vec3, to: Vec3, room: f32) -> f32 {
    // A point inside the banking margin can still travel away from stone.
    let gap = (wall.min - from).max(from - wall.max);
    let margin = (gap.x.max(gap.z) - 0.001).clamp(RADIUS - 0.0001, room);
    wall.clearance(from, to, margin)
}

fn support(wall: Solid) -> bool {
    wall.kind == Kind::Pier && wall.min.z < 0. && wall.max.z > 0.
}

struct Lane<'a> {
    solids: &'a [Solid],
    height: f32,
}

impl Lane<'_> {
    fn obstructions(&self, from: Vec3, to: Vec3, room: f32) -> impl Iterator<Item = (Solid, f32)> {
        self.solids
            .iter()
            .copied()
            .filter(|wall| {
                matches!(wall.kind, Kind::Pier | Kind::Tower)
                    && wall.min.y == 0.
                    && self.height < wall.max.y
            })
            .filter_map(move |wall| {
                let reach = clearance(wall, from, to, room);
                (reach < 1.).then_some((wall, reach))
            })
    }

    fn first(&self, from: Vec3, to: Vec3, room: f32) -> Option<Solid> {
        self.obstructions(from, to, room)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(wall, _)| wall)
    }

    fn corner(&self, from: Vec3, to: Vec3, mut wall: Solid) -> Option<Turn> {
        // A pier and its adjoining tower form one side of the arch.
        // Turn outside the row of lamps and never aim into the seam.
        if wall.min.z < GATE.z && wall.max.z > GATE.z {
            for block in self.solids {
                if matches!(block.kind, Kind::Pier | Kind::Tower)
                    && block.min.z < GATE.z
                    && block.max.z > GATE.z
                    && block.min.x < wall.max.x + 2. * RADIUS
                    && block.max.x > wall.min.x - 2. * RADIUS
                {
                    wall.min = wall.min.min(block.min);
                    wall.max = wall.max.max(block.max);
                }
            }
            wall.max.z = wall.max.z.max(QUAY_ENDS[0]);
        }

        // Use fixed corners with room to bank. In a tight lamp row,
        // allow a smaller turn, always checking the mask still fits.
        for (x, z, room) in [(2.4, 1.1, ROOM), (0.9, 0.9, ROOM), (0.45, 0.45, RADIUS)] {
            let corners = [
                vec3(wall.min.x - x, BRIDGE.y, wall.min.z - z),
                vec3(wall.min.x - x, BRIDGE.y, wall.max.z + z),
                vec3(wall.max.x + x, BRIDGE.y, wall.min.z - z),
                vec3(wall.max.x + x, BRIDGE.y, wall.max.z + z),
            ];
            if let Some(point) = self.bend(from, to, wall, corners, room) {
                return Some(Turn::Pier(point));
            }
        }
        None
    }

    fn bend(
        &self,
        from: Vec3,
        to: Vec3,
        wall: Solid,
        corners: [Vec3; 4],
        room: f32,
    ) -> Option<Vec3> {
        let clear = |a, b| self.obstructions(a, b, room).next().is_none();
        let mut choice = None;
        let mut best = (u8::MAX, f32::INFINITY);
        for mark in corners {
            if !clear(from, mark) {
                continue;
            }
            // Prefer a clear bearing to the goal. A later bridge turn
            // can wait until the near obstruction is behind the player.
            let cost = if clear(mark, to) {
                (0, from.distance(mark))
            } else if clearance(wall, mark, to, room) == 1. {
                (1, from.distance(mark))
            } else {
                // Across the long face, neither end alone sees both sides.
                let length = corners
                    .into_iter()
                    .filter(|&end| clearance(wall, end, to, room) == 1. && clear(mark, end))
                    .map(|end| mark.distance(end) + end.distance(to))
                    .min_by(f32::total_cmp);
                let Some(length) = length else { continue };
                (2, from.distance(mark) + length)
            };
            if cost < best {
                choice = Some(mark);
                best = cost;
            }
        }
        choice
    }
}

pub fn turn(n: &Journey, p: Pose, to: Vec3) -> Option<Turn> {
    if n.progress.place != Place::Canal || to.y > 2. || matches!(n.waters.roof, Roof::Return(_)) {
        return None;
    }
    let lane = Lane {
        solids: &n.scenery.solids,
        height: p.feet.y,
    };
    let from = p.center();
    let wall = lane.first(from, to, ROOM)?;
    // A bridge route can skirt the banking margin of a side pier.
    // In that case check the actual bearing to the entry below.
    if !support(wall)
        && (clearance(wall, from, to, RADIUS) < 1.
            || !lane.first(from, to, RADIUS).is_some_and(support))
    {
        return lane.corner(from, to, wall);
    }

    // Turning the mask takes time. Test the bearing a short way into
    // an inward bank so a quick approach has room for a late Focus.
    if p.horizontal_speed() > 10. && p.feet.x * p.velocity.x < 0. {
        let ahead = from + p.velocity.with_y(0.) * 0.15;
        lane.obstructions(ahead, to, ROOM).next()?;
    }
    let entry = BRIDGE.with_z(p.feet.z.signum() * 3.8);
    // From either quay even the entrance can lie behind the near support.
    let mark = if let Some(near) = lane.first(from, entry, RADIUS + 0.65)
        && support(near)
        && p.feet.x.abs() > near.center().x.abs()
    {
        let outside = near.center().x.abs() + near.size().x * 0.5;
        entry.with_x(p.feet.x.signum() * (outside + 1.5))
    } else {
        entry
    };
    if let Some(near) = lane.first(from, mark, RADIUS)
        && !support(near)
    {
        return lane.corner(from, mark, near);
    }
    Some(Turn::Bridge(mark))
}

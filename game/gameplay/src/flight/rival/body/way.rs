//! The way from one place to another past whatever is solid.
//!
//! A step never picks a side of the one solid in front of it. It takes the
//! start of a whole way to the goal, and the shortest of a family of ways
//! whose every leg is clear. What is left of a way after a step along it is
//! in the same family again, so the way ahead only ever gets shorter. That
//! is what keeps the robe from standing still or going back and forth.
use super::{BODY, Court, RADIUS, Vec3, inside};
use glam::vec3;

/// Kept clear all round, so a step along a face never touches it.
const GAP: f32 = 0.01;
/// Corners and tops to pass lie this far beyond that.
const HAIR: f32 = 0.001;

/// One step toward a point, past whatever solid stands between.
pub(in super::super) fn reach(from: Vec3, goal: Vec3, limit: f32, court: &Court) -> Vec3 {
    let goal = floored(goal);
    let hit = court.solids.iter().any(|s| s.blocks(goal, BODY));
    if !hit && from.distance(goal) <= limit {
        return goal;
    }
    let map = Map::new(court);
    let (start, end) = (map.free(from), map.free(goal));
    let last = if hit { end } else { goal };
    let (mut at, mut left) = (from, limit);
    for next in [start].into_iter().chain(map.way(start, end)).chain([last]) {
        let gap = at.distance(next);
        if gap > left {
            return at.lerp(next, left / gap);
        }
        left -= gap;
        at = next;
    }
    at
}

/// Inside the court and not under its floor.
fn floored(p: Vec3) -> Vec3 {
    inside(p).with_y(p.y.max(0.))
}

/// A solid grown by the whole robe, so that a point can stand for it.
struct Block {
    low: Vec3,
    high: Vec3,
}

impl Block {
    fn holds(&self, p: Vec3) -> bool {
        p.cmpgt(self.low).all() && p.cmplt(self.high).all()
    }

    /// Straight above or below this, or in it.
    fn covers(&self, p: Vec3) -> bool {
        self.holds(p.with_y((self.low.y + self.high.y) * 0.5))
    }

    fn cuts(&self, a: Vec3, b: Vec3) -> bool {
        if a.max(b).cmple(self.low).any() || a.min(b).cmpge(self.high).any() {
            return false;
        }
        let way = b - a;
        let (mut enter, mut leave) = (0_f32, 1_f32);
        for axis in 0..3 {
            if way[axis].abs() > 1e-6 {
                let u = (self.low[axis] - a[axis]) / way[axis];
                let v = (self.high[axis] - a[axis]) / way[axis];
                enter = enter.max(u.min(v));
                leave = leave.min(u.max(v));
            }
        }
        enter < leave
    }

    /// Just past each side, on the level.
    fn sides(&self) -> [[f32; 2]; 2] {
        [0, 2].map(|axis| [self.low[axis] - HAIR, self.high[axis] + HAIR])
    }

    /// Just over it, and just under it.
    fn levels(&self) -> [f32; 2] {
        [self.high.y + HAIR, self.low.y - HAIR]
    }
}

struct Best {
    length: f32,
    way: [Vec3; 6],
}

struct Map(Vec<Block>);

impl Map {
    fn new(court: &Court) -> Self {
        let size = vec3(RADIUS + GAP, GAP, RADIUS + GAP);
        let grown = court.solids.iter().map(|s| Block {
            low: s.min - size - Vec3::Y * BODY,
            high: s.max + size,
        });
        Self(grown.collect())
    }

    fn sees(&self, a: Vec3, b: Vec3) -> bool {
        !self.0.iter().any(|s| s.cuts(a, b))
    }

    fn open(&self, p: Vec3) -> bool {
        p.y >= 0. && inside(p) == p && !self.0.iter().any(|s| s.holds(p))
    }

    /// The nearest place with room for the robe. In a seam between solids it
    /// takes a face of each, so a place too tight to fly through still has
    /// room right beside it.
    fn free(&self, p: Vec3) -> Vec3 {
        let p = floored(p);
        if self.open(p) {
            return p;
        }
        let (mut xs, mut ys, mut zs) = (vec![p.x], vec![p.y], vec![p.z]);
        for s in self.0.iter().filter(|s| s.holds(p)) {
            let [x, z] = s.sides();
            xs.extend(x);
            ys.extend(s.levels());
            zs.extend(z);
        }
        let zs = &zs;
        let level = |y: f32| {
            xs.iter()
                .flat_map(move |&x| zs.iter().map(move |&z| vec3(x, y, z)))
        };
        ys.iter()
            .flat_map(|&y| level(y))
            .filter(|&q| self.open(q))
            .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
            .unwrap_or_else(|| {
                let top = self.0.iter().fold(p.y, |y, s| y.max(s.levels()[0]));
                p.with_y(top)
            })
    }

    /// How low and how high a place can sink and rise on the spot.
    fn column(&self, p: Vec3) -> [f32; 2] {
        let over = self.0.iter().filter(|s| s.covers(p));
        over.fold([0., f32::MAX], |[floor, roof], s| {
            if s.high.y <= p.y {
                [floor.max(s.high.y), roof]
            } else {
                [floor, roof.min(s.low.y)]
            }
        })
    }

    /// A place, and straight out from under each roof over it.
    fn doors(&self, p: Vec3) -> Vec<Vec3> {
        let mut out = vec![p];
        for s in self.0.iter().filter(|s| s.covers(p) && s.low.y >= p.y) {
            let [xs, zs] = s.sides();
            let sides = xs.map(|x| p.with_x(x)).into_iter();
            let sides = sides.chain(zs.map(|z| p.with_z(z)));
            out.extend(sides.filter(|&q| self.open(q) && self.sees(p, q)));
        }
        out
    }

    /// The shortest clear way between two free places. From open ground to
    /// open ground there always is one, over the top of everything. From
    /// under a roof one side is always open.
    fn way(&self, a: Vec3, b: Vec3) -> [Vec3; 6] {
        let mut best = Best {
            length: f32::MAX,
            way: [b; 6],
        };
        if self.sees(a, b) {
            return best.way;
        }
        let there = self.doors(b);
        for p in self.doors(a) {
            for &q in &there {
                self.across(p, q, a.distance(p) + q.distance(b), b, &mut best);
            }
        }
        best.way
    }

    /// Straight there. Or up or down on the spot, across at one height and
    /// down or up at the other end. Or past one corner or two that lie level
    /// with either end.
    fn across(&self, p: Vec3, q: Vec3, ends: f32, b: Vec3, best: &mut Best) {
        let direct = ends + p.distance(q);
        if direct >= best.length {
            return;
        }
        if self.sees(p, q) {
            *best = Best {
                length: direct,
                way: [p, q, b, b, b, b],
            };
            return;
        }
        let own = [p.y, q.y];
        let (here, there) = (self.column(p), self.column(q));
        for y in own.into_iter().chain(self.0.iter().flat_map(Block::levels)) {
            let (s, t) = (p.with_y(y), q.with_y(y));
            let length = ends + p.distance(s) + s.distance(t) + t.distance(q);
            let clear = y >= here[0].max(there[0]) && y <= here[1].min(there[1]);
            if length < best.length && clear && self.sees(s, t) {
                *best = Best {
                    length,
                    way: [p, s, t, q, b, b],
                };
            }
        }
        for y in own {
            let (mut near, mut far) = (Vec::new(), Vec::new());
            for block in self.0.iter().filter(|k| k.low.y < y && y < k.high.y) {
                let [xs, zs] = block.sides();
                for c in xs.into_iter().flat_map(|x| zs.map(|z| vec3(x, y, z))) {
                    let (before, after) = (p.distance(c), c.distance(q));
                    let length = ends + before + after;
                    if length >= best.length || inside(c) != c {
                        continue;
                    }
                    let (out, on) = (self.sees(p, c), self.sees(c, q));
                    if out && on {
                        *best = Best {
                            length,
                            way: [p, c, q, b, b, b],
                        };
                    } else if out {
                        near.push((before, c));
                    } else if on {
                        far.push((after, c));
                    }
                }
            }
            for &(before, c) in &near {
                for &(after, d) in &far {
                    let length = ends + before + c.distance(d) + after;
                    if length < best.length && self.sees(c, d) {
                        *best = Best {
                            length,
                            way: [p, c, d, q, b, b],
                        };
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is left of the way, by the same reckoning that chooses it.
    fn left(map: &Map, from: Vec3, goal: Vec3) -> f32 {
        let (start, end) = (map.free(from), map.free(goal));
        let legs = [start].into_iter().chain(map.way(start, end));
        let (_, sum) = legs.chain([goal]).fold((from, 0.), |(at, sum), next| {
            (next, sum + at.distance(next))
        });
        sum
    }

    #[test]
    fn every_step_leaves_a_shorter_way() {
        let court = Court::default();
        let map = Map::new(&court);
        // Round the bridge, over a terrace, behind the Ox and past a tower.
        let places = [
            vec3(0., 0., -2.),
            vec3(7.1, 1., -3.6),
            vec3(-9., 2.4, -2.),
            vec3(4., 4.97, -2.),
            vec3(11., 0., -20.),
            vec3(20., 0.5, -5.),
            vec3(18.8, 7.4, -7.6),
            vec3(-20., 1.7, 12.),
            vec3(-15., 0., 18.),
            // In the seams, nearer to two solids than it would ever fly.
            vec3(5.952, 2.46, -2.),
            vec3(16.675, 0.3, 17.325),
        ];
        for from in places {
            for goal in places {
                let (mut at, mut last) = (from, left(&map, from, goal));
                while at != goal {
                    at = reach(at, goal, 0.5, &court);
                    let now = left(&map, at, goal);
                    let short = at == goal || now < last - 0.48;
                    assert!(short, "{last} to {now} at {at}, {from} to {goal}");
                    last = now;
                }
            }
        }
    }
}

//! Each district has the same world units, entrance heading and wet playing surface.
//! Soft details (cloth, birds, people) never change the hull of the moving mask.
use super::Place;
use crate::flight::layout::{
    self, AVIARY, Block, CANAL, Canal, GARDEN, Layout, SQUARE, STREET, WORLD, v,
};
use crate::flight::{BODY, CEILING, Court, Kind, Solid};
use glam::{Vec3, vec3};

// Places from the built layout files. The client draws from these too.
pub const SILL: Vec3 = v(AVIARY.place.sill);
pub const PERCH: Vec3 = v(AVIARY.place.perch);
pub const STRIPS: [Vec3; 2] = [v(AVIARY.place.strips[0]), v(AVIARY.place.strips[1])];
pub const GATE: Vec3 = v(WORLD.arch.gate);
pub const SIDE_GATE: Vec3 = v(AVIARY.place.side_gate);
/// The rigid frame of the dye merchant's upper awning. Its silk fringe
/// bends out of the way. The frame can carry a landing or shade a low skim.
pub const CANOPY: Solid = Solid {
    kind: Kind::Deck,
    min: v(STREET.canopy.min),
    max: v(STREET.canopy.max),
};
pub const TOY: Vec3 = v(STREET.place.toy);
pub const REPLAY: Vec3 = v(SQUARE.place.replay);
pub const DOUBLE_MARK: Vec3 = v(SQUARE.place.double);
pub const BRIDGE: Vec3 = v(CANAL.place.bridge);
/// Half the gap between the two brass-capped ends of the handrail.
pub const RAIL_END: f32 = CANAL.quay.rail_end;
pub const CORNER_LAMP: Vec3 = v(CANAL.quay.corner_lamp);
pub const QUAY_SPAN: f32 = CANAL.quay.span;
pub const QUAY_ENDS: [f32; 2] = CANAL.quay.ends;
pub const QUAY_LIGHTS: [f32; 6] = CANAL.quay.lights;

/// Shop centre and roof height at the eaves, shared with the canal drawing.
pub fn quay_shops(side: f32) -> impl Iterator<Item = (Vec3, f32)> {
    quay_shops_in(&CANAL, side)
}

fn quay_shops_in(l: &Canal, side: f32) -> impl Iterator<Item = (Vec3, f32)> + use<> {
    let (q, s) = (l.quay, l.shops);
    let middle = (f32::from(s.count) - 1.) * 0.5;
    (0..s.count).map(move |i| {
        let z = q.span * (i as f32 - middle);
        let high = s.eave + s.eave_swing * ((i as f32 + side) * s.eave_phase).cos();
        (vec3(side * s.x, 0., z), high)
    })
}

/// Every shop roof's top on both banks, as the canal court builds them.
pub fn quay_shops_tops(l: &Canal) -> impl Iterator<Item = f32> + '_ {
    let roof = l.shop_roof;
    [-1., 1.].into_iter().flat_map(move |side| {
        quay_shops_in(l, side).flat_map(move |(_, height)| {
            (0..roof.rows).map(move |row| height + roof.rise + row as f32 * roof.step_rise)
        })
    })
}

fn add(solids: &mut Vec<Solid>, kind: Kind, center: Vec3, size: Vec3) {
    solids.push(Solid {
        min: center - size * 0.5,
        max: center + size * 0.5,
        kind,
    });
}

fn block(solids: &mut Vec<Solid>, kind: Kind, b: &Block) {
    add(solids, kind, v(b.center), v(b.size));
}

/// A box mirrored to this side of the district's centre line.
fn mirror(solids: &mut Vec<Solid>, kind: Kind, b: &Block, side: f32) {
    let c = b.center;
    add(solids, kind, vec3(side * c[0], c[1], c[2]), v(b.size));
}

impl Place {
    /// This district's court from the built layout.
    pub fn court(self) -> Court {
        self.court_in(&layout::EMBEDDED)
    }
}

macro_rules! courts {
    ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
        impl Place {
            /// Each registry key names a builder taking only that district’s layout.
            pub fn court_in(self, l: &Layout) -> Court {
                match self { $(Self::$name => $file(&l.$file),)* }
            }
        }
    };
}
crate::districts!(courts);

use super::opera::court_in as opera;

fn square(l: &layout::Square) -> Court {
    let mut c = Court::square(l);
    c.solids
        .retain(|s| matches!(s.kind, Kind::Step | Kind::Terrace | Kind::Tower));
    c
}

// The flight solver and camera see the same gate openings.
fn arch(deck: &Block, pier: &Block) -> Vec<Solid> {
    let mut solids = Vec::new();
    block(&mut solids, Kind::Deck, deck);
    for side in [-1., 1.] {
        mirror(&mut solids, Kind::Pier, pier, side);
    }
    solids
}

fn aviary(a: &layout::Aviary) -> Court {
    let mut solids = arch(&a.solid.arch_deck, &a.mirrored.arch_pier);
    let s = &mut solids;

    block(s, Kind::Pier, &a.solid.post);
    block(s, Kind::Tower, &a.solid.bench);
    block(s, Kind::Tower, &a.solid.perch_block);
    block(s, Kind::Deck, &a.solid.side_lintel);
    let (posts, gate) = (&a.rail_posts, &a.side_gate_post);
    for side in [-1., 1.] {
        mirror(s, Kind::Tower, &a.mirrored.gallery, side);
        // The roof projects beyond the gallery wall on both sides.
        mirror(s, Kind::Deck, &a.mirrored.gallery_roof, side);
        mirror(s, Kind::Pier, &a.mirrored.rail, side);
        for j in 0..posts.count {
            // The north end has only a capped post. Keep its foot on
            // the same plane when the row is moved or scaled.
            let mut size = v(posts.size);
            let mut post = vec3(
                side * posts.x,
                posts.y,
                posts.first_z - j as f32 * posts.spacing,
            );
            if j + 1 == posts.count {
                let height = size.y * (1.548 / 6.2);
                post.y = (post.y - size.y * 0.5) + height * 0.5;
                size.y = height;
            }
            add(s, Kind::Pier, post, size);
        }
        let c = gate.center;
        add(
            s,
            Kind::Pier,
            vec3(c[0] + side * gate.offset, c[1], c[2]),
            v(gate.size),
        );
    }
    Court { solids }
}

fn street(l: &layout::Street) -> Court {
    let mut solids = arch(&l.solid.arch_deck, &l.mirrored.arch_pier);
    let s = &mut solids;
    let m = &l.mirrored;
    for side in [-1., 1.] {
        mirror(s, Kind::Tower, &m.shopfront, side);
        // Counters meet the street in front of the awnings. The paper
        // and hanging cloth remain soft and part as the flock passes.
        mirror(s, Kind::Pier, &m.counter, side);
        mirror(s, Kind::Deck, &m.shop_roof, side);
    }
    let c = &l.canopy;
    s.push(Solid {
        kind: Kind::Deck,
        min: v(c.min),
        max: v(c.max),
    });
    Court { solids }
}

fn garden(g: &layout::Garden) -> Court {
    let mut solids = arch(&g.solid.arch_deck, &g.mirrored.arch_pier);
    let s = &mut solids;

    block(s, Kind::Tower, &g.solid.pillar);
    for side in [-1., 1.] {
        mirror(s, Kind::Tower, &g.mirrored.screen_wall, side);
        mirror(s, Kind::Pier, &g.mirrored.gate_pier, side);
        for c in g.cloister.centers {
            add(
                s,
                Kind::Pier,
                vec3(side * c[0], c[1], c[2]),
                v(g.cloister.size),
            );
        }
    }
    Court { solids }
}

impl Place {
    /// Feet and heading on arrival, from the built layout.
    pub fn spawn(self, upstream: bool) -> (Vec3, f32) {
        match self {
            Self::Aviary => (v(AVIARY.place.spawn), 0.),
            Self::Opera => (v(layout::OPERA.place.spawn), 0.),
            Self::Street => (v(STREET.place.spawn), 0.),
            Self::Square => (v(SQUARE.place.journey_spawn), 0.),
            Self::Canal if upstream => (v(CANAL.place.upstream_spawn), std::f32::consts::PI),
            Self::Canal => (v(CANAL.place.spawn), 0.),
            Self::Garden => (v(GARDEN.place.spawn), 0.),
        }
    }
}

fn canal(l: &Canal) -> Court {
    let mut solids = arch(&l.solid.arch_deck, &l.mirrored.arch_pier);
    let s = &mut solids;
    let q = &l.quay;
    block(s, Kind::Deck, &l.solid.bridge_deck);
    for side in [-1., 1.] {
        mirror(s, Kind::Pier, &l.mirrored.bridge_pier, side);
        let rail = &l.bridge_rail;
        for end in [-1., 1.] {
            let width = rail.reach - q.rail_end;
            add(
                s,
                Kind::Pier,
                vec3(side * (q.rail_end + width * 0.5), rail.y, end * rail.z),
                vec3(width, rail.size[0], rail.size[1]),
            );
            let lamp = v(q.corner_lamp) * vec3(side, 1., end);
            add(
                s,
                Kind::Pier,
                lamp + Vec3::Y * l.corner_post.rise,
                v(l.corner_post.size),
            );
        }
        for z in q.ends {
            // The last pair is already inside the shopfront.
            for x in &q.lights[2..5] {
                add(
                    s,
                    Kind::Pier,
                    vec3(side * x, l.quay_post.y, z),
                    v(l.quay_post.size),
                );
            }
        }
        let (eave, roof) = (&l.shop_eave, &l.shop_roof);
        for (base, height) in quay_shops_in(l, side) {
            // Leave room to pass under the projecting eave. Each
            // rise up the pitched roof fits within a running step.
            add(
                s,
                Kind::Deck,
                vec3(side * eave.x, height + eave.rise, base.z),
                vec3(eave.size[0], eave.size[1], q.span),
            );
            for row in 0..roof.rows {
                let x = side * (roof.x + row as f32 * roof.step_x);
                let top = height + roof.rise + row as f32 * roof.step_rise;
                add(
                    s,
                    Kind::Tower,
                    vec3(x, top * 0.5, base.z),
                    vec3(roof.width, top, q.span),
                );
            }
        }
        mirror(s, Kind::Tower, &l.mirrored.gate_tower, side);
        let boats = &l.boats;
        for c in boats.centers {
            add(
                s,
                Kind::Pier,
                vec3(side * c[0], c[1], c[2] + side * boats.stagger),
                v(boats.size),
            );
        }
    }
    Court { solids }
}

/// Highest foot position that fits below the arch. The Square procession
/// leaves at street level, while the upstream bank is open to the sky.
pub fn gate_clearance(court: &Court, gate: Vec3) -> f32 {
    let open = if gate == GATE {
        WORLD.arch.open_clearance
    } else {
        CEILING
    };
    court
        .solids
        .iter()
        .find(|s| s.kind == Kind::Deck && s.over(gate, 0.))
        .map_or(open, |s| s.min.y - BODY)
}

pub(super) fn in_gate(court: &Court, p: Vec3, gate: Vec3, width: f32) -> bool {
    (p.x - gate.x).abs() <= width && p.z <= gate.z + 1.4 && p.y <= gate_clearance(court, gate)
}

pub fn cart(t: f32) -> Vec3 {
    // Keep a pass through the tear achievable from the first child's cue.
    vec3(3.65 * (0.86 * (t - 1.65)).sin(), 0., 5.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Flight, Input};
    use glam::Vec2;

    #[test]
    fn steps_stop_at_countertops_rails_and_masonry() {
        for (name, district, from, direction, reach) in [
            (
                "workshop balustrade",
                Place::Aviary,
                vec3(19., 0., 1.),
                Vec2::X,
                21.43,
            ),
            (
                "dye counter",
                Place::Street,
                vec3(-6., 0., -12.),
                Vec2::NEG_X,
                9.08,
            ),
            (
                "lotus column",
                Place::Garden,
                vec3(8.3, 0., -22.),
                Vec2::Y,
                24.55,
            ),
            (
                "quay lamp",
                Place::Canal,
                vec3(14.73, 0., -21.),
                Vec2::Y,
                23.92,
            ),
            (
                "bridge rail",
                Place::Canal,
                vec3(4., 4.1, 0.),
                Vec2::Y,
                1.53,
            ),
        ] {
            let mut game = Flight::at(from, 0., district.court());
            for _ in 0..120 {
                game.step(Input {
                    movement: direction,
                    ..Input::default()
                });
            }
            let p = game.pose.feet;
            let stop = if direction.x != 0. {
                p.x.abs()
            } else {
                p.z.abs()
            };
            assert!(
                (reach - 0.18..=reach + 0.02).contains(&stop),
                "{name} at {p:?}"
            );
        }
    }

    #[test]
    fn land_on_each_canal_eave_and_run_up_the_tiles() {
        let court = Place::Canal.court();
        for side in [-1., 1.] {
            for (base, h) in quay_shops(side) {
                let edge = vec3(side * 19.97, h + 0.17, base.z);
                let mut game = Flight::at(edge + Vec3::Y * 1.8, 0., court.clone());
                let landed = (0..100).any(|_| game.step(Input::default()).impact > 0.);
                assert!(
                    landed && game.pose.feet.distance(edge) < 0.001,
                    "missed eave at {edge:?}"
                );
                for _ in 0..72 {
                    let hit = game.step(Input {
                        movement: Vec2::X * side,
                        ..Input::default()
                    });
                    assert!(
                        game.grounded() && hit.wall.is_none(),
                        "caught at {:?}",
                        game.pose.feet
                    );
                }
                assert!(game.pose.feet.x.abs() > 23.5 && game.pose.feet.y > h + 0.9);
            }
        }
    }

    #[test]
    fn arches_and_rails_do_not_clip_the_two_flight_lines() {
        let court = Place::Canal.court();
        for side in [-1., 1.] {
            assert!(
                court
                    .solids
                    .iter()
                    .any(|s| s.blocks(vec3(side * CORNER_LAMP.x, 5.8, 1.53), BODY))
            );
            for (x, lift) in [(0., 39), (6., 62)] {
                let mut game = Flight::at(vec3(x * side, 0., 19.), 0., court.clone());
                for n in 0..210 {
                    let events = game.step(Input {
                        movement: Vec2::Y,
                        lift: f32::from(n < lift),
                        launch: n == 0,
                        held: true,
                        ..Input::default()
                    });
                    assert!(events.wall.is_none(), "{:?}", game.pose.feet);
                }
                assert!(game.pose.feet.z < -4.);
            }
        }
    }
}

//! Check a layout by building every court it gives. The raw numbers can all
//! be in range and still give an inverted box or a spawn inside a wall, so
//! the rule is checked on the result. The same function runs on a reload,
//! in the client's build script and, through `examples/layout_check.rs`,
//! in `bun run validate`.
use super::{Error, Layout, World, WorldBounds, v};
use crate::flight::{
    BODY,
    course::{Court, HOOP_RADIUS, RADIUS},
    journey::Place,
};
use glam::{Vec3, vec3};

/// The district file each court's numbers come from.
const PLACES: [(Place, &str); super::FILES.len() - 1] = {
    let mut entries = [(Place::Aviary, ""); super::FILES.len() - 1];
    let mut i = 0;
    while i < entries.len() {
        let Some(place) = Place::from_code((i + 1) as u8) else {
            panic!("missing district code")
        };
        entries[i] = (place, place.file());
        i += 1;
    }
    entries
};

type Found = (String, Error);
/// A ring or gate: file, key, centre, ring normal, index of its court.
type Gate = (&'static str, String, [f32; 3], Option<[f32; 3]>, usize);

fn fail(file: &str, key: &str, message: impl Into<String>) -> Found {
    (file.to_owned(), Error::at(0, Some(key), message))
}

/// `a < b`, false when either is NaN.
fn less(a: f32, b: f32) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Less)
}

/// `a <= b`, false when either is NaN.
fn at_most(a: f32, b: f32) -> bool {
    matches!(
        a.partial_cmp(&b),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
    )
}

fn inside(at: Vec3, b: &WorldBounds) -> bool {
    at.x.abs() <= b.half_width && at.z.abs() <= b.half_depth && (0.0..=b.ceiling).contains(&at.y)
}

/// Every problem found, in a fixed order: raw derived sizes, then each
/// court's boxes, spawns and gates.
///
/// Every comparison is written so that NaN or infinity fails it: the parser
/// refuses non-finite numbers, but the check does not rely on that.
pub fn problems(l: &Layout, world: &World) -> Vec<Found> {
    let b = &world.bounds;
    let mut out = Vec::new();
    let world_ok = [b.half_width, b.half_depth, b.ceiling]
        .iter()
        .all(|x| x.is_finite() && *x > 0.);
    if !world_ok {
        out.push(fail("world.toml", "bounds", "must be finite and positive"));
        return out;
    }
    // Derived sizes named by the key that sets them.
    let c = &l.street.canopy;
    if (0..3).any(|i| !less(c.min[i], c.max[i])) {
        out.push(fail(
            "street.toml",
            "canopy.min",
            "must lie below canopy.max on every axis",
        ));
    }
    let canal = &l.canal;
    if !less(canal.quay.rail_end, canal.bridge_rail.reach) {
        out.push(fail(
            "canal.toml",
            "bridge_rail.reach",
            "must reach beyond quay.rail_end",
        ));
    }
    if crate::flight::journey::quay_shops_tops(canal).any(|top| !(less(0., top) && top.is_finite()))
    {
        out.push(fail(
            "canal.toml",
            "shop_roof.rise",
            "leaves a shop roof with no height",
        ));
    }
    // Places the rules derive rather than read whole.
    let span = canal.quay.span;
    for (key, [x, y], bay) in [
        (
            "place.balcony",
            canal.place.balcony,
            canal.place.balcony_bay,
        ),
        ("place.lower", canal.place.lower, canal.place.lower_bay),
    ] {
        if !inside(vec3(x, y, bay * span), b) {
            out.push(fail("canal.toml", key, "lies outside the world bounds"));
        }
    }
    if !inside(v(canal.quay.corner_lamp), b) {
        out.push(fail(
            "canal.toml",
            "quay.corner_lamp",
            "lies outside the world bounds",
        ));
    }
    // Each built court: every box has size, reaches into the world's
    // footprint and stays above the floor. Boundary walls may straddle the
    // edge and the opera flies sit above the ceiling for the camera, so a
    // box need not lie wholly inside the flight volume.
    let mut courts = vec![("square.toml", "free flight", Court::square(&l.square))];
    courts.extend(PLACES.map(|(p, f)| (f, "journey", p.court_in(l))));
    for (file, run, court) in &courts {
        for (i, s) in court.solids.iter().enumerate() {
            let key = format!("court.{i}");
            if !(s.min.is_finite() && s.max.is_finite()) {
                let m = format!("the {run} court's {:?} box is not finite", s.kind);
                out.push(fail(file, &key, m));
            } else if (0..3).any(|a| !less(s.min[a], s.max[a])) {
                let m = format!(
                    "the {run} court's {:?} box has no size on some axis",
                    s.kind
                );
                out.push(fail(file, &key, m));
            } else if s.max.x <= -b.half_width
                || s.min.x >= b.half_width
                || s.max.z <= -b.half_depth
                || s.min.z >= b.half_depth
                || s.min.y < 0.
            {
                let m = format!(
                    "the {run} court's {:?} box lies outside the world bounds",
                    s.kind
                );
                out.push(fail(file, &key, m));
            }
        }
    }
    // No spawn inside a solid.
    let spawns = [
        ("square.toml", "place.spawn", l.square.place.spawn, 0),
        (
            "square.toml",
            "place.journey_spawn",
            l.square.place.journey_spawn,
            3,
        ),
        ("aviary.toml", "place.spawn", l.aviary.place.spawn, 1),
        ("street.toml", "place.spawn", l.street.place.spawn, 2),
        ("garden.toml", "place.spawn", l.garden.place.spawn, 4),
        ("canal.toml", "place.spawn", canal.place.spawn, 5),
        (
            "canal.toml",
            "place.upstream_spawn",
            canal.place.upstream_spawn,
            5,
        ),
        ("opera.toml", "place.spawn", l.opera.place.spawn, 6),
    ];
    for (file, key, at, court) in spawns {
        if !inside(v(at), b) {
            out.push(fail(file, key, "lies outside the world bounds"));
        } else if courts[court].2.solids.iter().any(|s| s.blocks(v(at), BODY)) {
            out.push(fail(file, key, "stands inside a solid"));
        }
    }
    // Rings and gates the mask flies through: inside the world, under the
    // ceiling with room for the mask, and clear of every solid of their
    // court. A ring must also be clear along its axis for a hoop's radius
    // on both sides, so no wall stands just in front of or behind it.
    let reach = b.ceiling - RADIUS;
    let mut gates: Vec<Gate> = Vec::new();
    for (name, ring) in l.square.ring.all_named() {
        let key = format!("ring.{name}.center");
        gates.push(("square.toml", key, ring.center, Some(ring.normal), 0));
    }
    for (i, g) in l.street.lantern.gates.iter().enumerate() {
        gates.push(("street.toml", format!("lantern.gates.{i}"), *g, None, 2));
    }
    for (i, g) in canal.lantern.gates.iter().enumerate() {
        gates.push(("canal.toml", format!("lantern.gates.{i}"), *g, None, 5));
    }
    for (i, g) in l.opera.race.gates.iter().enumerate() {
        gates.push(("opera.toml", format!("race.gates.{i}"), *g, None, 6));
    }
    for (file, key, at, normal, court) in gates {
        let p = v(at);
        let solids = &courts[court].2.solids;
        let blocked =
            |from: Vec3, to: Vec3| solids.iter().any(|s| s.clearance(from, to, RADIUS) < 1.);
        if !inside(p, b) {
            out.push(fail(file, &key, "lies outside the world bounds"));
        } else if !at_most(at[1], reach) {
            out.push(fail(file, &key, "cannot be reached under the ceiling"));
        } else if solids
            .iter()
            .any(|s| s.over(p, RADIUS) && p.y > s.min.y - RADIUS && p.y < s.max.y + RADIUS)
        {
            out.push(fail(file, &key, "lies inside a solid"));
        } else if let Some(n) = normal {
            let axis = v(n).normalize_or_zero() * HOOP_RADIUS;
            if !less(0., axis.length()) {
                let normal = key.replace(".center", ".normal");
                out.push(fail(file, &normal, "must point somewhere"));
            } else if blocked(p, p + axis) || blocked(p, p - axis) {
                out.push(fail(file, &key, "is blocked by a solid along its axis"));
            }
        }
    }
    out
}

impl Layout {
    /// Build every court and check it. Returns the first problem with the
    /// file and key it comes from.
    pub fn check(&self, world: &World) -> Result<(), Found> {
        match problems(self, world).into_iter().next() {
            Some(found) => Err(found),
            None => Ok(()),
        }
    }
}

/// One line per problem, for test failure messages.
#[cfg(test)]
pub(super) fn describe(found: &[Found]) -> Vec<String> {
    found
        .iter()
        .map(|(file, e)| format!("{file}: {e}"))
        .collect()
}

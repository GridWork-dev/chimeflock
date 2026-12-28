//! The reload guard. Every number a reload accepts is edited alone, in
//! every layout file: up and down by a quarter metre and halved, quartered
//! and doubled (a count by one either way, halved and doubled), each edit
//! the layout check allows applied and restarted. Each box an edit changes,
//! in any district's court, must be redrawn truthfully by the set the
//! window re-bakes from the run's layout. Seven checks, each with a plant
//! in the tests that fails through it alone:
//!
//! 1. **Box**: the edit changes at least one box.
//! 2. **Piece**: the drawing names a piece for each changed box.
//! 3. **Count**: the piece keeps its vertex count.
//! 4. **Rule**: every vertex lands where the fitting rule puts it, so no
//!    part stays behind.
//! 5. **Shape**, independent of the rule: every triangle that had area
//!    keeps area and its winding, each axis of the piece maps strictly
//!    increasingly, and every normal has unit length and points the way
//!    its triangle faces.
//! 6. **Rest**: nothing outside the changed pieces moves, in any set.
//! 7. **Attach**: anything on, against or inside a changed box as built,
//!    or by a part drawn for it, that is not named for it lands where the
//!    fitting rule puts it: static scenery, what is drawn every frame and
//!    rules points (see `attach`).
//!
//! Coverage is not a drawing check and is never switched off: every
//! accepted number must pass at least one edit, and one that sizes a box or
//! sets a count must pass an edit that grows it and one that shrinks it,
//! unless [`ONE_WAY`] names it with the reason.
//!
//! Decoration the drawing parents to a box but bakes in the city, which is
//! never re-baked (the edge posts on a terrace), counts as part of the
//! piece, matched by the box as built.
//!
//! A box added by a count is checked against the last box of its run as
//! built. Boxes pair by kind and rank; a kind whose count changed is two
//! mirrored runs, paired by run, as the drawing pairs them.
use super::{
    BUILT_LAYOUT, Session,
    attach::{self, Cloud, NEAR, REACH},
    toml,
};
use crate::flight::{court, districts, mesh::Mesh};
use cf_gameplay::flight::{Court, Solid, journey::Place, layout, layout::Layout};
use glam::Vec3;
use std::{cell::OnceCell, ops::Range, sync::OnceLock};

/// How far a vertex may land from where the rule puts it, in metres. The
/// smallest edit is 0.25 m, so a part left behind misses by far more.
const EPS: f32 = 2e-3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Check {
    Box,
    Piece,
    Count,
    Rule,
    Shape,
    Rest,
    Attach,
    /// Not a drawing check and never switched off: the edits must reach
    /// the number at all, and a size or count both ways.
    Cover,
}

impl Check {
    pub const ALL: [Self; 7] = [
        Self::Box,
        Self::Piece,
        Self::Count,
        Self::Rule,
        Self::Shape,
        Self::Rest,
        Self::Attach,
    ];
}

/// How an edit changed the boxes of the courts.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Change {
    any: bool,
    grew: bool,
    shrank: bool,
}

/// A failed check and why.
pub(super) type Failure = (Check, String);

/// Size and count numbers the layout's own limits let move only one way,
/// each with the reason. Every other number that sizes a box must pass an
/// edit that grows it and one that shrinks it.
pub(super) const ONE_WAY: [(&str, &str); 7] = [
    // A box grows about its centre, so a box standing on the floor that
    // grows taller alone dips below it and the layout check refuses it.
    // Each height is still edited smaller, and each box moved up and down.
    ("square.toml", "mirrored.pier.size[1]"),
    ("square.toml", "mirrored.tower.size[1]"),
    ("opera.toml", "mirrored.proscenium.size[1]"),
    ("opera.toml", "columns.size[1]"),
    ("garden.toml", "mirrored.gate_pier.size[1]"),
    ("aviary.toml", "mirrored.rail.size[1]"),
    ("aviary.toml", "rail_posts.size[1]"),
];

/// Bakes one set from a layout: its mesh and each court solid's piece.
pub(super) type Draw = dyn Fn(Option<Place>, &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) + Sync;

/// Whether a reload accepts a number: the file and the leaf.
pub(super) type Live<'a> = dyn Fn(&str, &str) -> bool + Sync + 'a;

/// A set as baked from one layout.
struct Baked {
    court: Court,
    mesh: Mesh,
    pieces: Vec<Vec<Range<usize>>>,
}

/// The city mesh and each part it bakes for a box as built.
type City = (Mesh, Vec<(Solid, Range<usize>)>);

pub(super) struct Guard<'a> {
    draw: &'a Draw,
    /// The check switched off, for the isolation table.
    pub skip: Option<Check>,
    /// Numbers excused from being seen both larger and smaller.
    pub one_way: &'a [(&'a str, &'a str)],
    /// Things that may stay put beside a changed box ([`NEIGHBOURS`]).
    pub neighbours: &'a [(&'a str, &'a str, &'a str)],
    /// What is drawn every frame, sampled at the same poses: `None` for
    /// the real draw ([`attach::frame`]), whose samples are shared.
    pub frame: Option<&'a attach::Frame>,
    /// The layout files the rules points are read from, in
    /// [`layout::FILES`] order: [`BUILT_LAYOUT`] for the real guard.
    pub points_from: [(&'a str, &'a str); super::layout::FILES.len()],
    /// Each set's court as built, and its drawing, baked when first read.
    courts: Vec<Court>,
    built: Vec<OnceCell<Baked>>,
    city: &'static City,
    /// Each set's static vertices named for no solid, as built.
    scenery: Vec<OnceCell<Cloud>>,
    /// Each set's rules points.
    points: Vec<OnceCell<Cloud>>,
    /// Each set's per-frame samples under `frame`, when it is not the real
    /// draw.
    moving: Vec<OnceCell<Cloud>>,
}

/// Things beside a box that stay put when it changes, and why that is
/// truthful: (file, the box's table, the source's label). The test that
/// empties this list sees each of them named.
pub(super) const NEIGHBOURS: [(&str, &str, &str); 4] = [
    // Every box stands on or over the floor: the faces the renderer
    // draws as ground, lying level (`attach::floor_like`): the city's
    // paving, the Opera's flooded floor, and the still water of the garden
    // pool and the canal. Every box a reload may change stands on its set's
    // declared ground, unbroken (a test checks both), so a box that moves,
    // grows or shrinks slides over it and bares that floor, never a hole or
    // another floor. Nothing drawn every frame counts as floor.
    ("square.toml", "*", "floor"),
    ("opera.toml", "*", "floor"),
    ("garden.toml", "*", "floor"),
    ("aviary.toml", "*", "floor"),
];

/// The table in the layout file that builds solid `i` of a set's court.
pub(super) fn solid_name(place: Option<Place>, court: &Court, i: usize) -> String {
    use cf_gameplay::flight::Kind;
    let s = court.solids[i];
    if place == Some(Place::Opera) {
        const HALL: [&str; 32] = [
            "solid.back_wall",
            "solid.front_wall",
            "solid.balcony",
            "solid.flies",
            "solid.door_step",
            "mirrored.side_wall",
            "mirrored.low_gallery",
            "mirrored.high_gallery",
            "mirrored.proscenium",
            "columns",
            "columns",
            "columns",
            "columns",
            "columns",
            "sister_seat",
            "mirrored.side_wall",
            "mirrored.low_gallery",
            "mirrored.high_gallery",
            "mirrored.proscenium",
            "columns",
            "columns",
            "columns",
            "columns",
            "columns",
            "sister_seat",
            "solid.prompter_case",
            "solid.case_lid",
            "case_posts",
            "case_posts",
            "case_posts",
            "case_posts",
            "stand_rail",
        ];
        return HALL
            .get(i)
            .map_or_else(|| format!("solid {i}"), |n| (*n).to_owned());
    }
    if place == Some(Place::Street) {
        let name = match i {
            0 => "solid.arch_deck",
            1 | 2 => "mirrored.arch_pier",
            3 | 6 => "mirrored.shopfront",
            4 | 7 => "mirrored.counter",
            5 | 8 => "mirrored.shop_roof",
            9 => "canopy",
            _ => return format!("solid {i}"),
        };
        return name.to_owned();
    }
    if place == Some(Place::Aviary) {
        let name = match i {
            0 => "solid.arch_deck",
            1 | 2 => "mirrored.arch_pier",
            3 => "solid.post",
            4 => "solid.bench",
            5 => "solid.perch_block",
            6 => "solid.side_lintel",
            _ => match (i - 7) % 9 {
                0 => "mirrored.gallery",
                1 => "mirrored.gallery_roof",
                2 => "mirrored.rail",
                3..=7 => "rail_posts",
                _ => "side_gate_post",
            },
        };
        return name.to_owned();
    }
    if place == Some(Place::Canal) {
        let name = match i {
            0 => "solid.arch_deck",
            1 | 2 => "mirrored.arch_pier",
            3 => "solid.bridge_deck",
            _ => {
                let at = (i - 4) % 47;
                match at {
                    0 => "mirrored.bridge_pier",
                    1 | 3 => "bridge_rail",
                    2 | 4 => "corner_post",
                    5..=10 => "quay_post",
                    11..=42 if (at - 11).is_multiple_of(4) => "shop_eave",
                    11..=42 => "shop_roof",
                    43 => "mirrored.gate_tower",
                    44..=46 => "boats",
                    _ => return format!("solid {i}"),
                }
            }
        };
        return name.to_owned();
    }
    if place == Some(Place::Garden) {
        let name = match i {
            0 => "solid.arch_deck",
            1 | 2 => "mirrored.arch_pier",
            3 => "solid.pillar",
            4 | 10 => "mirrored.screen_wall",
            5 | 11 => "mirrored.gate_pier",
            6..=9 | 12..=15 => "cloister",
            _ => return format!("solid {i}"),
        };
        return name.to_owned();
    }
    if matches!(place, None | Some(Place::Square)) {
        return match s.kind {
            Kind::Deck => "deck",
            Kind::Pier => "mirrored.pier",
            Kind::Tower => "mirrored.tower",
            Kind::Terrace => "mirrored.terrace",
            Kind::Step => "steps",
            Kind::Ox => "ox_body",
        }
        .to_owned();
    }
    format!("solid {i}")
}

fn same_box(a: &Solid, b: &Solid) -> bool {
    a.kind == b.kind && a.min == b.min && a.max == b.max
}

/// For each solid of `now`, its partner in `was`: same kind and rank, or,
/// when the kind's count changed, same run and place in the run. `None`
/// for a box beyond its run as built.
fn pairs(was: &Court, now: &Court) -> Vec<Option<usize>> {
    now.solids
        .iter()
        .enumerate()
        .map(|(j, s)| {
            let alike: Vec<usize> = (0..was.solids.len())
                .filter(|&i| was.solids[i].kind == s.kind)
                .collect();
            let n = now.solids.iter().filter(|t| t.kind == s.kind).count();
            let rank = now.solids[..j].iter().filter(|t| t.kind == s.kind).count();
            let w = alike.len();
            if n == w {
                return alike.get(rank).copied();
            }
            if n.is_multiple_of(2) && w.is_multiple_of(2) {
                let (run, at) = (rank / (n / 2), rank % (n / 2));
                return (at < w / 2).then(|| alike[run * (w / 2) + at]);
            }
            alike.get(rank).copied()
        })
        .collect()
}

/// The box as built a new box `j` is drawn from: the last of its run.
fn reference(was: &Court, now: &Court, j: usize) -> Option<usize> {
    let s = now.solids[j];
    let alike: Vec<usize> = (0..was.solids.len())
        .filter(|&i| was.solids[i].kind == s.kind)
        .collect();
    let n = now.solids.iter().filter(|t| t.kind == s.kind).count();
    let rank = now.solids[..j].iter().filter(|t| t.kind == s.kind).count();
    let w = alike.len();
    if w == 0 {
        return None;
    }
    if n.is_multiple_of(2) && w.is_multiple_of(2) {
        return Some(alike[(rank / (n / 2)) * (w / 2) + w / 2 - 1]);
    }
    alike.last().copied()
}

/// One axis of the fitting rule, written independently of the drawing.
/// Each end keeps a margin of `min(e/4, e'/3)`: a point outside the box as
/// built keeps its distance from the nearer face, one in the outer quarter
/// keeps its place in the margin scaled to it, and the middle half fills
/// the rest.
fn fitted(v: f32, from: (f32, f32), to: (f32, f32)) -> f32 {
    let ((a, b), (c, d)) = (from, to);
    let (e, e2) = (b - a, d - c);
    let q = e / 4.;
    let m = q.min(e2 / 3.);
    if v <= a {
        c - (a - v)
    } else if v >= b {
        d + (v - b)
    } else if v - a <= q {
        c + (v - a) * m / q
    } else if b - v <= q {
        d - (b - v) * m / q
    } else {
        c + m + (v - a - q) * (e2 - 2. * m) / (e - 2. * q)
    }
}

fn bounds(points: &[Vec3]) -> (Vec3, Vec3) {
    points.iter().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(lo, hi), &p| (lo.min(p), hi.max(p)),
    )
}

fn positions(m: &Mesh, range: Range<usize>) -> Vec<Vec3> {
    m.vertices[range]
        .iter()
        .map(|v| Vec3::from(v.position))
        .collect()
}

/// A piece's vertices and normals: its range in the set, then the parts
/// the city bakes for `stands_for`, the box as built it is drawn from.
fn piece(set: &Baked, index: usize, stands_for: &Solid, city: &City) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut at = Vec::new();
    let mut normals = Vec::new();
    let mut take = |m: &Mesh, r: Range<usize>| {
        for v in &m.vertices[r] {
            at.push(Vec3::from(v.position));
            normals.push(Vec3::from(v.normal));
        }
    };
    for r in set.pieces.get(index).into_iter().flatten() {
        take(&set.mesh, r.clone());
    }
    for (stands_on, range) in &city.1 {
        if same_box(stands_on, stands_for) {
            take(&city.0, range.clone());
        }
    }
    (at, normals)
}

/// Every vertex of a set outside the given pieces, in order.
fn rest(set: &Baked, skip: &[usize]) -> Vec<Vec3> {
    let mut cut: Vec<Range<usize>> = skip
        .iter()
        .filter_map(|&i| set.pieces.get(i))
        .flatten()
        .cloned()
        .collect();
    cut.sort_by_key(|r| r.start);
    let mut out = Vec::new();
    let mut at = 0;
    for r in cut {
        out.extend(positions(&set.mesh, at..r.start));
        at = r.end;
    }
    out.extend(positions(&set.mesh, at..set.mesh.vertices.len()));
    out
}

/// Check 5 on one piece: area, winding, increasing axes, and unit normals
/// that point the way the triangle faces.
fn shape(before: &[Vec3], after: &[Vec3], normals: &[Vec3]) -> Result<(), String> {
    for (i, (a, b)) in before
        .chunks_exact(3)
        .zip(after.chunks_exact(3))
        .enumerate()
    {
        let was = (a[1] - a[0]).cross(a[2] - a[0]);
        let now = (b[1] - b[0]).cross(b[2] - b[0]);
        if was.length() < 1e-9 {
            continue;
        }
        if now.length() <= was.length() * 1e-4 {
            return Err(format!("triangle {i} loses its area"));
        }
        if now.dot(was) <= 0. {
            return Err(format!("triangle {i} turns over"));
        }
    }
    for k in 0..3 {
        let mut map: Vec<(f32, f32)> = before
            .iter()
            .zip(after)
            .map(|(a, b)| (a[k], b[k]))
            .collect();
        map.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
        for w in map.windows(2) {
            let ((a0, b0), (a1, b1)) = (w[0], w[1]);
            if a1 - a0 > 1e-5 && b1 <= b0 {
                return Err(format!("axis {k} does not increase at {a0} to {a1}"));
            }
            if a1 - a0 <= 1e-5 && (b1 - b0).abs() > EPS {
                return Err(format!("axis {k} splits one place at {a0}"));
            }
        }
    }
    if let Some(n) = normals.iter().find(|n| (n.length() - 1.).abs() > 1e-3) {
        return Err(format!("a normal has length {}", n.length()));
    }
    // A triangle with no area has no direction to agree with.
    for (i, (b, n)) in after
        .chunks_exact(3)
        .zip(normals.chunks_exact(3))
        .enumerate()
    {
        let facing = (b[1] - b[0]).cross(b[2] - b[0]).normalize_or_zero();
        if facing != Vec3::ZERO && n.iter().any(|n| n.dot(facing) < 0.999) {
            return Err(format!(
                "triangle {i} has a normal that points away from its face"
            ));
        }
    }
    Ok(())
}

impl<'a> Guard<'a> {
    pub fn new(draw: &'a Draw, skip: Option<Check>) -> Self {
        static CITY: OnceLock<City> = OnceLock::new();
        let sets = districts::SETS.len();
        Self {
            draw,
            skip,
            one_way: &ONE_WAY,
            neighbours: &NEIGHBOURS,
            frame: None,
            points_from: BUILT_LAYOUT,
            courts: districts::SETS
                .iter()
                .map(|&p| districts::court_of(p, &layout::EMBEDDED))
                .collect(),
            built: (0..sets).map(|_| OnceCell::new()).collect(),
            city: CITY.get_or_init(court::build_parts),
            scenery: (0..sets).map(|_| OnceCell::new()).collect(),
            points: (0..sets).map(|_| OnceCell::new()).collect(),
            moving: (0..sets).map(|_| OnceCell::new()).collect(),
        }
    }

    /// Set `k` as built, baked the first time it is read.
    fn built(&self, k: usize) -> &Baked {
        self.built[k].get_or_init(|| Self::bake(self.draw, districts::SETS[k], &layout::EMBEDDED))
    }

    fn scenery(&self, k: usize) -> &Cloud {
        self.scenery[k].get_or_init(|| {
            let b = self.built(k);
            let named: Vec<Range<usize>> = b.pieces.iter().flatten().cloned().collect();
            attach::unnamed(&b.mesh, &named, "scenery")
        })
    }

    fn points(&self, k: usize) -> &Cloud {
        self.points[k].get_or_init(|| attach::points(districts::SETS[k], &self.points_from))
    }

    fn moving(&self, k: usize) -> &Cloud {
        match self.frame {
            None => attach::moving(k),
            Some(draw) => self.moving[k].get_or_init(|| attach::sample(districts::SETS[k], draw)),
        }
    }

    /// Check 7 on one changed box: what sits on, against or inside it as
    /// built, or near a part drawn for it, and is not named for it, must
    /// land where the fitting rule puts it. Scenery and moving parts stay
    /// where they were drawn; rules points stay where the file puts them.
    fn attached(
        &self,
        k: usize,
        built: &Baked,
        i: usize,
        now: &Solid,
        name: &str,
    ) -> Result<(), Failure> {
        let place = districts::SETS[k];
        let was = built.court.solids[i];
        let table = solid_name(place, &built.court, i);
        let file = attach::file(place);
        // The piece as built: its parts in the set and in the city.
        let mut parts = vec![(was.min, was.max)];
        let mut drawn = Cloud::default();
        let l = drawn.label("drawn");
        let mut add = |m: &Mesh, r: Range<usize>| {
            if !r.is_empty() {
                parts.push(bounds(&positions(m, r.clone())));
                drawn.add_triangles(m, r, l, false);
            }
        };
        for r in built.pieces.get(i).into_iter().flatten() {
            add(&built.mesh, r.clone());
        }
        for (stands_on, r) in &self.city.1 {
            if same_box(stands_on, &was) {
                add(&self.city.0, r.clone());
            }
        }
        // Within `margin` of the box or of a vertex drawn for it.
        let near = |q: Vec3, margin: f32| {
            (q.cmpge(was.min - margin).all() && q.cmple(was.max + margin).all())
                || drawn.any(q - margin, q + margin)
        };
        let mut stays: Option<String> = None;
        let mut look = |q: Vec3, label: &str, margin: f32| {
            if stays.is_some() || !near(q, margin) {
                return;
            }
            let e = Vec3::from_array(std::array::from_fn(|a| {
                fitted(q[a], (was.min[a], was.max[a]), (now.min[a], now.max[a]))
            }));
            let excused = self
                .neighbours
                .iter()
                .any(|&(f, t, l)| f == file && (t == "*" || t == table) && l == label);
            if (e - q).abs().max_element() >= EPS && !excused {
                stays = Some(format!("{label} at {q} stays behind on {name} ({table})"));
            }
        };
        for &(lo, hi) in &parts {
            let (a, b) = (lo - NEAR, hi + NEAR);
            self.scenery(k).within(a, b, |q, l| look(q, l, NEAR));
            attach::city().within(a, b, |q, l| look(q, l, NEAR));
            self.moving(k).within(a, b, |q, l| look(q, l, NEAR));
            let (c, d) = (lo - REACH, hi + REACH);
            self.points(k).within(c, d, |q, l| look(q, l, REACH));
        }
        match stays {
            Some(why) => self.fail(Check::Attach, why),
            None => Ok(()),
        }
    }

    fn bake(draw: &Draw, place: Option<Place>, l: &Layout) -> Baked {
        let (mesh, pieces) = draw(place, l);
        Baked {
            court: districts::court_of(place, l),
            mesh,
            pieces,
        }
    }

    /// Fail with `check` unless it is the one switched off.
    fn fail(&self, check: Check, why: String) -> Result<(), Failure> {
        if self.skip == Some(check) {
            Ok(())
        } else {
            Err((check, why))
        }
    }

    /// Checks 2 to 6 on one set. Returns how its boxes changed.
    fn set(&self, k: usize, edited: &Layout) -> Result<Change, Failure> {
        let place = districts::SETS[k];
        // A set is baked from its own court alone (`districts::bake_pieces`),
        // so a set whose court did not change draws as built.
        let court = districts::court_of(place, edited);
        let was = &self.courts[k];
        if court.solids.len() == was.solids.len()
            && court
                .solids
                .iter()
                .zip(&was.solids)
                .all(|(a, b)| same_box(a, b))
        {
            return Ok(Change::default());
        }
        let built = self.built(k);
        let now = Self::bake(self.draw, place, edited);
        let paired = pairs(&built.court, &now.court);
        let changed: Vec<usize> = (0..now.court.solids.len())
            .filter(|&j| {
                paired[j].is_none_or(|i| !same_box(&built.court.solids[i], &now.court.solids[j]))
            })
            .collect();
        let mut old_cut: Vec<usize> = (0..built.court.solids.len())
            .filter(|i| !paired.contains(&Some(*i)))
            .collect();
        let (was_n, now_n) = (built.court.solids.len(), now.court.solids.len());
        let mut change = Change {
            any: !changed.is_empty() || !old_cut.is_empty(),
            grew: now_n > was_n,
            shrank: now_n < was_n,
        };
        for &j in &changed {
            let s = now.court.solids[j];
            if let Some(i) = paired[j] {
                let d = s.size() - built.court.solids[i].size();
                // Above the rounding of a box that only moved.
                change.grew |= d.max_element() > 1e-4;
                change.shrank |= d.min_element() < -1e-4;
            }
            let name = format!("{place:?} {:?} {j}", s.kind);
            if now
                .pieces
                .get(j)
                .is_none_or(|r| r.iter().all(|r| r.is_empty()))
            {
                self.fail(Check::Piece, format!("draws no piece for {name}"))?;
            }
            let Some(i) = paired[j].or_else(|| reference(&built.court, &now.court, j)) else {
                self.fail(Check::Piece, format!("no box as built for {name}"))?;
                continue;
            };
            if paired[j].is_some() {
                old_cut.push(i);
            }
            let was = built.court.solids[i];
            let (before, _) = piece(built, i, &was, self.city);
            let (drawn, normals) = piece(&now, j, &was, self.city);
            if before.len() != drawn.len() {
                self.fail(
                    Check::Count,
                    format!("{name} has {} vertices, not {}", drawn.len(), before.len()),
                )?;
            }
            let stays = before.iter().zip(&drawn).position(|(a, b)| {
                (0..3).any(|k| {
                    (fitted(a[k], (was.min[k], was.max[k]), (s.min[k], s.max[k])) - b[k]).abs()
                        >= EPS
                })
            });
            if let Some(v) = stays {
                self.fail(Check::Rule, format!("vertex {v} of {name} stays behind"))?;
            }
            if let Err(why) = shape(&before, &drawn, &normals) {
                self.fail(Check::Shape, format!("{name}: {why}"))?;
            }
            // A new box has no place as built for anything to rest on.
            if paired[j].is_some() {
                self.attached(k, built, i, &s, &name)?;
            }
        }
        if rest(built, &old_cut) != rest(&now, &changed) {
            self.fail(
                Check::Rest,
                format!("{place:?} moves something outside the changed pieces"),
            )?;
        }
        Ok(change)
    }

    /// The verdict on one edited layout set, given in [`layout::FILES`]
    /// order, under the rule `live`: how its boxes changed, or `None` when
    /// the reload refuses it.
    pub fn verdict(
        &self,
        sources: &[(&str, &str); super::layout::FILES.len()],
        live: &dyn Fn(&str, &str) -> bool,
    ) -> Result<Option<Change>, Failure> {
        let mut s = Session::default();
        s.restart();
        if s.apply_layout_under(sources, live).is_err() {
            return Ok(None);
        }
        s.reset();
        let mut all = Change::default();
        for k in 0..districts::SETS.len() {
            let c = self.set(k, &s.game.layout)?;
            all.any |= c.any;
            all.grew |= c.grew;
            all.shrank |= c.shrank;
        }
        if !all.any {
            self.fail(Check::Box, "changes no box".into())?;
        }
        Ok(Some(all))
    }

    /// Every numeric leaf the rule `live` accepts, in every layout file,
    /// whose drawing does not follow it, with the first failed check.
    pub fn unfollowed(&self, live: &Live<'_>) -> Vec<(String, Failure)> {
        judge(&self.scan(live), self.one_way)
    }

    /// Edit every numeric leaf the rule `live` accepts and record what
    /// each edit showed. [`judge`] turns the record into failures. A long
    /// scan is shared among threads, each with a guard of its own; a short
    /// one runs here and keeps this guard's samples.
    pub fn scan(&self, live: &Live<'_>) -> Vec<Scanned> {
        let mut work = Vec::new();
        let mut out = Vec::new();
        for (file, text) in BUILT_LAYOUT {
            let Ok(doc) = toml::parse(text) else {
                out.push(Scanned {
                    file,
                    leaf: "(file)".into(),
                    failed: Some((Check::Box, "does not parse".into())),
                    ..Scanned::default()
                });
                continue;
            };
            for entry in &doc.entries {
                for i in 0..numbers(&entry.value) {
                    let leaf = if matches!(entry.value, toml::Value::List(_)) {
                        format!("{}[{i}]", entry.key)
                    } else {
                        entry.key.clone()
                    };
                    if live(file, &leaf) {
                        work.push((file, text, entry.line, i, leaf));
                    }
                }
            }
        }
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        if work.len() < 16 || threads < 2 {
            out.extend(work.into_iter().map(|w| self.scan_one(w, live)));
            return out;
        }
        let (draw, skip, one_way, neighbours) =
            (self.draw, self.skip, self.one_way, self.neighbours);
        let (frame, points_from) = (self.frame, self.points_from);
        std::thread::scope(|scope| {
            let handles: Vec<_> = work
                .chunks(work.len().div_ceil(threads))
                .map(|chunk| {
                    scope.spawn(move || {
                        let mut guard = Guard::new(draw, skip);
                        guard.one_way = one_way;
                        guard.neighbours = neighbours;
                        guard.frame = frame;
                        guard.points_from = points_from;
                        chunk
                            .iter()
                            .map(|w| guard.scan_one(w.clone(), live))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            for h in handles {
                match h.join() {
                    Ok(done) => out.extend(done),
                    Err(panic) => std::panic::resume_unwind(panic),
                }
            }
        });
        out
    }

    /// Every edit to one number: what it showed, up to the first failure.
    fn scan_one(
        &self,
        (file, text, line, i, leaf): (&'static str, &'static str, usize, usize, String),
        live: &Live<'_>,
    ) -> Scanned {
        let mut seen = Scanned {
            file,
            leaf,
            ..Scanned::default()
        };
        for edit in EDITS {
            let Some(text) = nudge_at(text, line, i, edit) else {
                continue;
            };
            let mut sources = BUILT_LAYOUT;
            for pair in &mut sources {
                if pair.0 == file {
                    pair.1 = &text;
                }
            }
            match self.verdict(&sources, live) {
                Ok(Some(c)) => {
                    seen.applied += 1;
                    seen.grew |= c.grew;
                    seen.shrank |= c.shrank;
                }
                Ok(None) => {}
                Err(why) => {
                    seen.failed = Some(why);
                    break;
                }
            }
        }
        seen
    }
}

/// What the edits to one number showed.
#[derive(Clone, Debug, Default)]
pub(super) struct Scanned {
    file: &'static str,
    leaf: String,
    failed: Option<Failure>,
    applied: usize,
    grew: bool,
    shrank: bool,
}

/// The failures in a scan, with coverage judged against `one_way`: every
/// number must pass an edit, and one that sizes a box or sets a count must
/// be seen both larger and smaller unless `one_way` names it.
pub(super) fn judge(scanned: &[Scanned], one_way: &[(&str, &str)]) -> Vec<(String, Failure)> {
    let mut out = Vec::new();
    for s in scanned {
        let mut failed = s.failed.clone();
        if failed.is_none() && s.applied == 0 {
            failed = Some((Check::Cover, "no edit passes the layout check".into()));
        }
        let excused = one_way.contains(&(s.file, s.leaf.as_str()));
        if failed.is_none() && (s.grew != s.shrank) && !excused {
            let seen = if s.grew { "grows" } else { "shrinks" };
            failed = Some((
                Check::Cover,
                format!("only {seen}: no edit the other way passes the layout check"),
            ));
        }
        if let Some(why) = failed {
            out.push((format!("{} {}", s.file, s.leaf), why));
        }
    }
    out
}

/// Each number of a value, flattened.
fn numbers(value: &toml::Value) -> usize {
    match value {
        toml::Value::Number { .. } => 1,
        toml::Value::List(items) => items.iter().map(numbers).sum(),
        toml::Value::Text(_) => 0,
    }
}

/// An edit to one number.
#[derive(Clone, Copy, Debug)]
pub(super) enum Edit {
    Add(f64),
    Times(f64),
}

/// Up and down a quarter metre (a count by one), halved, quartered and
/// doubled.
const EDITS: [Edit; 5] = [
    Edit::Add(0.25),
    Edit::Add(-0.25),
    Edit::Times(0.5),
    Edit::Times(0.25),
    Edit::Times(2.),
];

impl Edit {
    /// The edited number as written, or `None` when it would not change.
    fn apply(self, number: &str) -> Option<String> {
        if !number.contains(['.', 'e', 'E']) {
            let n: i64 = number.parse().ok()?;
            let moved = match self {
                Self::Add(by) => n + by.signum() as i64,
                Self::Times(by) => ((n as f64 * by).floor() as i64).max(1),
            };
            return (moved != n).then(|| moved.to_string());
        }
        let x: f64 = number.parse().ok()?;
        let moved = match self {
            Self::Add(by) => x + by,
            Self::Times(by) => x * by,
        };
        (moved != x).then(|| format!("{moved:?}"))
    }
}

/// `text` with the `index`-th number of the value on line `line` (1-based)
/// edited, following the value across lines while its brackets are open.
/// `None` when that number would not change or is not there.
pub(super) fn nudge_at(text: &str, line: usize, index: usize, edit: Edit) -> Option<String> {
    let start: usize = text
        .split_inclusive('\n')
        .take(line - 1)
        .map(str::len)
        .sum();
    let mut i = start + text[start..].find('=')? + 1;
    let bytes = text.as_bytes();
    let (mut depth, mut seen) = (0, 0);
    while i < text.len() {
        match bytes[i] {
            b'#' => {
                i = text[i..].find('\n').map_or(text.len(), |n| i + n);
                continue;
            }
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return None;
                }
            }
            b'\n' if depth == 0 => return None,
            c if c.is_ascii_digit() || c == b'-' || c == b'+' => {
                let end = text[i..]
                    .find(|c: char| {
                        !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'))
                    })
                    .map_or(text.len(), |n| i + n);
                if seen == index {
                    let moved = edit.apply(&text[i..end])?;
                    return Some(format!("{}{moved}{}", &text[..i], &text[end..]));
                }
                seen += 1;
                if depth == 0 {
                    return None;
                }
                i = end;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

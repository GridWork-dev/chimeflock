//! The reload guard against the real rule, and against plants: keys and
//! drawings that do not follow, each caught by its own check.
use super::{
    BUILT_LAYOUT, attach,
    attach::{Cloud, Frame},
    follows_a_restart,
    guard::{Check, Draw, Edit, Guard, NEIGHBOURS, ONE_WAY, Scanned, judge, nudge_at, solid_name},
    reloads_some_of,
};
use crate::flight::{districts, mesh::Mesh};
use cf_gameplay::flight::{
    Flight, Kind, Solid,
    journey::{Journey, Place},
    layout,
    layout::Layout,
};
use glam::Vec3;
use std::{ops::Range, sync::OnceLock};

fn real(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    districts::bake_pieces(place, l)
}

/// One scan of every accepted number under the real drawing, shared by
/// the tests that judge it.
fn scanned() -> &'static [Scanned] {
    static SCAN: OnceLock<Vec<Scanned>> = OnceLock::new();
    SCAN.get_or_init(|| Guard::new(&real, None).scan(&follows_a_restart))
}

// Every number a reload accepts must redraw each box it changes, in every
// district, at the next restart, under every edit the layout check allows.
#[test]
fn every_reloadable_key_redraws_its_boxes() {
    assert_eq!(judge(scanned(), &ONE_WAY), Vec::new());
}

// Real keys a wrong rule might accept, caught by the real drawing:
// - the kite is a compiled place, so it changes no box;
// - the Ox's body box changes, but the court-drawn sets draw no piece for
//   it, since its own model draws it;
// - the canal's bridge deck has the hanging score under it, drawn every
//   frame, which stays behind;
// - a terrace's height moves its piece while the city's edge posts on it
//   stay behind;
// - the street's counters have no piece, since one arcade is drawn over
//   the shopfront, counter and shop roof;
// - the street's canopy carries the chime wire tied to both shop roofs;
// - the aviary's bench has the pattern paper, drawn every frame once
//   earned, on its table.
#[test]
fn the_guard_catches_real_keys_whose_piece_does_not_follow() {
    let extra = [
        ("square.toml", "place.kite[1]"),
        ("square.toml", "ox_body.lift"),
        ("canal.toml", "solid.bridge_deck.center[1]"),
        ("square.toml", "mirrored.terrace.center[1]"),
        ("street.toml", "mirrored.counter.center[0]"),
        ("street.toml", "canopy.min[0]"),
        ("aviary.toml", "solid.bench.center[0]"),
    ];
    let found =
        Guard::new(&real, None).unfollowed(&|file: &str, key: &str| extra.contains(&(file, key)));
    let got: Vec<(&str, Check)> = found.iter().map(|(k, (c, _))| (k.as_str(), *c)).collect();
    assert_eq!(
        got,
        [
            ("square.toml place.kite[1]", Check::Box),
            ("square.toml mirrored.terrace.center[1]", Check::Rule),
            ("square.toml ox_body.lift", Check::Piece),
            ("aviary.toml solid.bench.center[0]", Check::Attach),
            ("street.toml mirrored.counter.center[0]", Check::Piece),
            ("street.toml canopy.min[0]", Check::Attach),
            ("canal.toml solid.bridge_deck.center[1]", Check::Attach),
        ],
        "{found:#?}"
    );
}

/// The free square's first pier whose box differs from the one as built:
/// its index, the box as built and the box now.
fn moved_pier(place: Option<Place>, l: &Layout) -> Option<(usize, Solid, Solid)> {
    if place.is_some() {
        return None;
    }
    let (was, now) = (
        districts::court_of(None, &layout::EMBEDDED),
        districts::court_of(None, l),
    );
    (0..now.solids.len()).find_map(|j| {
        let (a, b) = (was.solids[j], now.solids[j]);
        (b.kind == Kind::Pier && (a.min != b.min || a.max != b.max)).then_some((j, a, b))
    })
}

/// Plant for check 3: a moved pier loses its last triangle.
fn drops_a_triangle(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, mut pieces) = real(place, l);
    if let Some((j, _, _)) = moved_pier(place, l) {
        let end = pieces[j][0].end;
        m.vertices.drain(end - 3..end);
        for r in pieces[j..].iter_mut().flatten() {
            r.end -= 3;
            if r.start >= end {
                r.start -= 3;
            }
        }
    }
    (m, pieces)
}

/// Plant for check 4: a moved pier stretched evenly onto its box, a sound
/// map but not the fitting rule, so its trim leaves its faces.
fn stretches_evenly(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, pieces) = real(place, l);
    if let Some((j, was, now)) = moved_pier(place, l) {
        let (built, built_pieces) = real(place, &layout::EMBEDDED);
        let scale = now.size() / was.size();
        for (v, b) in m.vertices[pieces[j][0].clone()]
            .iter_mut()
            .zip(&built.vertices[built_pieces[j][0].clone()])
        {
            v.position = (now.min + (Vec3::from(b.position) - was.min) * scale).to_array();
        }
        // Normals from the winding, as the mesh draws them.
        for tri in m.vertices[pieces[j][0].clone()].chunks_exact_mut(3) {
            let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(tri[i].position));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            if n != Vec3::ZERO {
                for v in tri {
                    v.normal = n.to_array();
                }
            }
        }
    }
    (m, pieces)
}

/// Plant for check 5: a moved pier's normals lose their unit length.
fn stretches_normals(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, pieces) = real(place, l);
    if let Some((j, _, _)) = moved_pier(place, l) {
        for v in &mut m.vertices[pieces[j][0].clone()] {
            v.normal = (Vec3::from(v.normal) * 2.).to_array();
        }
    }
    (m, pieces)
}

/// Plant for check 5 alone through the direction of normals: a moved
/// pier's normals stay unit length but point into its faces.
fn reverses_normals(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, pieces) = real(place, l);
    if let Some((j, _, _)) = moved_pier(place, l) {
        for v in &mut m.vertices[pieces[j][0].clone()] {
            v.normal = (-Vec3::from(v.normal)).to_array();
        }
    }
    (m, pieces)
}

/// Plant for check 6: moving a pier also lifts a corner of the deck.
fn lifts_the_deck(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, pieces) = real(place, l);
    if moved_pier(place, l).is_some() {
        m.vertices[pieces[0][0].start].position[1] += 0.1;
    }
    (m, pieces)
}

/// Plant for Piece: the free square's piers are not drawn at all, as built
/// or after an edit, so nothing stays behind and only the missing piece
/// shows.
fn forgets_the_piers(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, mut pieces) = real(place, l);
    if place.is_none() {
        let court = districts::court_of(None, l);
        for j in (0..court.solids.len()).rev() {
            if court.solids[j].kind != Kind::Pier {
                continue;
            }
            for r in std::mem::take(&mut pieces[j]).into_iter().rev() {
                m.vertices.drain(r.clone());
                for later in pieces.iter_mut().flatten() {
                    if later.start >= r.end {
                        *later = later.start - r.len()..later.end - r.len();
                    }
                }
            }
        }
    }
    (m, pieces)
}

/// A plant: the check it must fail alone, the key it edits, the drawing,
/// what is drawn every frame (`None` for the real draw), the layout files
/// the rules points are read from, and the source its failure names.
struct Plant<'a> {
    check: Check,
    key: (&'a str, &'a str),
    draw: &'a Draw,
    frame: Option<&'a Frame>,
    points: [(&'a str, &'a str); super::layout::FILES.len()],
    names: &'a str,
}

/// The west pier as built, in the free square's set.
fn west_pier() -> Solid {
    districts::court_of(None, &layout::EMBEDDED).solids[1]
}

/// A point just beyond the west pier's south face, at `gap` metres, in
/// the outer quarter of its width, where widening the pier moves it.
fn beside_pier(gap: f32) -> Vec3 {
    let p = west_pier();
    Vec3::new(p.max.x - 0.1, 2., p.max.z + gap)
}

/// The first tower as built in the Square's own court, the district the
/// journey's per-frame cast is drawn in (the piers are free flight's).
fn square_tower() -> Solid {
    let court = districts::court_of(Some(Place::Square), &layout::EMBEDDED);
    let tower = court.solids.iter().find(|s| s.kind == Kind::Tower);
    tower.copied().unwrap_or(Solid {
        kind: Kind::Tower,
        min: Vec3::NAN,
        max: Vec3::NAN,
    })
}

/// Plant for Attach through scenery: a lamp bracket drawn against the
/// pier's face but named for no solid, so it stays put.
fn bracket_beside_the_pier(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, pieces) = real(place, l);
    if place.is_none() {
        m.block(beside_pier(0.08), Vec3::splat(0.12), 0xffffff, 0.);
    }
    (m, pieces)
}

/// Plant for Attach through what is drawn every frame: the real frame,
/// and in the Square a lantern hung against the first tower's face, so
/// it is seen only at the sampled poses.
fn lantern_by_the_tower(m: &mut Mesh, n: &Journey, g: &Flight) {
    attach::frame(m, n, g);
    if n.progress.place == Place::Square {
        let t = square_tower();
        m.block(
            Vec3::new(t.max.x - 0.1, 2., t.max.z + 0.08),
            Vec3::splat(0.12),
            0xffffff,
            0.,
        );
    }
}

/// The layout files with the Bell Ox's post moved to just beside the
/// west pier, within reach of its face: a rules point read by the real
/// points reader.
fn ox_by_the_pier() -> String {
    let at = beside_pier(1.);
    let square = BUILT_LAYOUT[1].1;
    let text = square.replacen(
        "ox = [11.2, 0.0, -15.8]",
        &format!("ox = [{:?}, {:?}, {:?}]", at.x, at.y, at.z),
        1,
    );
    assert_ne!(text, square);
    text
}

// Each check has a plant that fails through it alone, and Shape has a second
// for the direction of normals. With every check on, every plant fails by
// its own check. Switching one check off lets exactly its plants through.
// Attach's three plants each enter through the source they name: the set's
// drawing, the per-frame draw at the sampled poses, and the layout text the
// rules points are read from.
#[test]
fn each_guard_check_has_a_plant_only_it_catches() {
    const PIER: (&str, &str) = ("square.toml", "mirrored.pier.size[0]");
    const TOWER: (&str, &str) = ("square.toml", "mirrored.tower.size[0]");
    assert!(square_tower().min.is_finite());
    let ox = ox_by_the_pier();
    let mut moved = BUILT_LAYOUT;
    moved[1].1 = &ox;
    let plant = |check, key, draw: &'static Draw| Plant {
        check,
        key,
        draw,
        frame: None,
        points: BUILT_LAYOUT,
        names: "",
    };
    let plants = [
        plant(Check::Box, ("square.toml", "place.kite[1]"), &real),
        plant(Check::Piece, PIER, &forgets_the_piers),
        plant(Check::Count, PIER, &drops_a_triangle),
        plant(Check::Rule, PIER, &stretches_evenly),
        plant(Check::Shape, PIER, &stretches_normals),
        Plant {
            names: "points away",
            ..plant(Check::Shape, PIER, &reverses_normals)
        },
        plant(Check::Rest, PIER, &lifts_the_deck),
        Plant {
            names: "scenery at",
            ..plant(Check::Attach, PIER, &bracket_beside_the_pier)
        },
        Plant {
            frame: Some(&lantern_by_the_tower),
            names: "moving at",
            ..plant(Check::Attach, TOWER, &real)
        },
        Plant {
            points: moved,
            names: "place.ox at",
            ..plant(Check::Attach, PIER, &real)
        },
    ];
    let mut table = Vec::new();
    let mut expected = Vec::new();
    let mut guards: Vec<Guard> = plants
        .iter()
        .map(|p| {
            let mut guard = Guard::new(p.draw, None);
            guard.frame = p.frame;
            guard.points_from = p.points;
            guard
        })
        .collect();
    for skip in [None].into_iter().chain(Check::ALL.map(Some)) {
        let mut row = format!("{:<6}", skip.map_or("none".into(), |c| format!("{c:?}")));
        let mut want = row.clone();
        for (p, guard) in plants.iter().zip(&mut guards) {
            guard.skip = skip;
            let found = guard.unfollowed(&|file: &str, leaf: &str| (file, leaf) == p.key);
            if skip.is_none() {
                assert_eq!(
                    found.len(),
                    1,
                    "plant {:?} {:?}: {found:#?}",
                    p.check,
                    p.names
                );
                assert_eq!(found[0].1.0, p.check, "{found:#?}");
                assert!(found[0].1.1.contains(p.names), "{found:#?}");
            }
            row += if found.is_empty() { " pass" } else { " fail" };
            want += if skip == Some(p.check) {
                " pass"
            } else {
                " fail"
            };
        }
        table.push(row);
        expected.push(want);
    }
    assert_eq!(table, expected, "\n{}", table.join("\n"));
}

// A point of the floor never hides another source's point at the same
// place: a post standing on a floor's corner is still seen as itself.
#[test]
fn a_floor_sample_does_not_hide_a_post_standing_on_it() {
    let mut m = Mesh::default();
    m.material = crate::flight::ink::Material::Paving;
    m.tri(Vec3::ZERO, Vec3::Z * 2., Vec3::X * 2., 0xffffff, 0.);
    m.material = crate::flight::ink::Material::Timber;
    m.tri(Vec3::ZERO, Vec3::Y, Vec3::X * 0.05, 0xffffff, 0.);
    let mut cloud = Cloud::default();
    let l = cloud.label("scenery");
    cloud.add_triangles(&m, 0..3, l, true);
    cloud.add_triangles(&m, 3..6, l, true);
    let mut seen = Vec::new();
    cloud.within(Vec3::splat(-0.005), Vec3::splat(0.005), |_, l| {
        seen.push(l.to_owned());
    });
    seen.sort();
    assert_eq!(seen, ["floor", "scenery"]);
}

// Floor is what the renderer draws as ground, lying level at street level,
// whichever way it is wound: open paving and still water are floor; the
// same face drawn as art (a runner, decal, board or dais), a tilted or
// raised ground face, a pier's own plinth and a sliver are not.
#[test]
fn floor_is_level_ground_as_the_renderer_draws_it() {
    use crate::flight::ink::Material;
    let one = |material, draw: &dyn Fn(&mut Mesh)| {
        let mut m = Mesh::default();
        m.material = material;
        draw(&mut m);
        attach::floor_like(m.vertices.get(0..3).unwrap_or(&[]))
    };
    let at = Vec3::new(-40., 0., -40.);
    let (x, z) = (Vec3::X * 30., Vec3::Z * 30.);
    assert!(one(Material::Paving, &|m| m.tri(
        at,
        at + z,
        at + x,
        0x808080,
        0.
    )));
    assert!(one(Material::Water, &|m| m.tri(
        at,
        at + x,
        at + z,
        0x2667a4,
        0.
    )));
    assert!(!one(Material::Timber, &|m| m.tri(
        at,
        at + z,
        at + x,
        0x808080,
        0.15
    )));
    assert!(!one(Material::Paving, &|m| m.tri(
        at,
        at + z,
        at + x + Vec3::Y * 10.,
        0x808080,
        0.
    )));
    let basin = at + Vec3::Y * 0.4;
    assert!(!one(Material::Water, &|m| m.tri(
        basin,
        basin + z,
        basin + x,
        0x2667a4,
        0.
    )));
    // A sliver: real ground vertices whose corners all but line up, so the
    // face has no area to lie level with.
    let mut m = Mesh::default();
    m.material = Material::Paving;
    m.tri(at, at + z, at + x, 0x808080, 0.);
    let mut sliver = m.vertices.clone();
    let corners = [Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Z * 1e-8];
    for (v, p) in sliver.iter_mut().zip(corners) {
        v.position = p.to_array();
    }
    assert!(!attach::floor_like(&sliver));
    let pier = west_pier();
    assert!(!one(Material::Timber, &|m| m.block(
        pier.min.with_y(0.05),
        Vec3::splat(0.1),
        0x808080,
        0.15
    )));
}

// The canal's still water is floor whichever way its two quads are wound:
// the east quad, mirrored from the west, faces down, and the renderer
// shades ground from either side.
#[test]
fn the_canal_water_is_floor_both_ways() {
    let (m, _) = districts::bake_pieces(Some(Place::Canal), &layout::EMBEDDED);
    let water: Vec<&[cf_runtime::mesh::Vertex]> = m
        .vertices
        .chunks_exact(3)
        .filter(|t| t[0].color[3] == crate::flight::ink::Material::Water as u8)
        .collect();
    assert_eq!(water.len(), 4);
    assert!(water.iter().all(|t| attach::floor_like(t)));
    let down = water.iter().filter(|t| {
        let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(t[i].position));
        (p[1] - p[0]).cross(p[2] - p[0]).y < 0.
    });
    assert_eq!(down.count(), 2);
}

/// The ground each set's reloadable boxes stand on: its own floor, or the
/// city's ground under it.
const GROUND: [(usize, Ground); 7] = [
    (0, Ground::City),
    (1, Ground::City),
    (2, Ground::City),
    (3, Ground::City),
    (4, Ground::City),
    (5, Ground::Own),
    (6, Ground::Own),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ground {
    /// The set's own floor: the Opera's hall floor, the canal's water.
    Own,
    /// The city's ground, one mesh for every district.
    City,
}

/// Places under a box a reload may change, as built, whose visible floor
/// is not the ground [`GROUND`] declares for its set: no floor at all, or
/// another floor showing through, where moving or shrinking the box would
/// bare something the floor's entry in [`NEIGHBOURS`] would excuse. The
/// visible floor at a place is the highest [`attach::floor_like`] triangle
/// over it in the set's static drawing or the city's (`city`: its mesh and
/// the parts it bakes for boxes).
fn floor_gaps(draw: &Draw, city: (Mesh, Vec<(Solid, Range<usize>)>)) -> Vec<String> {
    floor_gaps_under(&GROUND, draw, city)
}

/// [`floor_gaps`] with the ground each set declares given as `grounds`.
fn floor_gaps_under(
    grounds: &[(usize, Ground)],
    draw: &Draw,
    city: (Mesh, Vec<(Solid, Range<usize>)>),
) -> Vec<String> {
    let (city, parts) = city;
    let floor = |m: &Mesh, named: &[Range<usize>], ground| {
        let mut out = Vec::new();
        for (t, tri) in m.vertices.chunks_exact(3).enumerate() {
            if named.iter().any(|r| r.contains(&(t * 3))) {
                continue;
            }
            let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(tri[i].position));
            if attach::floor_like(tri) {
                out.push((p, ground));
            }
        }
        out
    };
    let named: Vec<Range<usize>> = parts.into_iter().map(|(_, r)| r).collect();
    let city_floor = floor(&city, &named, Ground::City);
    // Whether (x, z) lies on the triangle seen from above.
    let under = |x: f32, z: f32, t: &[Vec3; 3]| {
        let side = |a: Vec3, b: Vec3| (b.x - a.x) * (z - a.z) - (b.z - a.z) * (x - a.x);
        let d = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
        d.iter().all(|&d| d >= -1e-4) || d.iter().all(|&d| d <= 1e-4)
    };
    let height = |t: &[Vec3; 3]| t[0].y + t[1].y + t[2].y;
    let mut gaps = Vec::new();
    for &(k, ground) in grounds {
        let place = districts::SETS[k];
        let court = districts::court_of(place, &layout::EMBEDDED);
        let (m, pieces) = draw(place, &layout::EMBEDDED);
        let named: Vec<Range<usize>> = pieces.into_iter().flatten().collect();
        let mut all = floor(&m, &named, Ground::Own);
        all.extend(city_floor.iter().copied());
        for (i, s) in court.solids.iter().enumerate() {
            let table = solid_name(place, &court, i);
            if !reloads_some_of(attach::file(place), &table) {
                continue;
            }
            let near: Vec<_> = all
                .iter()
                .filter(|(t, _)| {
                    let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
                    lo.x <= s.max.x && hi.x >= s.min.x && lo.z <= s.max.z && hi.z >= s.min.z
                })
                .collect();
            let n = |e: f32| ((e / 0.2).ceil() as usize).max(1);
            let (nx, nz) = (n(s.max.x - s.min.x), n(s.max.z - s.min.z));
            'grid: for a in 0..=nx {
                for b in 0..=nz {
                    let x = s.min.x + (s.max.x - s.min.x) * a as f32 / nx as f32;
                    let z = s.min.z + (s.max.z - s.min.z) * b as f32 / nz as f32;
                    let top = near
                        .iter()
                        .filter(|(t, _)| under(x, z, t))
                        .max_by(|p, q| height(&p.0).total_cmp(&height(&q.0)));
                    let seen = top.map(|(_, g)| *g);
                    if seen != Some(ground) {
                        gaps.push(format!("{place:?} {table} at ({x}, {z}) shows {seen:?}"));
                        break 'grid;
                    }
                }
            }
        }
    }
    gaps
}

/// Collapses to a point every floor triangle over the west pier's centre,
/// keeping the vertex count.
fn cut_under_the_pier(m: &mut Mesh) {
    let c = (west_pier().min + west_pier().max) * 0.5;
    for tri in m.vertices.chunks_exact_mut(3) {
        let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(tri[i].position));
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        let over = lo.x <= c.x && hi.x >= c.x && lo.z <= c.z && hi.z >= c.z;
        if over && attach::floor_like(tri) {
            for v in tri {
                v.position = p[0].to_array();
            }
        }
    }
}

/// Failing example for a district's own floor: the Opera drawn without
/// it, so the city's ground shows under every column.
fn forgets_the_hall_floor(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (mut m, pieces) = real(place, l);
    if place == Some(Place::Opera) {
        let named: Vec<Range<usize>> = pieces.iter().flatten().cloned().collect();
        for (t, tri) in m.vertices.chunks_exact_mut(3).enumerate() {
            let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(tri[i].position));
            if !named.iter().any(|r| r.contains(&(t * 3))) && attach::floor_like(tri) {
                for v in tri {
                    v.position = p[0].to_array();
                }
            }
        }
    }
    (m, pieces)
}

// The floor's entries in the neighbours list hold because every box a
// reload may change stands on its set's own visible floor, unbroken, so a
// box that moves or shrinks bares that floor, never a hole or another
// floor. A hole under a pier is named, and so is the Opera without its own
// floor, where the city's ground would show instead.
#[test]
fn the_floor_runs_unbroken_under_every_reloadable_box() {
    use crate::flight::court::build_parts;
    assert_eq!(floor_gaps(&real, build_parts()), Vec::<String>::new());
    let (mut city, parts) = build_parts();
    cut_under_the_pier(&mut city);
    let gaps = floor_gaps(&real, (city, parts));
    assert!(
        gaps.iter()
            .any(|g| g.starts_with("None mirrored.pier") && g.ends_with("None")),
        "{gaps:?}"
    );
    let gaps = floor_gaps(&forgets_the_hall_floor, build_parts());
    assert!(
        gaps.iter()
            .any(|g| g.starts_with("Some(Opera) columns") && g.ends_with("Some(City)")),
        "{gaps:?}"
    );
    // Declaring the city's ground for the canal names each of its four
    // reloadable rails, west and east at both ends, where the water shows.
    let mut grounds = GROUND;
    for g in &mut grounds {
        if g.0 == districts::index(Some(Place::Canal)) {
            g.1 = Ground::City;
        }
    }
    let gaps = floor_gaps_under(&grounds, &real, build_parts());
    assert_eq!(gaps.len(), 4, "{gaps:?}");
    assert!(
        gaps.iter()
            .all(|g| g.starts_with("Some(Canal) bridge_rail") && g.ends_with("Some(Own)")),
        "{gaps:?}"
    );
}

// What the canal draws every frame is sampled in full: its timed lantern
// run (whose lanterns hang only during a run, at every gate), the wind
// carp's lamp gates, downstream on the tour and upstream in the reels, and
// the lotus favour, which the scene draws outside the district's cast.
#[test]
fn the_canal_samples_its_timed_run_carp_and_lotus() {
    use cf_gameplay::flight::journey::{Journey, Progress, WindCarp, lotus};
    let cloud = attach::moving(districts::index(Some(Place::Canal)));
    let near = |p: Vec3, r: f32| {
        let mut n = 0;
        cloud.within(p - r, p + r, |_, _| n += 1);
        n
    };
    for g in layout::EMBEDDED.canal.lantern.gates {
        assert!(near(Vec3::from(g), 2.5) > 0, "lantern gate {g:?}");
    }
    for upstream in [false, true] {
        let (n, _) = Journey::resume(Progress {
            place: Place::Canal,
            upstream,
            ..Progress::default()
        });
        for gate in n.carp.gates() {
            for hand in [-1., 1.] {
                let lamp = gate + Vec3::X * hand * (WindCarp::HALF_WIDTH + 0.44);
                assert!(near(lamp, 0.6) > 0, "carp lamp at {lamp}");
            }
        }
    }
    for upstream in [false, true] {
        assert!(
            near(lotus(upstream) - Vec3::Y * 0.55, 0.25) > 0,
            "lotus upstream {upstream}"
        );
    }
}

// The street's timed lantern run is sampled as the canal's is: its
// lanterns hang only during a run, at every gate.
#[test]
fn the_street_samples_its_timed_run() {
    let cloud = attach::moving(districts::index(Some(Place::Street)));
    for g in layout::EMBEDDED.street.lantern.gates {
        let p = Vec3::from(g);
        let mut n = 0;
        cloud.within(p - 2.5, p + 2.5, |_, _| n += 1);
        assert!(n > 0, "lantern gate {g:?}");
    }
}

// The aviary at home with every keepsake earned is sampled: the practice
// post's gilt strides, drawn only once the curve is earned, are in it.
#[test]
fn the_aviary_samples_every_keepsake() {
    assert!(attach::keepsakes().valid());
    let cloud = attach::moving(districts::index(Some(Place::Aviary)));
    let mark = crate::flight::aviary::PRACTICE + Vec3::Y * 0.021;
    let mut n = 0;
    let r = Vec3::new(0.3, 0.05, 0.3);
    cloud.within(mark - r, mark + r, |_, _| n += 1);
    assert!(n > 0, "strides at {mark}");
}

/// Plant: the street and the aviary drawn with no piece named, as on main.
fn names_no_street_or_aviary_piece(
    place: Option<Place>,
    l: &Layout,
) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (m, mut pieces) = real(place, l);
    if matches!(place, Some(Place::Street | Place::Aviary)) {
        pieces.iter_mut().for_each(Vec::clear);
    }
    (m, pieces)
}

/// Plant: each aviary rail post names only its first part, so the branch,
/// hoop, lamp and birds drawn for it are named for no solid.
fn leaves_the_hoops_unnamed(place: Option<Place>, l: &Layout) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let (m, mut pieces) = real(place, l);
    if place == Some(Place::Aviary) {
        let court = districts::court_of(place, l);
        for (i, piece) in pieces.iter_mut().enumerate() {
            if solid_name(place, &court, i) == "rail_posts" {
                piece.truncate(1);
            }
        }
    }
    (m, pieces)
}

// The street's and the aviary's accepted numbers fail without their
// pieces (Piece), and a rail post whose hoop is drawn but not named for it
// fails Attach.
#[test]
fn street_and_aviary_keys_fail_without_their_pieces() {
    let ours = |file: &str, key: &str| {
        matches!(file, "street.toml" | "aviary.toml") && follows_a_restart(file, key)
    };
    let found = Guard::new(&names_no_street_or_aviary_piece, None).unfollowed(&ours);
    assert_eq!(found.len(), 15, "{found:#?}");
    assert!(
        found.iter().all(|(_, (c, _))| *c == Check::Piece),
        "{found:#?}"
    );
    let key = ("aviary.toml", "rail_posts.x");
    let found = Guard::new(&leaves_the_hoops_unnamed, None)
        .unfollowed(&|file: &str, leaf: &str| (file, leaf) == key);
    let got: Vec<(&str, Check)> = found.iter().map(|(k, (c, _))| (k.as_str(), *c)).collect();
    assert_eq!(
        got,
        [("aviary.toml rail_posts.x", Check::Attach)],
        "{found:#?}"
    );
}

// The street gate's lamps hang from the lintel: after every edit to an
// accepted arch-deck number, the top of each lamp's cord stays inside the
// deck's box, so the lamps move with the lintel. Drawn as parts of the
// posts, they would stay behind when the deck rises.
#[test]
fn the_street_gate_lamps_stay_hung_from_the_lintel() {
    let (file, text) = BUILT_LAYOUT[3];
    assert_eq!(file, "street.toml");
    let (built, _) = real(Some(Place::Street), &layout::EMBEDDED);
    // Each cord, found where it is drawn as built: from the post's top
    // down, 0.98 m inside each post, on the gate's centre line.
    let cords: Vec<Vec<usize>> = [-1_f32, 1.]
        .iter()
        .map(|s| {
            (0..built.vertices.len())
                .filter(|&i| {
                    let p = Vec3::from(built.vertices[i].position);
                    (p.x - s * 3.82).abs() < 0.03
                        && (p.z + 26.).abs() < 0.03
                        && (4.5..5.85).contains(&p.y)
                })
                .collect()
        })
        .collect();
    assert!(cords.iter().all(|c| !c.is_empty()));
    let center = text
        .lines()
        .position(|l| l == "[solid.arch_deck]")
        .map_or(0, |i| i + 2);
    let mut checked = 0;
    for (line, key) in [(center, "center"), (center + 1, "size")] {
        for i in 0..3 {
            if !follows_a_restart(file, &format!("solid.arch_deck.{key}[{i}]")) {
                continue;
            }
            for edit in [
                Edit::Add(0.25),
                Edit::Add(-0.25),
                Edit::Times(0.5),
                Edit::Times(0.25),
                Edit::Times(2.),
            ] {
                let Some(t) = nudge_at(text, line, i, edit) else {
                    continue;
                };
                let mut sources = BUILT_LAYOUT;
                sources[3].1 = &t;
                let Ok((_, l)) = Layout::parse(&sources) else {
                    continue;
                };
                let deck = districts::court_of(Some(Place::Street), &l).solids[0];
                let (m, _) = real(Some(Place::Street), &l);
                for cord in &cords {
                    let top = cord
                        .iter()
                        .map(|&v| Vec3::from(m.vertices[v].position))
                        .max_by(|a, b| a.y.total_cmp(&b.y))
                        .unwrap_or_default();
                    let inside = (deck.min.y..deck.max.y).contains(&top.y)
                        && (deck.min.z..deck.max.z).contains(&top.z);
                    assert!(inside, "{key}[{i}] {edit:?}: cord top {top}, deck {deck:?}");
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 4, "{checked}");
}

// The two mirrored step runs keep their ranks when an edit moves them to
// meet or cross the centre, so each step is drawn from its own run and its
// lip stays on the riser. The edit sets first_x at or below zero.
#[test]
fn step_runs_at_or_across_the_centre_keep_their_ranks() {
    let guard = Guard::new(&real, None);
    let square = BUILT_LAYOUT[1].1;
    let mut shown = 0;
    for to in ["0.0", "-0.3", "-2.0"] {
        let text = square.replacen("first_x = 13.7 ", &format!("first_x = {to} "), 1);
        assert_ne!(text, square);
        let mut sources = BUILT_LAYOUT;
        sources[1].1 = &text;
        let verdict = guard.verdict(&sources, &follows_a_restart);
        assert!(verdict.is_ok(), "first_x = {to}: {verdict:?}");
        shown += usize::from(matches!(verdict, Ok(Some(_))));
    }
    // At least one such layout passes the court check and is drawn.
    assert!(shown > 0);
}

#[test]
fn a_number_inside_a_multi_line_array_is_edited_in_place() {
    let opera = BUILT_LAYOUT[6].1;
    let line = opera
        .lines()
        .position(|l| l.starts_with("vanes = ["))
        .map_or(0, |i| i + 1);
    let edited = nudge_at(opera, line, 4, Edit::Add(0.25));
    let expected = opera.replacen("[10.35, 2.88, 11.0]", "[10.35, 3.13, 11.0]", 1);
    assert_eq!(edited.as_deref(), Some(expected.as_str()));
    // Past the last number of the value there is nothing to edit.
    assert_eq!(nudge_at(opera, line, 9, Edit::Add(0.25)), None);
    // A count moves by one either way, and halving never reaches zero.
    let square = BUILT_LAYOUT[1].1;
    let count = square
        .lines()
        .position(|l| l.starts_with("count = 6"))
        .map_or(0, |i| i + 1);
    for (edit, to) in [
        (Edit::Add(-0.25), "count = 5 "),
        (Edit::Times(0.25), "count = 1 "),
        (Edit::Times(2.), "count = 12 "),
    ] {
        let edited = nudge_at(square, count, 0, edit).unwrap_or_default();
        assert!(edited.contains(to), "{edit:?}");
    }
}

// Coverage: with no number excused, the guard names every height whose
// growing edits the layout check refuses, so a size seen only one way
// cannot pass unnoticed.
#[test]
fn a_size_seen_only_one_way_is_named_unless_excused() {
    // Each excused number is accepted, so the list holds nothing stale.
    for (file, key) in ONE_WAY {
        assert!(follows_a_restart(file, key), "{file} {key}");
    }
    let found = judge(scanned(), &[]);
    let got: Vec<(&str, Check)> = found.iter().map(|(k, (c, _))| (k.as_str(), *c)).collect();
    let mut want: Vec<(String, Check)> = ONE_WAY
        .iter()
        .map(|(f, k)| (format!("{f} {k}"), Check::Cover))
        .collect();
    want.sort();
    let mut got: Vec<(String, Check)> = got.into_iter().map(|(k, c)| (k.to_owned(), c)).collect();
    got.sort();
    assert_eq!(got, want, "{found:#?}");
    assert!(
        found
            .iter()
            .all(|(_, (_, why))| why.starts_with("only shrinks"))
    );
}

// The neighbours list, one entry at a time: without it, a key it excuses
// fails Attach on the thing the entry names.
#[test]
fn each_excused_neighbour_is_named_when_the_list_is_empty() {
    let cases = [
        (("square.toml", "mirrored.tower.center[0]"), "floor"),
        (("opera.toml", "mirrored.proscenium.center[0]"), "floor"),
        (("garden.toml", "mirrored.gate_pier.center[0]"), "floor"),
        (("aviary.toml", "mirrored.rail.center[0]"), "floor"),
    ];
    assert_eq!(cases.len(), NEIGHBOURS.len());
    // For each entry, every entry but that one.
    let others: Vec<Vec<(&str, &str, &str)>> = (0..NEIGHBOURS.len())
        .map(|i| {
            NEIGHBOURS
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, &n)| n)
                .collect()
        })
        .collect();
    let mut guard = Guard::new(&real, None);
    for (i, (key, label)) in cases.into_iter().enumerate() {
        guard.neighbours = &others[i];
        let found = guard.unfollowed(&|file: &str, leaf: &str| (file, leaf) == key);
        assert_eq!(found.len(), 1, "{key:?}: {found:#?}");
        let (check, why) = &found[0].1;
        assert_eq!(*check, Check::Attach, "{key:?}: {why}");
        assert!(why.starts_with(label), "{key:?}: {why}");
    }
}

// Attach reads the per-frame mesh once, as built. That holds because the
// moving cast is drawn from compiled places, never from the run's court:
// the same pose under an edited layout draws the same bytes.
#[test]
fn the_moving_cast_does_not_read_the_runs_layout() {
    use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
    let mut edited = layout::EMBEDDED;
    edited.opera.solid.balcony.center[1] += 0.25;
    edited.square.deck.top += 0.25;
    for reel in [OutingReel::Opera, OutingReel::Mend] {
        let (mut n, mut g) = reel.start();
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &g);
            n.step(&mut g, input, strike);
            if t % 150 != 0 {
                continue;
            }
            let draw = |g: &Flight| {
                let mut m = Mesh::moving();
                attach::frame(&mut m, &n, g);
                bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
            };
            let mut other = g.clone();
            other.layout = edited;
            other.court = n.progress.place.court_in(&edited);
            assert!(draw(&g) == draw(&other), "{reel:?} tick {t}");
        }
    }
}

#[test]
fn aviary_rail_post_heights_match_the_printed_mesh() {
    let place = Some(Place::Aviary);
    let court = districts::court_of(place, &layout::EMBEDDED);
    let (mesh, pieces) = real(place, &layout::EMBEDDED);
    let mut checked = 0;
    for (i, solid) in court.solids.iter().enumerate() {
        if solid_name(place, &court, i) != "rail_posts" {
            continue;
        }
        let top = pieces[i]
            .iter()
            .flat_map(|r| &mesh.vertices[r.clone()])
            .map(|v| v.position[1])
            .fold(f32::NEG_INFINITY, f32::max);
        // The horizontal branch extends one tube radius (96 mm) above its axis.
        assert!(
            (solid.max.y - top).abs() < 0.1,
            "post {i}: drawn {top}, collision {}",
            solid.max.y
        );
        checked += 1;
    }
    assert_eq!(checked, 2 * layout::AVIARY.rail_posts.count);
}

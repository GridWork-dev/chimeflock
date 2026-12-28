//! What sits on, against or inside a box without being named for its
//! piece. The reload guard's Attach check reads three sources, keyed on
//! geometry rather than on what the drawing names:
//!
//! - **scenery**: static vertices of the set named for no solid, and the
//!   city's (one mesh for every district), with points along every edge;
//!   the level faces the renderer draws as ground are labelled `floor`
//!   ([`floor_like`]);
//! - **moving**: what is drawn every frame, at poses sampled every half
//!   second ([`frame`]): the district's moving cast and the favours the
//!   scene adds (the canal's carp, its lamp gates and reed, and the lotus,
//!   downstream on the tour and upstream in the reels),
//!   along the first-night tour of each district, the square's
//!   procession through one whole lap after the bow, the garden before and
//!   after the beetles trust the player, every scripted outing
//!   reel set there (Opera, moon ropes, rain gallery, silk spider, moving
//!   seam, encore, river bend, awning weaver and mend) and the Opera with
//!   the score and the secret both saved; the Aviary at home with every
//!   keepsake earned ([`keepsakes`]); the street's and the canal's
//!   timed lantern runs, flown by the run's pilot to the finish, with the
//!   run's lanterns; in
//!   free flight, the Ox and the paper procession through one whole
//!   release;
//! - **rules points**: every place, ring centre, lantern gate and race mark
//!   in the district's layout file, which the rules and guidance read.
//!
//! Vertices of another solid's piece are not read: each follows its own
//! box, so where they meet a changed box the picture says what the rules
//! say. The poses do not visit a state no reel, tour or saved state
//! reaches, the player's own imprints, or free flight's exercises.
use super::toml;
use crate::flight::{
    court,
    districts::{self, Motion, Route},
    guardian,
    guidance::Waymark,
    mesh::{Mesh, Vertex},
    procession, scene,
    wake::Wake,
};
use cf_gameplay::flight::{
    Flight, HZ, Input, OX, Species,
    ceremony::Lesson,
    journey::{
        Chapter, Journey, Outing, Place, Progress,
        rehearsal::{Tour, outing::OutingReel},
    },
    lantern::{Run, rehearsal::Pilot},
};
use glam::Vec3;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    sync::OnceLock,
};

/// Drawn geometry within this many metres of a changed box, or of a part
/// drawn for it, sits on or against it.
pub(super) const NEAR: f32 = 0.3;
/// A rules point within this many metres of a changed box or its parts is
/// where the player meets it: the reach of a step or a hand.
pub(super) const REACH: f32 = 1.5;
/// Ticks between sampled poses: half a second.
const EVERY: u32 = 60;
/// Longest gap between sampled points along a triangle's edge, so a long
/// cord or beam is seen where it passes, not only at its ends.
const STEP: f32 = 0.2;
/// Spacing of points across a triangle's surface.
const SURFACE: f32 = 0.5;

/// Points bucketed in one-metre cells, each with a label, one per
/// centimetre and label, so a floor sample never hides another source's
/// point at the same place.
#[derive(Default)]
pub(super) struct Cloud {
    cells: HashMap<[i32; 3], Vec<(Vec3, u16)>>,
    seen: HashSet<([i32; 3], u16)>,
    labels: Vec<String>,
}

fn cell(p: Vec3) -> [i32; 3] {
    let c = p.floor();
    [c.x as i32, c.y as i32, c.z as i32]
}

impl Cloud {
    pub fn label(&mut self, name: &str) -> u16 {
        if let Some(i) = self.labels.iter().position(|l| l == name) {
            return i as u16;
        }
        self.labels.push(name.to_owned());
        (self.labels.len() - 1) as u16
    }

    pub fn add(&mut self, p: Vec3, label: u16) {
        if !p.is_finite() || !self.seen.insert((cell(p * 100.), label)) {
            return;
        }
        self.cells.entry(cell(p)).or_default().push((p, label));
    }

    /// Whether any point lies inside the box from `lo` to `hi`.
    pub fn any(&self, lo: Vec3, hi: Vec3) -> bool {
        let mut found = false;
        self.within(lo, hi, |_, _| found = true);
        found
    }

    /// Each point inside the box from `lo` to `hi`, with its label.
    pub fn within(&self, lo: Vec3, hi: Vec3, mut found: impl FnMut(Vec3, &str)) {
        let (a, b) = (cell(lo), cell(hi));
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    for &(p, l) in self.cells.get(&[x, y, z]).into_iter().flatten() {
                        if p.cmpge(lo).all() && p.cmple(hi).all() {
                            found(p, self.labels.get(usize::from(l)).map_or("", |s| s));
                        }
                    }
                }
            }
        }
    }
}

impl Cloud {
    /// The triangles of `range`: their corners, and points along their
    /// edges and across their surfaces at most [`STEP`] apart.
    ///
    /// In static drawing (`ground`), a triangle that is [`floor_like`] is
    /// labelled `floor`. Nothing drawn every frame is floor.
    pub fn add_triangles(&mut self, m: &Mesh, range: Range<usize>, label: u16, ground: bool) {
        let floor = self.label("floor");
        for tri in m.vertices[range].chunks_exact(3) {
            let p: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(tri[i].position));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            let label = if ground && floor_like(tri) {
                floor
            } else {
                label
            };
            // The surface too, every half metre, so a wide wall or floor is
            // seen everywhere and not only along its edges: any box within
            // NEAR of it spans more than that. The open country beyond the
            // city, the only larger triangles, is left out.
            if n.length() * 0.5 <= 5000. {
                let long = p[1].distance(p[0]).max(p[2].distance(p[0]));
                let k = (long / SURFACE).ceil() as usize;
                for i in 1..k {
                    for j in 1..(k - i) {
                        let (u, v) = (i as f32 / k as f32, j as f32 / k as f32);
                        self.add(p[0] + (p[1] - p[0]) * u + (p[2] - p[0]) * v, label);
                    }
                }
            }
            for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                let n = ((a.distance(b) / STEP).ceil() as usize).clamp(1, 4096);
                for i in 0..n {
                    self.add(a.lerp(b, i as f32 / n as f32), label);
                }
            }
        }
    }
}

/// How far from street level a ground face may lie and still be floor: the
/// paving at 0, the Opera's flooded floor at 0.019 and still water at
/// 0.025 m. A raised basin or slab marked as ground is not floor.
const STREET: f32 = 0.1;

/// A triangle of static drawing that is floor, which a box may slide over
/// truthfully: one the renderer draws as paving or water, lying
/// level at street level ([`STREET`]). That is the city's paving, the
/// Opera's flooded floor and the still water of the garden pool and the
/// canal, whichever way they are wound. A runner, decal, board, plinth or
/// dais is drawn as art, not as ground, so it is scenery and must follow;
/// water drawn every frame is never floor. Size is not bounded: the garden
/// pool is drawn as many small triangles, so a small ground-marked puddle
/// at street level would count too.
pub(super) fn floor_like(tri: &[Vertex]) -> bool {
    let [a, b, c] = tri else {
        return false;
    };
    let p = [a, b, c].map(|v| Vec3::from(v.position));
    let n = (p[1] - p[0]).cross(p[2] - p[0]);
    [a, b, c]
        .iter()
        .all(|v| crate::flight::ink::wet(v.color[3]))
        && n.length() > 1e-6
        && n.normalize().y.abs() > 0.99
        && ((p[0].y + p[1].y + p[2].y) / 3.).abs() <= STREET
}

/// Static vertices outside every named range, labelled `label`.
pub(super) fn unnamed(m: &Mesh, named: &[Range<usize>], label: &str) -> Cloud {
    let mut cloud = Cloud::default();
    let l = cloud.label(label);
    let mut cut = named.to_vec();
    cut.sort_by_key(|r| r.start);
    let mut at = 0;
    let take = |range: Range<usize>, cloud: &mut Cloud| {
        cloud.add_triangles(m, range, l, true);
    };
    for r in cut {
        if r.start > at {
            take(at..r.start, &mut cloud);
        }
        at = at.max(r.end);
    }
    take(at..m.vertices.len(), &mut cloud);
    cloud
}

/// The city's vertices outside the parts it bakes for a box.
pub(super) fn city() -> &'static Cloud {
    static CITY: OnceLock<Cloud> = OnceLock::new();
    CITY.get_or_init(|| {
        let (mesh, parts) = court::build_parts();
        let named: Vec<Range<usize>> = parts.into_iter().map(|(_, r)| r).collect();
        unnamed(&mesh, &named, "city")
    })
}

/// The layout file a set's court is built from.
pub(super) fn file(place: Option<Place>) -> &'static str {
    place.unwrap_or(Place::Square).file()
}

/// Rules points whose file is not their district's: the kite is caught in
/// the Aviary, though its place is written with the square's.
const ELSEWHERE: [(&str, &str, Place); 1] = [("square.toml", "place.kite", Place::Aviary)];

/// Every rules point a set's district reads, labelled by key: the places,
/// ring centres, lantern gates and race marks of its layout file in
/// `sources` ([`super::BUILT_LAYOUT`] for the real guard), and in every journey
/// district the north arch's walk-through point.
pub(super) fn points(
    place: Option<Place>,
    sources: &[(&str, &str); super::layout::FILES.len()],
) -> Cloud {
    let mut cloud = Cloud::default();
    for &(name, text) in sources {
        let ours = name == file(place);
        let arch = name == "world.toml" && place.is_some();
        let lent = ELSEWHERE
            .iter()
            .any(|(f, _, p)| *f == name && Some(*p) == place);
        if ours || arch || lent {
            read_points(&mut cloud, place, name, text);
        }
    }
    cloud
}

fn read_points(cloud: &mut Cloud, place: Option<Place>, name: &str, text: &str) {
    let Ok(doc) = toml::parse(text) else {
        return;
    };
    for entry in &doc.entries {
        let elsewhere = ELSEWHERE
            .iter()
            .find(|(f, k, _)| *f == name && *k == entry.key)
            .map(|(_, _, p)| Some(*p));
        if elsewhere.is_some_and(|p| p != place)
            || (elsewhere.is_none() && name != file(place) && entry.key != "arch.gate")
        {
            continue;
        }
        if name == "world.toml" && entry.key != "arch.gate" {
            continue;
        }
        let point = ["place.", "race.", "ring.", "lantern.", "arch.gate"]
            .iter()
            .any(|p| entry.key.starts_with(p))
            && !entry.key.ends_with(".normal");
        if !point {
            continue;
        }
        let mut numbers = Vec::new();
        flatten(&entry.value, &mut numbers);
        if numbers.is_empty() || numbers.len() % 3 != 0 {
            continue;
        }
        let l = cloud.label(&entry.key);
        for p in numbers.chunks_exact(3) {
            cloud.add(Vec3::new(p[0], p[1], p[2]), l);
        }
    }
}

fn flatten(value: &toml::Value, out: &mut Vec<f32>) {
    match value {
        toml::Value::Number { text, .. } => out.push(text.parse().unwrap_or(f32::NAN)),
        toml::Value::List(items) => items.iter().for_each(|v| flatten(v, out)),
        toml::Value::Text(_) => {}
    }
}

/// Draws what a journey shows every frame at its current pose.
pub(super) type Frame = dyn Fn(&mut Mesh, &Journey, &Flight) + Sync;

/// The real per-frame draw of a journey, in the scene's order: the
/// district's moving cast, the favours the scene adds outside a timed run
/// (the canal's carp, its gates and reed, and the lotus; elsewhere the
/// caught kite or the square's salute), and the paper procession where the
/// scene draws it.
pub(super) fn frame(m: &mut Mesh, n: &Journey, g: &Flight) {
    districts::moving(
        m,
        n,
        g,
        g.pose,
        Motion::Full,
        &Wake::default(),
        Route::Journey(Waymark::default()),
    );
    if n.progress.place == Place::Canal && !n.kite_out() {
        scene::canal_favors(m, n, g);
    } else {
        scene::journey_favors(m, n, false);
    }
    if !matches!(
        n.progress.place,
        Place::Garden | Place::Canal | Place::Opera
    ) {
        procession::draw(m, g.pose.time);
    }
}

/// The per-frame mesh of set `k` (in [`districts::SETS`] order) under the
/// real draw, sampled along its district's tour and reels, built the first
/// time it is asked for.
pub(super) fn moving(k: usize) -> &'static Cloud {
    static MOVING: [OnceLock<Cloud>; super::layout::FILES.len()] =
        [const { OnceLock::new() }; super::layout::FILES.len()];
    MOVING[k].get_or_init(|| sample(districts::SETS[k], &frame))
}

/// What `draw` shows every frame in a set's district, at every sampled
/// pose. Free flight draws its own cast: the Ox and the paper procession.
pub(super) fn sample(set: Option<Place>, draw: &Frame) -> Cloud {
    let mut cloud = Cloud::default();
    let l = cloud.label("moving");
    let Some(place) = set else {
        // One whole release of the paper procession, 39 seconds.
        for t in 0..=78 {
            let t = t as f32 * 0.5;
            let mut m = Mesh::moving();
            guardian::draw(&mut m, OX, t);
            procession::draw(&mut m, t);
            cloud.add_triangles(&m, 0..m.vertices.len(), l, false);
        }
        return cloud;
    };
    // The timed lantern run of the street or the canal, flown by the run's
    // own pilot from the first input to a few seconds past the finish: the
    // district's cast on the timed route and the run's lanterns and seal.
    // The run starts from the progress the session gives it.
    if matches!(place, Place::Street | Place::Canal) {
        let canal = place == Place::Canal;
        let (mut n, mut g) = Journey::resume(Progress {
            place,
            fitted: true,
            through: canal,
            wins: u16::from(canal),
            lesson: if canal { Lesson::Final } else { Lesson::Charge },
            ..Progress::default()
        });
        let mut run = Run::new(place);
        let mut pilot = Pilot::default();
        let mut after = 0;
        for t in 0..(HZ * 90.) as u32 {
            let input = pilot.input(&run, &g);
            run.step(&mut g, input);
            n.age = run.age;
            after += u32::from(run.complete());
            if after > (HZ * 3.) as u32 {
                break;
            }

            if t % EVERY == 0 {
                let mut m = Mesh::moving();
                districts::moving(
                    &mut m,
                    &n,
                    &g,
                    g.pose,
                    Motion::Full,
                    &Wake::default(),
                    Route::Timed(Waymark::default()),
                );
                scene::run_lanterns(&mut m, &run);
                cloud.add_triangles(&m, 0..m.vertices.len(), l, false);
            }
        }
    }
    let mut sample = |n: &Journey, g: &Flight| {
        if n.progress.place != place {
            return;
        }
        let mut m = Mesh::moving();
        draw(&mut m, n, g);
        cloud.add_triangles(&m, 0..m.vertices.len(), l, false);
    };
    for (tour, home) in [
        (Place::Aviary, false),
        (Place::Street, false),
        (Place::Square, false),
        (Place::Square, true),
        (Place::Garden, false),
        (Place::Garden, true),
        (Place::Canal, false),
        (Place::Aviary, true),
    ] {
        if tour != place {
            continue;
        }
        let after_bow = home || matches!(tour, Place::Garden | Place::Canal);
        let (mut n, mut g) = Journey::resume(Progress {
            place: tour,
            fitted: tour != Place::Aviary || home,
            through: after_bow,
            lesson: if after_bow {
                Lesson::Final
            } else {
                Lesson::Charge
            },
            wins: u16::from(after_bow),
            trusted: home || tour == Place::Canal,
            ..Progress::default()
        });
        let mut walk = Tour::default();
        for t in 0..(HZ * 20.) as u32 {
            let (input, strike) = walk.input(&n, &g);
            if n.step(&mut g, input, strike).entered {
                break;
            }
            if t % EVERY == 0 {
                sample(&n, &g);
            }
        }
        // After the bow the procession leaves its opening path at 12
        // seconds and laps the square every 30: wait through both.
        if tour == Place::Square && home {
            for t in 0..(HZ * 44.) as u32 {
                n.step(&mut g, Input::default(), false);
                if t % EVERY == 0 {
                    sample(&n, &g);
                }
            }
        }
    }
    for (reel, at) in [
        (OutingReel::Opera, Place::Opera),
        (OutingReel::MoonRopes, Place::Opera),
        (OutingReel::RainGallery, Place::Opera),
        (OutingReel::SilkSpider, Place::Opera),
        (OutingReel::MovingSeam, Place::Opera),
        (OutingReel::Encore, Place::Opera),
        (OutingReel::RiverBend, Place::Canal),
        (OutingReel::AwningWeaver, Place::Canal),
        (OutingReel::Mend, Place::Square),
    ] {
        if at != place {
            continue;
        }
        let (mut n, mut g) = reel.start();
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &g);
            n.step(&mut g, input, strike);
            if u32::from(t) % EVERY == 0 {
                sample(&n, &g);
            }
        }
    }
    // The Opera with the score and the secret both saved: the page settled
    // on its stand, the chart and vanes raised.
    if place == Place::Opera {
        let (mut n, mut g) = OutingReel::Opera.start();
        n.progress.outing.score = true;
        n.progress.outing.secret = true;
        for t in 0..(HZ * 6.) as u32 {
            n.step(&mut g, Input::default(), false);
            if t % EVERY == 0 {
                sample(&n, &g);
            }
        }
    }
    // The Aviary at home with every keepsake earned: the practice post's
    // paper, the child's cord, the cups, and the beetle and spider groups
    // fitted beside the starlings, along the home tour.
    if place == Place::Aviary {
        let (mut n, mut g) = Journey::resume(keepsakes());
        let mut walk = Tour::default();
        for t in 0..(HZ * 20.) as u32 {
            let (input, strike) = walk.input(&n, &g);
            if n.step(&mut g, input, strike).entered {
                break;
            }
            if t % EVERY == 0 {
                sample(&n, &g);
            }
        }
    }
    cloud
}

/// An Aviary journey with everything earned and every errand done.
pub(super) fn keepsakes() -> Progress {
    Progress {
        place: Place::Aviary,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 2,
        trusted: true,
        finished: true,
        groups: [Species::Spider, Species::Beetle, Species::Starling],
        outing: Outing {
            chapter: Chapter::Home,
            curve: true,
            tight: true,
            song: true,
            fish: true,
            roof: true,
            weaver: true,
            score: true,
            secret: true,
            rain_best: 1,
            silk: true,
            encore: true,
            ..Outing::default()
        },
        ..Progress::default()
    }
}

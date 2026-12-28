//! The festival in one continuous print. Each site sits on the same
//! anchor in the drawing, the flight paths and the pointer map.
mod city;
mod landmarks;
mod print;
#[cfg(test)]
mod tests;

use super::{DARK, GOLD, Hud, RED, SOFT, WHITE, district, paper::JADE};
use cf_gameplay::flight::journey::{Chapter, Place, Progress};
use glam::{Vec2, vec2};
pub(super) use print::Print;

use crate::flight::folio::PLACES;

struct Layout {
    field: Vec2,
    unit: f32,
    em: f32,
}

impl Layout {
    fn new(size: Vec2) -> Self {
        let field = size - vec2(0., 42.);
        Self {
            field,
            unit: (field.x / 635.).min(field.y / 445.).min(1.32),
            em: (field.x / 39.).clamp(16., 19.),
        }
    }

    fn at(&self, place: Place) -> Vec2 {
        self.field
            * match place {
                Place::Aviary => vec2(0.157, 0.492),
                Place::Street => vec2(0.354, 0.208),
                Place::Square => vec2(0.652, 0.321),
                Place::Garden => vec2(0.798, 0.617),
                Place::Canal => vec2(0.364, 0.674),
                Place::Opera => vec2(0.674, 0.893),
            }
    }
}

pub(in crate::flight) fn name(p: Progress, place: Place) -> &'static str {
    if place == Place::Opera && route(p, Place::Opera) == Route::Later {
        "Beyond the mist"
    } else {
        district(place)
    }
}

pub(in crate::flight) fn hit(origin: Vec2, size: Vec2, at: Vec2) -> Option<Place> {
    let local = at - origin;
    if !local.is_finite() || local.min_element() < 0. || (size - local).min_element() < 0. {
        return None;
    }
    let map = Layout::new(size);
    PLACES.into_iter().find(|&place| {
        let d = local - map.at(place);
        let height = match place {
            Place::Aviary => 103.,
            Place::Canal => 57.,
            _ => 83.,
        };
        let illustration = d.x.abs() <= 67. * map.unit && (-height * map.unit..=10.).contains(&d.y);
        // Include the two folded tips of the nameplate. Hit testing also
        // works before the host has loaded the font atlas.
        let half_em = match place {
            Place::Aviary | Place::Canal => 2.6,
            Place::Street | Place::Square => 3.5,
            Place::Opera => 3.8,
            Place::Garden => 4.25,
        };
        illustration || (d.x.abs() <= half_em * map.em + 17. && (9. ..=43.).contains(&d.y))
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Route {
    Forward,
    Both,
    Later,
}

// One outgoing edge per stop on the night circuit, plus the ferry branch.
fn route(p: Progress, leg: Place) -> Route {
    match leg {
        Place::Aviary if p.fitted => Route::Forward,
        Place::Street if p.through => Route::Forward,
        Place::Square if p.opened() => Route::Forward,
        Place::Garden | Place::Canal if p.opened() => Route::Both,
        Place::Opera if p.finished && p.outing.chapter >= Chapter::Landing => Route::Both,
        _ => Route::Later,
    }
}

fn arrow(b: &mut Print<'_>, at: Vec2, dir: Vec2, ink: u32) {
    let shape = [vec2(7., 0.), vec2(-5., -6.8), vec2(-2., 0.), vec2(-5., 6.8)];
    for (r, c) in [(1.46, DARK), (1., ink)] {
        b.slab(shape.map(|p| at + dir.rotate(p) * r), c, 1.);
    }
}

fn paths(b: &mut Print<'_>, map: &Layout, p: Progress) {
    use Place::*;
    for (from, to, a, c, mid) in [
        (Aviary, Street, vec2(-0.086, 0.44), vec2(0.064, 0.185), 0.53),
        (Street, Square, vec2(0.514, 0.205), vec2(0.488, 0.323), 0.5),
        (Square, Garden, vec2(0.939, 0.32), vec2(0.999, 0.596), 0.49),
        (Garden, Canal, vec2(0.625, 0.625), vec2(0.574, 0.68), 0.5),
        (Canal, Aviary, vec2(0.138, 0.687), vec2(0.033, 0.605), 0.42),
        (Canal, Opera, vec2(0.269, 0.864), vec2(0.41, 0.893), 0.53),
    ] {
        let state = route(p, if to == Opera { Opera } else { from });
        let at = |t: f32| {
            let left = map.at(from).lerp(a * map.field, t);
            let center = map.field * a.lerp(c, t);
            let right = (c * map.field).lerp(map.at(to), t);
            left.lerp(center, t).lerp(center.lerp(right, t), t)
        };
        let steps = 32;
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let pair = [at(t), at(t + 1. / steps as f32)];
            if state == Route::Later {
                if i % 2 == 0 {
                    b.stroke(&pair, 4.5, DARK, 0.84);
                    b.stroke(&pair, 2.15, SOFT, 0.92);
                }
            } else {
                b.stroke(&pair, 6., DARK, 0.95);
                b.stroke(&pair, 2.5, GOLD, 1.);
            }
        }
        let dir = (at(mid + 0.01) - at(mid - 0.01)).normalize_or_zero();
        let center = at(mid);
        match state {
            Route::Both => {
                arrow(b, center + dir * 12., dir, GOLD);
                arrow(b, center - dir * 12., -dir, GOLD);
            }
            Route::Forward => arrow(b, center, dir, GOLD),
            Route::Later => arrow(b, center, dir, SOFT),
        }
    }
}

fn here(b: &mut Print<'_>, at: Vec2) {
    b.gem(at, 13.8, DARK, 1.);
    b.gem(at, 11.8, JADE, 1.);
    b.gem(at, 9.6, 0x1b907f, 1.);
    b.gem(at, 4.1, WHITE, 1.);
}

fn flag(b: &mut Print<'_>, at: Vec2) {
    let pole = at + vec2(-4., -10.);
    b.stroke(&[pole, pole + vec2(0., 19.)], 5., DARK, 1.);
    b.stroke(&[pole, pole + vec2(0., 19.)], 2.3, GOLD, 1.);
    let signal = [vec2(0., 0.), vec2(16., 1.), vec2(11., 6.), vec2(15., 10.)];
    for (r, ink) in [(1.27, DARK), (1., GOLD)] {
        let p = signal.map(|v| pole + (v - Vec2::splat(5.)) * r + Vec2::splat(5.));
        b.slab([p[0], p[1], p[2], pole + vec2(0., 11.)], ink, 1.);
        b.triangle([p[2], p[3], pole + vec2(0., 11.)], ink, 1.);
    }
}

fn label(b: &mut Print<'_>, at: Vec2, text: &str, em: f32, selected: bool, hover: bool) {
    let width = b.hud.width(text, em, true);
    let center = at + vec2(0., 26.);
    let half = width * 0.5 + 7.;
    let height = em * 0.5 + 5.;
    let color = if selected { GOLD } else { DARK };
    for side in [-1.0_f32, 1.] {
        let p = |x, y| center + vec2(x * side, y);
        let tip = half + 9.;
        b.slab(
            [
                p(0., -height),
                p(half, -height),
                p(half, height),
                p(0., height),
            ],
            color,
            0.99,
        );
        b.triangle([p(half, -height), p(tip, 0.), p(half, height)], color, 0.99);
        if selected {
            b.gem(p(half - 0.5, 0.), 2.1, DARK, 0.94);
        } else if hover {
            b.stroke(&[p(0., height), p(half, height)], 1.6, GOLD, 1.);
        }
    }
    let ink = if selected {
        DARK
    } else if hover {
        GOLD
    } else {
        WHITE
    };
    b.hud.text(
        text,
        b.origin + center + vec2(-width * 0.5, em * 0.342),
        em,
        ink,
        true,
    );
}

fn key(b: &mut Print<'_>, field: Vec2, tracked: bool) {
    let labels = [
        Some("You are here"),
        tracked.then_some("Tracked"),
        Some("Open route"),
        Some("Later"),
    ];
    let count = labels.iter().flatten().count() as f32;
    let width = labels.map(|label| label.map_or(0., |s| b.hud.width(s, 16., false) + 32.));
    let space = field.x - width.iter().sum::<f32>();
    let gap = (space / (count + 1.)).min(49.);
    let mut x = (space - gap * (count - 1.)) * 0.5;
    b.rect(vec2(0., field.y), vec2(field.x, 1.), GOLD, 0.38);
    for (i, name) in labels.into_iter().enumerate() {
        let Some(name) = name else { continue };
        let center = vec2(x + 12., field.y + 20.);
        match i {
            0 => here(b, center),
            1 => flag(b, center),
            2 => {
                b.stroke(
                    &[center - Vec2::X * 11., center + Vec2::X * 11.],
                    2.4,
                    GOLD,
                    1.,
                );
                arrow(b, center + Vec2::X * 3., Vec2::X, GOLD);
            }
            _ => {
                for dx in [-11., -2., 7.] {
                    b.rect(center + vec2(dx, -1.), vec2(5., 2.), SOFT, 1.);
                }
            }
        }
        b.hud
            .text(name, b.origin + center + vec2(20., 5.5), 16., SOFT, false);
        x += width[i] + gap;
    }
}

/// The opened quest ticket shows one district without a route overlay.
pub(in crate::flight) fn postcard(h: &mut Hud, origin: Vec2, size: Vec2, place: Place) {
    let mut b = Print {
        hud: h,
        origin,
        unit: 1.,
    };
    city::draw(&mut b, size, true);
    let ratio = if place == Place::Aviary {
        0.0077
    } else {
        0.0094
    };
    let unit = (size.y * ratio).min(size.x / 194.);
    let at = vec2(0.477, 0.84) * size;
    b.glow(
        at - Vec2::Y * size.y * 0.25,
        size * vec2(0.31, 0.41),
        DARK,
        0.67,
    );
    landmarks::draw(&mut b.inset(at, unit), place, false);
    for i in 1..=7 {
        let t = i as f32 / 8.;
        let width = unit * (44. - t * 30.);
        let point = at + vec2((i % 3) as f32 * 11. - 11., size.y * (0.023 + t * 0.129));
        b.triangle(
            [
                point - Vec2::X * width,
                point + Vec2::X * width,
                point + Vec2::Y * 2.4,
            ],
            if i % 3 == 0 { JADE } else { GOLD },
            0.56 * (1. - t),
        );
    }
}

pub(in crate::flight) fn draw(
    h: &mut Hud,
    origin: Vec2,
    size: Vec2,
    p: Progress,
    selected: Place,
    tracked: Option<Place>,
    hover: Option<Place>,
) {
    let map = Layout::new(size);
    let mut b = Print {
        hud: h,
        origin,
        unit: 1.,
    };
    city::draw(&mut b, map.field, false);
    paths(&mut b, &map, p);
    for place in PLACES {
        let hidden = place == Place::Opera && route(p, Place::Opera) == Route::Later;
        let at = map.at(place);
        landmarks::draw(&mut b.inset(at, map.unit), place, hidden);
        label(
            &mut b,
            at,
            name(p, place),
            map.em,
            place == selected,
            Some(place) == hover,
        );
        let dx = if Some(p.place) == tracked { 12. } else { 0. };
        if place == p.place {
            here(&mut b, at - Vec2::X * dx);
        }
        if Some(place) == tracked {
            flag(&mut b, at + Vec2::X * dx);
        } else if place != p.place {
            b.gem(at, 6.8, DARK, 1.);
            b.gem(at, 5., if hidden { SOFT } else { GOLD }, 1.);
            b.gem(at, 2.9, DARK, 1.);
        }
    }
    key(&mut b, map.field, tracked.is_some());
}

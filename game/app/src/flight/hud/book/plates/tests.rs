use super::*;
use crate::flight::Result;

// Compare the actual HUD paper triangles. These tests use no display,
// content files, animation timer, input device or saved journey.
fn imprint(h: &Hud, at: Vec2, size: Vec2) -> Vec<([f32; 2], [u8; 4])> {
    assert!(!h.vertices.is_empty() && h.vertices.len() < 25_000);
    h.vertices
        .iter()
        .map(|v| {
            let position = (Vec2::from(v.p) * vec2(0.5, -0.5) + Vec2::splat(0.5)) * h.size - at;
            assert!(
                position.min_element() >= 0. && (size - position).min_element() >= 0.,
                "Point {position:?} outside {size:?}"
            );
            (v.p, v.rgba)
        })
        .collect()
}

#[test]
fn each_species_slot_and_curve_has_a_visible_consequence() -> Result<()> {
    let mut hud = Hud::new()?;
    let origin = vec2(410., 120.);
    for size in [
        vec2(454., 264.),
        vec2(532., 277.),
        vec2(850., 290.),
        vec2(994., 277.),
    ] {
        let mut flock = |groups, selected| {
            hud.vertices.clear();
            colony(&mut hud, origin, size, groups, selected);
            imprint(&hud, origin, size)
        };
        let plain = flock([Species::Starling; 3], 0);
        for selected in 0..3 {
            let mut mixed = [Species::Starling; 3];
            mixed[selected] = Species::Beetle;
            let same = flock([Species::Starling; 3], selected);
            let beetles = flock(mixed, selected);
            mixed[selected] = Species::Spider;
            let spiders = flock(mixed, selected);
            assert!(same != beetles && spiders != beetles && spiders != same);
            assert_eq!(same == plain, selected == 0);
        }
        let mut plate = |i, tight| {
            hud.vertices.clear();
            technique(&mut hud, origin, size, i, tight);
            imprint(&hud, origin, size)
        };
        let set: Vec<_> = (0..6).map(|i| plate(i, false)).collect();
        for (i, art) in set.iter().enumerate() {
            assert!(!set[..i].contains(art));
            assert_eq!(art != &plate(i, true), i == 4);
        }
    }
    Ok(())
}

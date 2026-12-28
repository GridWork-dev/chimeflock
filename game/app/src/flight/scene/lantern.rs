//! Twin paper lanterns mark the live opening. A single folded point on
//! the entry face signals the turn. Only the scored paper flashes jade.
use super::{Material, Mesh, TAU, Vec3, vec3};
use crate::flight::{guidance::Waymark, wayfinding};
use cf_gameplay::flight::{
    Chime, HOOP_RADIUS,
    journey::Place,
    lantern::{FINISH_RADIUS, Run},
};

const HONEY: u32 = 0xffbd4c;
const SILK: u32 = 0xea3923;
const LIGHT: u32 = 0xffe8a8;
const JADE: u32 = 0x6adfc8;
const OXBLOOD: u32 = 0x731625;

/// `mark` runs on the run's own clock. The live gate and the finish seal
/// are the course, so Off keeps them lit and only stills their pulse. The
/// hanging lanterns and tassels sway on the scene clock at every level.
pub(super) fn draw(m: &mut Mesh, run: &Run, quiet: bool, mark: Waymark) {
    let previous = m.material;
    let sway = if quiet { 0. } else { run.age };
    m.material = Material::Chime;
    if let Some(active) = run.gate(run.next) {
        let after = run.gate(run.next + 1);
        let to = after.map_or_else(|| run.finish(), |g| g.center);
        m.hoop(|m| {
            opening(m, active, run.next, sway, mark);
            wayfinding::vane(m, active.center, active.normal, HOOP_RADIUS, to, mark);
            if let Some(next) = after {
                slips(m, next, 0xb78b83, 0.55 * mark.route());
            }
        });
    } else if run.landing() {
        seal(m, run, sway, mark);
    }
    if let Some(i) = run.next.checked_sub(1)
        && let Some(gate) = run.gate(i)
    {
        if !run.complete() {
            wayfinding::trail(m, gate.center, run.target(), gate.normal, mark);
        }
        if run.flash() > 0. {
            m.hoop(|m| {
                if quiet {
                    slips(m, gate, JADE, 1.);
                } else {
                    burst(m, gate, run.flash());
                }
            });
        }
    } else if let Some(first) = run.gate(0) {
        let start = run.place.spawn(false).0 + Vec3::Y * 1.16;
        wayfinding::trail(m, start, first.center, Vec3::NEG_Z, mark);
    }
    m.material = previous;
}

fn spoke(g: Chime, a: f32) -> Vec3 {
    g.normal.cross(Vec3::Y) * a.cos() + Vec3::Y * a.sin()
}

// Four short slips suggest the far opening. In quiet mode the same
// cuts in jade acknowledge the crossing without a moving particle burst.
fn slips(m: &mut Mesh, gate: Chime, dye: u32, strength: f32) {
    if strength <= 0. {
        return;
    }
    for i in 0..4 {
        let angle = i as f32 * TAU / 4.;
        let a = spoke(gate, angle - 0.14);
        let b = spoke(gate, angle + 0.14);
        let p = gate.center + a * (HOOP_RADIUS + 0.03);
        let q = gate.center + b * (HOOP_RADIUS + 0.03);
        m.quad(
            p,
            q,
            q + b * (0.12 * strength),
            p + a * (0.12 * strength),
            dye,
            0.84 * strength,
        );
    }
}

// A dark outer lip keeps the aperture clear against bright shop signs.
// The live gate is the course and stays lit at every level. Its pulse
// calls the next opening, so it runs on the mark. The lanterns on its
// posts sway on the scene clock.
fn opening(m: &mut Mesh, gate: Chime, index: usize, sway: f32, mark: Waymark) {
    let t = mark.clock();
    let center = gate.center;
    let depth = gate.normal * 0.052;
    for i in 0..64 {
        let angle = i as f32 * TAU / 64.;
        let a = spoke(gate, angle);
        let b = spoke(gate, angle + TAU / 64.);
        let x = center + a * (HOOP_RADIUS + 0.004);
        let y = center + b * (HOOP_RADIUS + 0.004);
        let glow = 1.45 + 0.73 * (3. * angle - t * 5.).cos().max(0.);
        m.quad(x - depth, x + depth, y + depth, y - depth, LIGHT, glow);
        for (offset, light) in [(depth, 0.54), (-depth, 1.)] {
            let p = x + offset;
            let q = y + offset;
            m.quad(p, q, q + b * 0.125, p + a * 0.125, HONEY, glow * light);
            m.quad(
                p + a * 0.125,
                q + b * 0.125,
                q + b * 0.222,
                p + a * 0.222,
                0x241532,
                0.34,
            );
        }
    }
    let across = gate.normal.cross(Vec3::Y);
    for sign in [-1., 1.] {
        let high = center + across * sign * 2.14 + Vec3::Y * 0.69;
        let post = center + across * sign * 2.62 + Vec3::Y * 0.82;
        m.beam(high, post, 0.052, HONEY, 1.);
        let p = post - Vec3::Y * 0.62 + gate.normal * 0.11 * (sway * 3.5 + sign).sin();
        m.tube(post, p, 0.019, 0.019, 5, HONEY, 0.9);
        lantern(m, p, sway + sign, mark, sign, b'1' + index as u8);
    }
}

// The folded face carries the gate's numeral in the same print as the city.
// Its glow pulses with the live gate, on the mark. Its tassel sways.
fn lantern(m: &mut Mesh, p: Vec3, sway: f32, mark: Waymark, phase: f32, code: u8) {
    let y = Vec3::Y;
    let pulse = 1.35 + 0.18 * ((mark.clock() + phase) * 4.3).sin();
    let rib = |i: usize| {
        let angle = (i as f32 - 0.5) * TAU / 6.;
        vec3(angle.sin(), 0., angle.cos())
    };
    let h = y * 0.27;
    for i in 0..6 {
        let (a, b) = (rib(i), rib(i + 1));
        let (left, right) = (p + a * 0.307, p + b * 0.307);
        m.letter(
            [left + h, right + h, right - h, left - h],
            SILK,
            pulse,
            code,
            [0, 255],
        );
        for s in [-1., 1.] {
            let tip = p + y * s * 0.415;
            m.quad(
                left + h * s,
                right + h * s,
                tip + b * 0.166,
                tip + a * 0.166,
                HONEY,
                1.21,
            );
        }
    }
    for s in [-1., 1.] {
        let tip = p + y * s * 0.415;
        m.tube(tip, tip + y * s * 0.068, 0.18, 0.18, 6, OXBLOOD, 0.82);
        m.tube(
            tip + y * s * 0.068,
            tip + y * s * 0.098,
            0.14,
            0.097,
            6,
            LIGHT,
            1.08,
        );
    }
    let mut knot = p - y * 0.512;
    for i in 0..5 {
        let d = i as f32 * 0.51 + sway * 4.6;
        let end = knot + vec3(0.052 * d.cos(), -0.144, 0.019 * d.sin());
        let c = if i == 2 { LIGHT } else { SILK };
        m.tube(knot, end, 0.046, 0.062, 5, c, 1.);
        knot = end;
    }
}

// A spent gate sheds a few jade folds at its own circumference. The
// outgoing silk carries the turn, leaving the next gate exclusively gold.
fn burst(m: &mut Mesh, gate: Chime, life: f32) {
    let age = 1. - life;
    for j in 0..12 {
        let phase = j as f32 * TAU / 12.;
        let d = spoke(gate, phase + age * 0.51);
        let side = d.cross(gate.normal);
        let p = gate.center
            + d * (HOOP_RADIUS + 0.21 + age * (1.19 + 0.3 * (phase * 13.).cos()))
            + gate.normal * age * (0.8 + (phase * 7.).sin());
        let tip = (d * 0.19 + gate.normal * 0.24) * life;
        let w = side * 0.067 * life;
        m.quad(
            p - tip,
            p + w,
            p + tip,
            p - w,
            if j % 3 == 0 { LIGHT } else { JADE },
            1.46 * life,
        );
    }
}

// The final stamp lies flat under the running feet. Its petals only turn
// jade when the last group has joined and the run's time is frozen.
// The seal is the course, so Off keeps it lit. Its pulse calls the
// landing, so it runs on the mark.
fn seal(m: &mut Mesh, run: &Run, sway: f32, mark: Waymark) {
    let t = mark.clock();
    // Clear the raised coping around the canal without lifting the street seal.
    let p = run.finish().with_y(if run.place == Place::Canal {
        0.125
    } else {
        0.035
    });
    let main = if run.complete() { JADE } else { HONEY };
    let radial = |a: f32| vec3(a.cos(), 0., a.sin());
    for i in 0..72 {
        let phase = i as f32 * TAU / 72.;
        let d = radial(phase);
        let e = radial(phase + TAU / 72.);
        let wave = (phase * 3. - t * 3.).cos().max(0.);
        let glow = 1.3 + 0.64 * wave;
        let a = p + d * FINISH_RADIUS;
        let b = p + e * FINISH_RADIUS;
        m.quad(a, b, b - e * 0.127, a - d * 0.127, main, glow);
        if i % 6 < 4 {
            m.quad(
                a - d * 0.23,
                b - e * 0.23,
                b - e * 0.277,
                a - d * 0.277,
                main,
                glow,
            );
        }
        if i % 3 == 0 {
            let c = p + d * 2.28;
            let across = d.cross(Vec3::Y) * 0.121;
            let len = if i % 6 == 0 { 0.677 } else { 0.354 };
            m.quad(c - across, c + d * len, c + across, c - d * len, main, glow);
        }
        if i % 2 == 0 {
            let h = Vec3::Y * (0.21 + 0.37 * wave);
            let base = d.cross(Vec3::Y) * 0.063;
            m.tri(a - base, a + h, a + base, main, glow);
        }
    }
    if let Some(last) = run.gate(run.next.saturating_sub(1)) {
        let across = (run.finish() - last.center).cross(Vec3::Y).normalize();
        for sign in [-1., 1.] {
            let anchor = p + across * sign * FINISH_RADIUS + Vec3::Y * 1.59;
            // Nothing solid keeps the lens out of these two.
            m.hanging(|m| lantern(m, anchor, sway + sign, mark, sign, b'*'));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::mesh::Vertex;
    use cf_gameplay::flight::{
        journey::{Journey, Progress},
        lantern::rehearsal::Pilot,
    };

    // Full guidance on the run's clock, as the scene passes it.
    fn on(run: &Run, quiet: bool) -> Waymark {
        Waymark::default().timed(run.age).stilled(quiet)
    }

    // Draw a run at one level and age, as the scene would.
    fn frame(run: &Run, level: crate::flight::guidance::Level, age: f32) -> Mesh {
        let mut run = run.clone();
        run.age = age;
        let mut m = Mesh::default();
        draw(&mut m, &run, false, Waymark::new(level, false, age));
        m
    }

    #[test]
    fn with_guidance_off_the_finish_seal_stays_but_its_pulse_rests() {
        use crate::flight::guidance::Level;
        for place in [Place::Street, Place::Canal] {
            let mut run = Run::new(place);
            run.next = run.count();
            assert!(run.landing());
            let glow = |m: &Mesh| {
                m.vertices
                    .iter()
                    .map(|v| v.glow.to_bits())
                    .collect::<Vec<_>>()
            };
            let (a, b) = (frame(&run, Level::Off, 0.1), frame(&run, Level::Off, 1.6));
            assert!(!a.vertices.is_empty());
            // The seal holds its glow. The lanterns beside it keep swaying.
            assert_eq!(glow(&a), glow(&b));
            assert_ne!(
                bytemuck::cast_slice::<_, u8>(&a.vertices),
                bytemuck::cast_slice::<_, u8>(&b.vertices)
            );
            assert_ne!(
                glow(&frame(&run, Level::Light, 0.1)),
                glow(&frame(&run, Level::Light, 1.6))
            );
        }
    }

    #[test]
    fn every_lantern_of_a_run_fades_before_the_lens_is_inside_it() {
        use crate::flight::guidance::Level;
        for place in [Place::Street, Place::Canal] {
            let mut run = Run::new(place);
            for next in 0..=run.count() {
                run.next = next;
                let m = frame(&run, Level::Full, 0.4);
                // The petals and marks on the ground lie below the lens.
                let raised = |f: &&[Vertex]| f[0].glow >= 1. && f[0].position[1] > 1.;
                let faces: Vec<_> = m.vertices.chunks_exact(3).filter(raised).collect();
                assert!(!faces.is_empty(), "{place:?} {next}");
                assert!(
                    faces.iter().all(|f| f[0].impression[3] != 0),
                    "{place:?} gate {next} has a lantern that never fades"
                );
            }
        }
    }

    // Scenery motion never depends on the guidance level. Every vertex
    // position drawn at Off is also drawn at Full at the same moment.
    // Off only removes marks and rests their pulse. The finish seal's
    // petals rise with its pulse, which is guidance, so the disc on the
    // ground is left out; its hanging lanterns are checked.
    #[test]
    fn lanterns_and_tassels_move_the_same_at_off_and_full() {
        use crate::flight::guidance::Level;
        use std::collections::HashMap;
        for place in [Place::Street, Place::Canal] {
            let mut run = Run::new(place);
            for next in 0..=run.count() {
                run.next = next;
                for age in [0.35, 1.2, 2.7] {
                    let mut full: HashMap<[u32; 3], i32> = HashMap::new();
                    for v in frame(&run, Level::Full, age).vertices {
                        *full.entry(v.position.map(f32::to_bits)).or_default() += 1;
                    }
                    let ground = run.finish().y + 0.9;
                    let disc =
                        |v: &crate::flight::mesh::Vertex| run.landing() && v.position[1] < ground;
                    for v in frame(&run, Level::Off, age).vertices {
                        if disc(&v) {
                            continue;
                        }
                        let left = full.entry(v.position.map(f32::to_bits)).or_default();
                        *left -= 1;
                        assert!(
                            *left >= 0,
                            "{place:?} gate {next} at {age}: Off moved a vertex"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn quiet_holds_the_lanterns_and_seal_still_at_every_turn() {
        for place in [Place::Street, Place::Canal] {
            let mut run = Run::new(place);
            for next in 0..=run.count() {
                run.next = next;
                let mut a = Mesh::default();
                let mut b = Mesh::default();
                run.age = 0.1;
                draw(&mut a, &run, true, on(&run, true));
                run.age = 1.6;
                draw(&mut b, &run, true, on(&run, true));
                assert!(!a.vertices.is_empty());
                assert!(
                    bytemuck::cast_slice::<_, u8>(&a.vertices)
                        == bytemuck::cast_slice::<_, u8>(&b.vertices),
                    "{place:?} at {next}"
                );
            }
        }
    }

    #[test]
    fn the_jade_burst_stays_at_the_scored_rim_and_out_of_the_lane() {
        for place in [Place::Street, Place::Canal] {
            let run = Run::new(place);
            assert!(run.count() > 0);
            for i in 0..run.count() {
                let Some(gate) = run.gate(i) else { continue };
                for life in [1., 0.65, 0.35, 0.05] {
                    let mut m = Mesh::default();
                    burst(&mut m, gate, life);
                    assert!(!m.vertices.is_empty());
                    for v in m.vertices {
                        let delta = Vec3::from(v.position) - gate.center;
                        let depth = delta.dot(gate.normal);
                        assert!(depth.abs() < 2.);
                        assert!((delta - gate.normal * depth).length() >= HOOP_RADIUS);
                    }
                }
            }
        }
    }

    #[test]
    fn both_routes_keep_the_scored_opening_clear_through_the_burst() {
        for place in [Place::Street, Place::Canal] {
            let (_, mut game) = Journey::resume(Progress {
                place,
                ..Default::default()
            });
            let mut run = Run::new(place);
            let mut pilot = Pilot::default();
            for tick in 0..1440 {
                let input = pilot.input(&run, &game);
                let event = run.step(&mut game, input);
                if tick % 17 != 0 && event.rings == 0 && !event.complete {
                    continue;
                }
                for quiet in [false, true] {
                    let mut m = Mesh::default();
                    draw(&mut m, &run, quiet, on(&run, quiet));
                    assert!(m.material == Material::Timber);
                    assert!((720..6300).contains(&m.vertices.len()));
                    let mut rim = 0;
                    let gate = run.gate(run.next);
                    for v in m.vertices {
                        let point = Vec3::from_array(v.position);
                        assert!(point.is_finite());
                        if let Some(g) = gate {
                            let d = point - g.center;
                            if d.dot(g.normal).abs() < 0.08 {
                                assert!(
                                    d.length() >= HOOP_RADIUS - 0.01,
                                    "{place:?} gate {} blocked at {point:?}",
                                    run.next
                                );
                                rim += usize::from(d.length() < HOOP_RADIUS + 0.01);
                            }
                        }
                    }
                    if gate.is_some() {
                        assert!(rim >= 64);
                    }
                }
                if event.complete {
                    break;
                }
            }
            assert!(run.complete());
        }
    }
}

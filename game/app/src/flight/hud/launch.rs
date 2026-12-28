//! One set of prompts for the physical controls, across every flight mode.
//! A binding can move the spare recall button without changing the gesture.
use super::{DARK, GOLD, Hud, SOFT, Session, WHITE, paper::JADE};
use crate::flight::guidance::prompt::Strip;
#[cfg(test)]
use cf_gameplay::flight::Species;
use glam::vec2;

pub(in crate::flight) struct FlightKeys {
    pub grip: &'static str,
    pub group: &'static str,
    pub call: String,
    pub strike: String,
    pub steer: String,
    pub focus: &'static str,
    pub rise: &'static str,
    pub dive: &'static str,
    pub land: &'static str,
    pub altitude: String,
}

impl FlightKeys {
    pub fn new(s: &Session) -> Self {
        let k = s.keys;
        let rise = if s.pad { k.pad_name(0) } else { k.key_name(5) };
        let dive = if s.pad { "LT" } else { k.key_name(6) };
        Self {
            grip: if s.pad { "RT" } else { k.key_name(4) },
            group: if s.pad { k.pad_name(3) } else { k.key_name(9) },
            call: if s.pad {
                k.recall_pad_name().to_owned()
            } else {
                format!("Right click / {}", k.recall_key().1)
            },
            strike: if s.pad {
                k.pad_name(2).to_owned()
            } else {
                format!("Left click / {}", k.key_name(8))
            },
            steer: if s.pad {
                "LS".to_owned()
            } else {
                k.movement_label()
            },
            focus: if s.pad { "R3" } else { "Tab" },
            rise,
            dive,
            land: if s.pad { k.pad_name(1) } else { k.key_name(7) },
            altitude: if !s.mouse_aim() {
                format!("{rise} / {dive}")
            } else if s.pad {
                "Right stick".to_owned()
            } else {
                "Mouse".to_owned()
            },
        }
    }

    pub fn hover_or_height(&self, s: &Session) -> (&str, &str) {
        if s.mouse_aim() {
            (if s.pad { "L3" } else { s.keys.pace_key().1 }, "Hover")
        } else {
            self.height()
        }
    }
    pub fn takeoff(&self) -> (&str, &str) {
        (self.grip, "Tap to fly or hold for speed")
    }
    pub fn recall(&self) -> (&str, &str) {
        (&self.call, "Recall")
    }
    pub fn height(&self) -> (&str, &str) {
        (&self.altitude, "Climb / dive")
    }
}

impl Hud {
    /// Draw a control strip decided in guidance.
    pub(super) fn strip(&mut self, decide: impl FnOnce(&mut Strip)) {
        let mut strip = Strip::default();
        decide(&mut strip);
        self.hints(&strip.pairs());
    }

    pub(super) fn charge_wings(&mut self, wind: f32) {
        let ready = wind >= 1.;
        // Keep the gauge in the gap between the notice band and hint baseline.
        let at = vec2(0.5 * self.size.x, self.size.y - 65.);
        // The two folds open together. At full speed, the gold knot opens
        // into an ivory eye and both outer tips lift, even in grayscale.
        let ink = if ready { JADE } else { GOLD };
        let span = 94.;
        let fill = 8. + wind * (span - 8.);
        self.box_at(at.x - span, at.y - 1., span * 2., 2., SOFT, 0.42);
        for side in [-1.0_f32, 1.] {
            let p = |x, y| at + vec2(side * x, y);
            self.fold(
                [p(5., 0.), p(fill * 0.56 + 2., -2.6), p(fill, 0.), p(8., 3.)],
                [WHITE, ink],
                1.,
            );
            if ready {
                self.fold(
                    [p(69., 0.), p(82., -5.), p(98., -8.), p(88., -3.)],
                    [ink, WHITE],
                    1.,
                );
            }
        }
        self.diamond(at, 9., DARK, 0.95);
        self.diamond(at, 7.3, ink, 1.);
        self.diamond(at, 5., DARK, 1.);
        if ready {
            self.diamond(at, 3.6, WHITE, 1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::feedback::letters;
    use super::*;
    use crate::flight::{Result, gesture::Style};
    use cf_gameplay::flight::{
        HZ,
        ceremony::{Lesson, Phase},
        journey::{PERCH, Place, Progress},
    };
    use gilrs::Button;
    use winit::keyboard::KeyCode as Key;

    fn prompts(hud: &mut Hud, s: &mut Session) -> String {
        let (p, v) = s.advance(1. / f64::from(HZ), 4. / 3., |_, _, _| {});
        hud.draw(s, p, v, true, false);
        letters(hud, hud.size.y - 49. ..hud.size.y)
    }

    #[test]
    fn long_bindings_keep_the_last_prompt_on_its_plate() -> Result<()> {
        let mut hud = Hud::new()?;
        hud.size = vec2(960., 720.);
        // Push just past the cutoff at 12 em, regardless of the system font.
        let key = "Option Shift Space Ctrl";
        let mut action = String::from("Move");
        let key_width = hud.keycap_width(key, 11.) + 8.;
        while 4. * (key_width + hud.width(&action, 12., false)) + 24. <= 901. {
            action.push('m');
        }
        hud.hints(&[(key, action.as_str()); 4]);
        assert_eq!(letters(&hud, 640. ..720.).matches(&action).count(), 4);
        let last = hud.vertices.last_chunk::<6>().ok_or("Missing last label")?;
        let em =
            (last[1].p[0] - last[0].p[0]) * 480. * super::super::EM / super::super::CELL as f32;
        let slot = (896. - 24.) * 0.25 - key_width;
        assert!((hud.width(&action, em, false) - slot).abs() < 0.01);
        assert!((10. ..11.95).contains(&em), "{em}");
        assert!((last[1].p[0] + 1.) * 480. < 942.);
        Ok(())
    }

    #[test]
    fn the_timed_call_moves_the_active_binding_beside_the_mask_once() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            ..Progress::default()
        });
        assert!(s.keys.bind_key(9, Key::KeyK));
        assert_ne!(s.keys.recall_key().1, "K");
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
        for _ in 0..360 {
            s.advance(1. / f64::from(HZ), 4. / 3., |_, _, _| {});
            if s.night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .is_some_and(|o| o.release_now())
            {
                break;
            }
        }
        let (p, v) = s.advance(0., 4. / 3., |_, _, _| {});
        let call = format!("Rightclick/{}", s.keys.recall_key().1);
        hud.draw(&s, p, v, true, false);
        let center = letters(&hud, 150. ..600.);
        assert!(
            center.contains(&call),
            "Missing {call} near the mask: {center}"
        );
        assert_eq!(letters(&hud, 0. ..720.).matches(&call).count(), 1);
        s.pad = true;
        assert!(s.keys.bind_pad(3, Button::LeftTrigger));
        s.options.steady = true;
        s.options.effects.particles = false;
        hud.draw(&s, p, v, true, false);
        assert!(letters(&hud, 150. ..600.).contains("RB"));
        s.options.guidance = crate::flight::guidance::Level::Light;
        hud.draw(&s, p, v, true, false);
        assert!(letters(&hud, 150. ..720.).is_empty());
        s.hidden = true;
        hud.draw(&s, p, v, true, false);
        assert!(letters(&hud, 0. ..720.).is_empty());
        Ok(())
    }

    #[test]
    fn a_held_launch_waits_for_the_sweep_and_defers_to_an_active_graze() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            lesson: Lesson::Sweep,
            ..Progress::default()
        });
        s.key(Key::ShiftLeft, true);
        let mut crossed = false;
        for _ in 0..25 {
            let (p, v) = s.advance(0.1, 4. / 3., |_, _, _| {});
            hud.draw(&s, p, v, true, false);
            let center = letters(&hud, 150. ..600.);
            let o = s
                .night
                .as_mut()
                .and_then(|n| n.ox.as_mut())
                .ok_or("No Ox")?;
            if o.phase == Phase::Sweep {
                assert!(center.contains("ShiftRelease"), "{center}");
                let margin = letters(&hud, 666. ..720.);
                assert!(margin.contains("Rightclick/KCancel"), "{margin}");
                assert!(!margin.contains("ShiftRelease"), "{margin}");
                let at = vec2(hud.size.x * 0.5, hud.size.y - 65.);
                for side in [-1., 1.] {
                    let tip = at + vec2(side * 98., -8.);
                    assert!(hud.vertices.iter().any(|v| {
                        let pos = vec2(1. + v.p[0], 1. - v.p[1]) * 0.5 * hud.size;
                        pos.distance(tip) < 0.01
                    }));
                }
                o.loose = 0.2;
                hud.draw(&s, p, v, true, false);
                assert!(!letters(&hud, 150. ..600.).contains("ShiftRelease"));
                crossed = true;
                break;
            }
            assert!(!center.contains("ShiftRelease"));
        }
        assert!(crossed);
        Ok(())
    }

    #[test]
    fn controller_menu_and_inspection_offer_only_live_buttons() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.front();
        s.pad = true;
        let (p, v) = s.advance(0., 4. / 3., |_, _, _| {});
        hud.draw(&s, p, v, false, false);
        let rows = letters(&hud, 160. ..590.);
        assert!(!rows.contains("Freeflight1"), "{rows}");
        assert!(!rows.contains("SoundcheckO"), "{rows}");
        s.resume_journey(Progress::default());
        s.pause(true);
        hud.draw(&s, p, v, false, false);
        let pause = letters(&hud, 160. ..590.);
        assert!(pause.contains("ResumeStart"), "{pause}");
        s.key(Key::KeyI, true);
        s.pad = true;
        hud.draw(&s, p, v, false, false);
        let inspect = letters(&hud, 0. ..124.);
        assert!(!inspect.contains("BGlow"), "{inspect}");
        Ok(())
    }

    #[test]
    fn a_perch_identifies_both_species_before_committing_a_swap() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.resume_journey(Progress {
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            trusted: true,
            groups: [Species::Beetle, Species::Starling, Species::Starling],
            ..Progress::default()
        });
        let (mut p, v) = s.advance(0., 4. / 3., |_, _, _| {});
        p.feet = PERCH;
        for (index, change) in [(0, "beetlesforstarlings"), (2, "starlingsforbeetles")] {
            s.night.as_mut().ok_or("Missing the Aviary")?.group = index;
            hud.draw(&s, p, v, true, false);
            let line = letters(&hud, 660. ..720.);
            assert!(line.contains(change), "{line}");
        }
        Ok(())
    }

    #[test]
    fn an_interrupt_changes_the_turn_cue_even_with_motion_off() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            lesson: Lesson::Sweep,
            ..Progress::default()
        });
        s.options.steady = true;
        let (p, v) = s.advance(0., 4. / 3., |_, _, _| {});
        for phase in [Phase::Pivot, Phase::Sweep] {
            for (stop, word) in [(false, "WIDETURN"), (true, "INSIDETURN")] {
                let o = s
                    .night
                    .as_mut()
                    .and_then(|n| n.ox.as_mut())
                    .ok_or("Missing the Ox")?;
                o.phase = phase;
                o.interrupted = stop;
                hud.draw(&s, p, v, true, false);
                let header = letters(&hud, 0. ..130.);
                assert!(header.contains(word), "{header}");
            }
        }
        Ok(())
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn all_six_timed_studies_show_the_actual_tick_when_scrubbing() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.key(Key::KeyI, true);
        let (p, v) = s.advance(0., 4. / 3., |_, _, _| {});
        for (index, last) in [
            (3, 305),
            (11, 886),
            (12, 876),
            (13, 367),
            (14, 173),
            (15, 285),
        ] {
            let i = s.inspect.as_mut().ok_or("Missing inspection")?;
            i.cycle(index - i.subject as i32);
            let shift = last - i32::from(i.tick);
            i.nudge(shift);
            for at in [last, 0] {
                hud.draw(&s, p, v, false, false);
                let counter = letters(&hud, 650. ..700.);
                assert!(
                    counter.contains(&format!("{at:03}of{last}")),
                    "study {index}: {counter}"
                );
                s.inspect.as_mut().ok_or("Lost inspection")?.nudge(1);
            }
        }
        Ok(())
    }

    #[test]
    fn the_charge_knot_clears_the_notice_and_keycaps() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.key(Key::ShiftLeft, true);
        s.advance(0.04, 4. / 3., |_, _, _| {});
        assert!(s.gesture.charging());
        s.tell("Hold for speed");
        hud.charge_wings(1.);
        let y = |v: &super::super::Ink| (1. - v.p[1]) * 360.;
        let top = hud.vertices.iter().map(y).fold(f32::INFINITY, f32::min);
        let bottom = hud.vertices.iter().map(y).fold(0., f32::max);
        hud.vertices.clear();
        hud.hints(&[("Shift", "Launch")]);
        // Test even the two units of overscan used for antialiasing.
        assert!(bottom < y(&hud.vertices[0]));
        hud.vertices.clear();
        hud.notice(&s);
        assert!(y(&hud.vertices[4]) < top);
        Ok(())
    }

    #[test]
    fn a_full_draw_opens_both_wings_without_relying_on_color() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.options.steady = true;
        s.key(Key::ShiftLeft, true);
        let mut filled = vec![];
        for _ in 0..2 {
            let (p, v) = s.advance(1. / f64::from(HZ), 4. / 3., |_, _, _| {});
            hud.draw(&s, p, v, false, false);
            // Within the charge strip only count full-opacity vertices.
            let width = hud
                .vertices
                .iter()
                .filter(|v| {
                    let dy = (1. + v.p[1]) * 360.;
                    (56. ..74.).contains(&dy) && v.rgba[3] == 255
                })
                .map(|v| v.p[0] * 480.)
                .fold([f32::MAX, f32::MIN], |[a, b], x| [a.min(x), b.max(x)]);
            filled.push(width);
            for _ in 0..5 {
                s.advance(0.1, 4. / 3., |_, _, _| {});
            }
        }
        for [a, b] in &filled {
            assert!((a + b).abs() < 0.1, "uneven wings {filled:?}");
        }
        assert!(filled[0][1] < 24. && filled[1][1] > 74., "{filled:?}");
        Ok(())
    }

    #[test]
    fn a_charge_becomes_a_call_in_every_launch_mode() -> Result<()> {
        let mut hud = Hud::new()?;
        for open in [
            |s: &mut Session| s.resume_journey(Default::default()),
            |s: &mut Session| s.start_run(Place::Street),
            |s: &mut Session| s.start_run(Place::Canal),
            |s: &mut Session| s.key(Key::Digit1, true),
            |s: &mut Session| s.key(Key::Digit2, true),
            |s: &mut Session| s.compare(Style::Launch),
        ] {
            let mut s = Session::default();
            open(&mut s);
            s.key(Key::ShiftLeft, true);
            let winding = prompts(&mut hud, &mut s);
            assert!(winding.contains("ShiftHoldforspeed"), "{winding}");
            if s.practice.is_some() {
                assert_eq!(winding, "ShiftHoldforspeed,releasetofly");
            } else {
                assert!(winding.contains("Rightclick/KCancel"), "{winding}");
            }
            for _ in 0..5 {
                s.advance(0.1, 4. / 3., |_, _, _| {});
            }
            let ready = prompts(&mut hud, &mut s);
            assert!(ready.contains("ShiftReleasetolaunch"), "{ready}");
            s.options.guidance = crate::flight::guidance::Level::Light;
            assert!(prompts(&mut hud, &mut s).is_empty());
            s.options.guidance = crate::flight::guidance::Level::Full;
            s.key(Key::ShiftLeft, false);
            let mut flying = prompts(&mut hud, &mut s);
            if s.practice.is_some() {
                // A call in the opening arc cannot play the practice bell.
                assert_eq!(flying, "MouseAimpastthebell");
                assert!(letters(&hud, 0. ..115.).contains("flockroomtotrail"));
                for _ in 0..HZ as usize {
                    flying = prompts(&mut hud, &mut s);
                    if flying.contains("Recall") {
                        break;
                    }
                }
                let d = &s.practice.as_ref().ok_or("Lost the practice bell")?.drill;
                assert!(!s.game.opening() && d.is_set_up(s.game.pose));
            }
            assert!(flying.contains("Rightclick/KRecall"), "{flying}");
            assert!(!flying.contains("Release"), "{flying}");
        }
        Ok(())
    }

    #[test]
    fn other_comparisons_keep_their_own_gestures() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.compare(Style::Carry);
        let carry = prompts(&mut hud, &mut s);
        assert!(
            carry.contains("ShiftHoldtofly") && carry.contains("ReleaseSurgeandrecall"),
            "{carry}"
        );
        s.compare(Style::Wingbeat);
        s.pad = true;
        assert!(s.keys.bind_pad(3, Button::LeftTrigger));
        let beat = prompts(&mut hud, &mut s);
        assert!(
            beat.contains("RTTaptofly") && beat.contains("RBRecall"),
            "{beat}"
        );
        Ok(())
    }

    #[test]
    fn remapping_the_grip_or_group_button_keeps_recall_distinct() {
        let mut s = Session::default();
        assert!(s.keys.bind_key(4, Key::KeyK));
        let keyboard = FlightKeys::new(&s);
        assert_eq!(keyboard.grip, "K");
        assert_ne!(keyboard.call, "Right click / K");
        assert_eq!(keyboard.altitude, "Mouse");
        s.pad = true;
        assert_eq!(FlightKeys::new(&s).call, "LB");
        assert!(s.keys.bind_pad(3, Button::LeftTrigger));
        let pad = FlightKeys::new(&s);
        assert_eq!(
            (pad.grip, pad.call.as_str(), pad.altitude.as_str()),
            ("RT", "RB", "Right stick")
        );
        s.records.free_look = true;
        assert_eq!(FlightKeys::new(&s).altitude, "A / LT");
        s.pad = false;
        assert_eq!(FlightKeys::new(&s).altitude, "Space / C");
    }
}

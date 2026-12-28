//! A short route card before launch. In flight keep the line through the
//! opening clear and put the pace and upcoming turn on opposite banks.
use super::{FlightKeys, GOLD, Hud, LEFT, SOFT, Session, View, WHITE, district};
use cf_gameplay::flight::{HZ, Pose, journey::Place, lantern::Run};
use glam::vec2;

const JADE: u32 = 0x9bffdd;

fn clock(ticks: u32) -> String {
    let rate = HZ as u64;
    let ms = (u64::from(ticks) * 1000 + rate / 2) / rate;
    format!("{}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
}

pub(super) fn score(s: &Session, place: Place) -> String {
    s.records
        .time(place)
        .map_or_else(|| "Unrun".to_owned(), clock)
}

impl Hud {
    pub(super) fn course_card(&mut self, side: usize) {
        let y = self.size.y * 0.5 + 24.;
        let (name, count, line) = if side == 0 {
            (
                "Over the rooftops",
                "07   /   LANTERN STREET",
                "Climb above the float. Bank across the roofs.",
            )
        } else {
            (
                "Under the bridge",
                "08   /   SILK CANAL",
                "Skim under the span. Climb over the boats.",
            )
        };
        self.title(name, count, LEFT, y);
        for (i, text) in [
            line,
            "Slip through each gold ring in order.",
            "Recall and run through the final seal.",
            "The clock starts when you move.",
        ]
        .into_iter()
        .enumerate()
        {
            self.text(
                text,
                vec2(LEFT, y + 86. + i as f32 * 27.),
                16.,
                if i == 3 { GOLD } else { SOFT },
                false,
            );
        }
    }

    pub(super) fn trial(&mut self, s: &Session, run: &Run, p: Pose, v: View) {
        let done = run.complete();
        let target = run.target();
        let description = if done {
            if s.new_best {
                "Personal best"
            } else {
                "Run complete"
            }
        } else if run.landing() {
            if s.game.slipping() {
                "Call the flock home"
            } else {
                "Run through the seal"
            }
        } else if run.ticks == 0 {
            if run.place == Place::Canal {
                "Slip below the bridge"
            } else {
                "Climb over the float"
            }
        } else if !s.game.slipping() {
            "Slip through the ring"
        } else if target.y - p.center().y > 2.5 {
            "Climb to the gold ring"
        } else if p.center().y - target.y > 2.5 {
            "Dive to the gold ring"
        } else {
            "Follow the lanterns"
        };
        self.objective_field(
            self.width(description, 27., true)
                .max(22. * run.count() as f32 + 116.),
            123.,
        );
        let line = s.save_note.unwrap_or("");
        let status = s.save_note.is_some() || s.options.muted;
        self.status_field(
            self.width(line, 14., false).max(151.),
            if status {
                131.
            } else if s.prior_best.is_some() || run.ticks == 0 {
                106.
            } else {
                78.
            },
        );
        self.title(description, &district(run.place).to_uppercase(), 36., 39.);
        let right = self.size.x - 39.;
        let color = if done && s.new_best { JADE } else { WHITE };
        self.right(&clock(run.ticks), right, 62., 32., color);
        if let Some(t) = s.prior_best {
            let line = if done {
                let delta = t.abs_diff(run.ticks) as f32 / HZ;
                if t == run.ticks {
                    "Matched best".to_owned()
                } else if s.new_best {
                    format!("{delta:.3} s quicker")
                } else {
                    format!("{delta:.3} s off best")
                }
            } else {
                format!("Best    {}", clock(t))
            };
            self.right(&line, right, 91., 16., SOFT);
        } else if !done && run.ticks == 0 {
            self.right("Move to start", right, 91., 16., SOFT);
        }
        if let Some(note) = s.save_note {
            self.right(note, right, 116., 14., GOLD);
        } else {
            self.mute_mark(s, right, 116.);
        }
        for i in 0..run.count() {
            let here = vec2(42. + i as f32 * 22., 103.);
            if i < run.next {
                self.diamond(here, 5.6, JADE, 1.);
            } else if i == run.next {
                self.diamond(here, 6.8, GOLD, 1.);
                self.diamond(here, 4.4, super::DARK, 1.);
            } else {
                self.diamond(here, 3., SOFT, 0.72);
            }
        }
        let status = if run.landing() && !done {
            format!("{} of 3 home", s.game.home())
        } else {
            format!("{:02} / {:02}", run.next, run.count())
        };
        self.text(
            &status,
            vec2(54. + run.count() as f32 * 22., 108.),
            15.,
            SOFT,
            false,
        );
        if !done && s.options.guidance.marks() {
            if run.landing() {
                self.guide(v, p, target, false);
            } else {
                self.opening(s, v, p, target);
            }
        }
        if !s.options.guidance.words() {
            return;
        }
        let retry = if s.pad { "Select" } else { "R" };
        let escape = if s.pad { "Start" } else { "Esc" };
        let keys = FlightKeys::new(s);
        if done {
            self.hints(&[(retry, "Run again"), (escape, "Menu")]);
        } else if s.gesture.charging() {
            self.strip(|h| h.charge_hints(s, &keys));
        } else if run.landing() {
            self.hints(&[
                if s.game.slipping() {
                    keys.recall()
                } else if !s.game.grounded() {
                    (keys.land, "Land early")
                } else {
                    (&keys.steer, "Run")
                },
                (keys.focus, "Face seal"),
                (retry, "Restart"),
            ]);
        } else {
            self.hints(&[
                if s.game.slipping() {
                    keys.recall()
                } else {
                    keys.takeoff()
                },
                keys.height(),
                (keys.focus, "Face ring"),
                (retry, "Restart"),
            ]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{HZ, Hud, Place, Session};
    use crate::flight::{Result, hud::feedback::letters, panel::Panel, pilot::MouseLine};

    #[test]
    fn finished_run_names_the_menu_shortcut() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.start_run(Place::Street);
        let mut pilot = MouseLine::default();
        for tick in 0..1000 {
            if s.run.as_ref().is_some_and(|r| r.complete()) {
                break;
            }
            pilot.drive(&mut s, tick)?;
            s.advance(1. / f64::from(HZ), 16. / 9., |_, _, _| {});
        }
        assert!(s.run.as_ref().is_some_and(|r| r.complete()));
        for (pad, shortcut) in [(false, "EscMenu"), (true, "StartMenu")] {
            s.pad = pad;
            let (pose, lens) = s.advance(0., 4. / 3., |_, _, _| {});
            hud.draw(&s, pose, lens, false, false);
            let footer = letters(&hud, 660. ..720.);
            assert!(footer.contains(shortcut), "{footer}");
        }
        s.key(winit::keyboard::KeyCode::Escape, true);
        assert!(s.menu.is_some() && s.panel == Panel::Trial);
        Ok(())
    }

    #[test]
    fn a_one_tick_improvement_is_visible_at_the_minute_boundary() {
        assert_eq!(super::clock(0), "0:00.000");
        assert_eq!(super::clock(7199), "0:59.992");
        assert_eq!(super::clock(7200), "1:00.000");
        assert_eq!(super::clock(7201), "1:00.008");
    }
}

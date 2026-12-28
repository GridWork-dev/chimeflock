//! A single clear field of view, with a collapsible index and a transport.
//! The same ink shapes that draw the game also draw these controls.
use super::{DARK, GOLD, Hud, Panel as Menu, RED, SOFT, Session, WHITE, paper::JADE};
use crate::flight::{
    gallery::{Area, Button, Layout, ROWS},
    inspect::{Inspection, Subject},
};
use Button::*;
use cf_gameplay::flight::HZ;
use glam::{Vec2, vec2};

mod deck;
#[cfg(test)]
mod tests;

fn speed_label(i: &Inspection) -> String {
    let speed = i.rate() * i.subject.base_rate();
    let label = format!("{speed:.3}");
    format!("{}x", label.trim_end_matches('0').trim_end_matches('.'))
}

fn timecode(tick: u16) -> String {
    let hundredths = u32::from(tick) * 100 / HZ as u32;
    format!(
        "{}:{:02}.{:02}",
        hundredths / 6000,
        hundredths / 100 % 60,
        hundredths % 100
    )
}

impl Hud {
    fn viewer_shortcut(&mut self, area: Area, name: &str, key: &str) {
        let cap = self.keycap_width(key, 14.);
        let em = 15.5_f32.min((area.size.x - cap - 18.) / self.width(name, 1., false));
        let advance = self.width(name, em, false) + 6.;
        let start = area.center() - Vec2::X * (advance + cap) * 0.5;
        self.text(name, start + vec2(0., em * 0.33), em, WHITE, false);
        self.keycap(key, start + vec2(advance, 0.), 14., GOLD);
    }
    fn control(&mut self, area: Area, label: &str, color: u32) {
        let em = 15.5_f32.min((area.size.x - 12.) / self.width(label, 1., false));
        let p = area.center() + vec2(-self.width(label, em, false) * 0.5, em * 0.33);
        self.text(label, p, em, color, false);
    }
    fn play_mark(&mut self, center: Vec2, r: f32, ink: u32, pause: bool) {
        if pause {
            for shift in [-0.59, 0.21] {
                self.box_at(
                    center.x + shift * r,
                    center.y - r * 0.8,
                    r * 0.38,
                    1.6 * r,
                    ink,
                    1.,
                );
            }
        } else {
            let top = center + vec2(-0.53, -0.87) * r;
            let end = center + Vec2::X * r;
            let low = center + vec2(-0.53, 0.87) * r;
            self.fold([top, end, low, top.lerp(low, 0.5)], [ink; 2], 1.);
        }
    }
    pub(super) fn inspection(&mut self, s: &Session, i: &Inspection) {
        let l = Layout::new(self.size);
        let g = &s.gallery;
        let timed = i.subject.last_tick().is_some();
        if !g.open && !g.study.grid && g.study.pick > 0 {
            let a = Area::new(478., 76., 170., 34.);
            self.plate(a.at, a.size, DARK, 0.94);
            self.control(a, crate::flight::study::NAMES[g.study.pick], GOLD);
        }
        if g.tuning {
            let t = g.study.tuning;
            self.plate(vec2(22., 76.), vec2(286., 407.), DARK, 0.97);
            self.run_in(
                if g.tailoring { "Saint" } else { "Print" },
                vec2(36., 108.),
                121.,
                21.,
                GOLD,
                true,
            );
            let labels = if g.tailoring {
                ["Cut", "Robe", "Feathers", "Stitches", "Arc"]
            } else {
                crate::flight::study::Tuning::LABELS
            };
            for (index, label) in labels.iter().enumerate() {
                let slot = index + if g.tailoring { 5 } else { 0 };
                let value = match slot {
                    4 => format!("{}%", (t.size() * 100.).round() as u16),
                    5 => if t.cut(false).revised { "New" } else { "Old" }.to_owned(),
                    _ => format!("{}%", u16::from(t.banks[t.active][slot]) * 10),
                };
                let y = 195. + index as f32 * 43.;
                let color = if index == g.selected { GOLD } else { WHITE };
                self.run_in(label, vec2(36., y), 101., 16., color, false);
                self.run_in(&value, vec2(150., y), 56., 16., color, true);
            }
            self.run_in(
                if g.notice.is_empty() {
                    "Arrows tune    J swaps A/B"
                } else {
                    g.notice
                },
                vec2(36., 464.),
                256.,
                15.,
                JADE,
                false,
            );
        }
        if g.open {
            self.plate(l.list.at, l.list.size, DARK, 0.985);
            let p = l.list.at;
            self.diamond(p + vec2(24., 27.), 9., GOLD, 1.);
            self.diamond(p + vec2(24., 27.), 6., DARK, 1.);
            self.diamond(p + vec2(24., 27.), 3.8, RED, 1.);
            self.run_in("Scene viewer", p + vec2(37., 34.), 125., 21., WHITE, true);
            let bottom = p.y + l.list.size.y;
            if g.results().is_empty() {
                self.text("No matches", p + vec2(23., 198.), 21., WHITE, true);
                self.text(
                    "Try another name or tab.",
                    p + vec2(23., 226.),
                    16.,
                    SOFT,
                    false,
                );
            } else {
                let list = format!(
                    "{}-{} / {}",
                    g.start + 1,
                    (g.start + ROWS).min(g.results().len()),
                    g.results().len()
                );
                let foot = vec2(p.x + 15., bottom - 26.);
                let advance = self.keycap(if s.pad { "A" } else { "Enter" }, foot, 14., GOLD);
                self.text("View", foot + vec2(advance + 6., 5.), 15., WHITE, false);
                self.right(&list, p.x + 186., bottom - 21., 14., SOFT);
                if g.results().len() > ROWS {
                    let scale = l.row * ROWS as f32 / g.results().len() as f32;
                    self.box_at(p.x + 280., p.y + 149., 2., l.row * ROWS as f32, SOFT, 0.12);
                    self.box_at(
                        p.x + 280.,
                        p.y + 149. + scale * g.start as f32,
                        2.,
                        scale * ROWS as f32,
                        GOLD,
                        0.78,
                    );
                }
            }
        }
        self.plate(l.deck.at, l.deck.size, DARK, 0.985);
        self.plate(l.tools.at, l.tools.size, DARK, 0.985);
        self.viewer_deck(s, i, l.deck);
        let e = &s.gallery.effects;
        let effects = [
            ("Glow", e.bloom),
            ("Reflections", e.reflections),
            ("Rim", e.rim),
            ("Rain", e.particles),
        ];
        l.each(g, timed, |button, area| {
            let hover = g.over == Some(button);
            let center = area.center();
            let color = if hover { GOLD } else { WHITE };
            match button {
                Tune | Bank(_) | Compare | Look(_) | Sample(_) => {
                    self.plate(area.at,area.size,DARK,0.94);
                    let active = button==Tune && g.tuning || button==Bank(g.study.tuning.active) || matches!(button, Look(n) if g.study.pick == n)
                        || matches!(button, Sample(n) if crate::flight::study::SAMPLES[n].0 == i.subject);
                    self.ink_button(area.at, area.size, active, hover);
                }
                Panel | Play | Seek | Item(_) => {}
                Sound if !s.audio_available => {}
                Tab(tab) => self.ink_button(area.at, area.size, g.filter == tab, hover),
                Search => self.ink_button(area.at, area.size, g.typing, hover),
                RowPlay(index) => {
                    self.ink_button(area.at, area.size, g.results()[index] == i.subject, hover)
                }
                _ => self.ink_button(area.at, area.size, false, hover),
            }
            match button {
                Tune=>self.viewer_shortcut(area,if g.tuning {"Close"} else {"Tune"},"U"),
                Tailor=>self.viewer_shortcut(area,if g.tailoring {"Print"} else {"Saint"},"K"),
                Cloak(landing)=>self.viewer_shortcut(area,if landing {"Landing"} else {"Cloak"}, if landing {"L"} else {"B"}),
                Colony=>self.viewer_shortcut(area, ["Starlings","Beetles","Spiders","Mixed"][i.colony],"V"),
                Bank(n)=>self.control(area,["Plate A","Plate B"][n],color),
                Adjust(_,d)=>self.control(area,if d<0 {"-"} else {"+"},color),
                Defaults=>self.control(area,"Reset",color),
                Preset(save)=>self.control(area,if save {"Save"} else {"Load"},color),
                Look(0)=>self.control(area,"0   Play print",color),
                Compare => self.viewer_shortcut(area,if g.study.grid && !g.open {"Single"} else {"Compare"},"C"),
                Look(n)=>self.control(area,&format!("{}   {}",n,crate::flight::study::NAMES[n]),color),
                Sample(n)=>self.control(area,crate::flight::study::SAMPLES[n].1,color),
                Panel => {}
                Browse => self.viewer_shortcut(
                    area,
                    if g.open { "Hide list" } else { "Scenes" },
                    if s.pad { "X" } else { "Tab" },
                ),
                Search => {
                    let mut text = g.query.as_str();
                    while self.width(text, 17., false) > area.size.x - 28. {
                        text = &text[1..];
                    }
                    let p = area.at + vec2(12., 26.);
                    if text.is_empty() && !g.typing {
                        self.text("Search scenes", p, 17., SOFT, false);
                        if !s.pad {
                            let key_x = area.at.x + area.size.x - self.keycap_width("/", 14.) - 9.;
                            self.keycap("/", vec2(key_x, center.y), 14., GOLD);
                        }
                    } else {
                        self.text(text, p, 17., WHITE, false);
                        if g.typing {
                            self.box_at(
                                p.x + self.width(text, 17., false) + 3.,
                                p.y - 15.,
                                1.6,
                                19.,
                                GOLD,
                                1.,
                            );
                        }
                    }
                }
                Clear => self.control(area, "x", color),
                Tab(tab) => {
                    self.control(area, tab.name(), if g.filter == tab { GOLD } else { color })
                }
                Item(index) => {
                    let scene = g.results()[index];
                    let selected = scene == i.subject;
                    let focused = index == g.cursor;
                    let ink = if selected {
                        self.gold_button(area.at, area.size, hover);
                        self.diamond(vec2(area.at.x + 14., center.y), 4.7, DARK, 1.);
                        DARK
                    } else {
                        self.ink_button(area.at, area.size, focused, hover);
                        if focused {
                            self.chevron(vec2(area.at.x + 14., center.y), 1., GOLD);
                        }
                        if focused { GOLD } else { color }
                    };
                    self.run_in(
                        scene.name(),
                        vec2(area.at.x + 28., center.y + 6.),
                        area.size.x - 38.,
                        18.,
                        ink,
                        false,
                    );
                }
                RowPlay(index) => {
                    let selected = g.results()[index] == i.subject;
                    let ink = if selected { GOLD } else { color };
                    self.play_mark(center, 8., ink, selected && i.playing);
                }
                Page(dir) => self.chevron(center, dir as f32, GOLD),
                Effect(n) => {
                    let (name, on) = effects[n];
                    let em = 15.5_f32.min((area.size.x - 27.) / self.width(name, 1., false));
                    let left = center.x - (self.width(name, em, false) + 15.) * 0.5;
                    let p = vec2(left + 4.5, center.y);
                    self.diamond(p, 4.5, if on { JADE } else { SOFT }, 1.);
                    if !on {
                        self.diamond(p, 3., DARK, 1.);
                    }
                    self.text(
                        name,
                        vec2(left + 15., center.y + em * 0.33),
                        em,
                        if on || hover { color } else { SOFT },
                        false,
                    );
                }
                Sound => {
                    let (label, ink) = match (s.audio_available, s.options.muted) {
                        (false, _) => ("No audio", SOFT),
                        (true, true) if s.notice() == Some("Sound off") => ("Muted", GOLD),
                        (true, true) => ("Sound off", GOLD),
                        (true, false) => ("Sound on", WHITE),
                    };
                    let mut text = area;
                    if !s.pad && s.audio_available && !g.typing {
                        let key_x = area.size.x - 6. - self.keycap_width("M", 14.);
                        text.size.x = key_x;
                        self.keycap("M", vec2(area.at.x + key_x, center.y), 14., GOLD);
                    }
                    text.at.y -= 8.;
                    self.control(text, label, ink);
                    self.text(
                        "All modes",
                        text.center() + vec2(-self.width("All modes", 13.5, false) * 0.5, 21.),
                        13.5,
                        SOFT,
                        false,
                    );
                }
                Follow => self.control(
                    area,
                    if i.following() { "Center" } else { "Recenter" },
                    if i.following() { color } else { GOLD },
                ),
                Exit => {
                    let book = matches!(s.inspect_from, Some((Menu::Journal, ..)));
                    let label = if book { "Back" } else { "Exit" };
                    if g.typing {
                        self.control(area, label, WHITE);
                    } else {
                        let key = if s.pad {
                            "B"
                        } else if book {
                            "Esc"
                        } else {
                            "I"
                        };
                        self.viewer_shortcut(area, label, key);
                    }
                }
                Play => {
                    self.gold_button(area.at, area.size, hover);
                    self.play_mark(center, 11., DARK, i.playing);
                }
                Reset => self.control(area, if timed { "Restart" } else { "Reset" }, color),
                Nudge(-1) => self.control(area, "-1 step", color),
                Nudge(_) => self.control(area, "+1 step", color),
                Speed => self.control(area, &speed_label(i), GOLD),
                Seek => {
                    let t =
                        f32::from(i.tick) / f32::from(i.subject.last_tick().unwrap_or(1).max(1));
                    let y = center.y - 1.5;
                    self.box_at(area.at.x, y, area.size.x, 3., SOFT, 0.31);
                    self.box_at(area.at.x, y, area.size.x * t, 3., GOLD, 1.);
                    if i.subject == Subject::BellPractice {
                        for take in [1., 2.] {
                            let x = area.at.x + area.size.x * take / 3.;
                            self.box_at(x - 1., center.y - 5., 2., 10., SOFT, 1.);
                        }
                    }
                    self.diamond(
                        vec2(area.at.x + t * area.size.x, center.y),
                        if hover || g.dragging { 8. } else { 6. },
                        if g.dragging { JADE } else { GOLD },
                        1.,
                    );
                }
            }
        });
    }
}

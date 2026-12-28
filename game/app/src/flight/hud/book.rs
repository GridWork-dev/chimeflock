//! A single spread for the paused adventure.
mod leaves;
mod notes;
mod plates;
#[cfg(test)]
mod tests;
use super::{DARK, GOLD, Hud, SOFT, Session, WHITE, atlas, district, paper::JADE};
use crate::flight::folio::{
    Hit, Layout, PLACES, Page, current_action, dance_due, destination, done, passage, quests,
    title, tracked_quest,
};
use cf_gameplay::flight::journey::{Chapter, Lead, Place, Progress};
use glam::{Vec2, vec2};

const DIM: u32 = 0x93abb0;

impl Hud {
    pub(super) fn book(&mut self, s: &Session, silent: bool) {
        let Some(n) = &s.night else { return };
        let p = n.progress;
        let f = &s.folio;
        let b = Layout::new(self.size);
        let Layout { x, y, w, rail, .. } = b;
        if f.page == Page::Wardrobe {
            self.box_at(0., 0., b.art.x - 24., self.size.y, DARK, 0.94);
            self.wash(
                vec2(b.art.x - 24., 0.),
                vec2(b.art.x + 108., self.size.y),
                [0.94, 0., 0., 0.94],
            );
        } else {
            self.box_at(0., 0., self.size.x, self.size.y, DARK, 0.99);
        }
        self.wash(Vec2::ZERO, vec2(self.size.x, y + 104.), [1., 1., 0., 0.]);
        self.wash(vec2(0., y + 500.), self.size, [0., 0., 1., 1.]);
        self.box_at(x, y + 69., w, 1., SOFT, 0.28);
        self.box_at(x, y + 619., w, 1., SOFT, 0.28);
        self.box_at(x + rail + 19., y + 98., 1., 492., SOFT, 0.16);
        self.book_tabs(s, b, p);
        let heading = [
            "Lantern City",
            "The journey",
            "Dressing room",
            "My flock",
            "Techniques",
        ][f.page as usize];
        // Keep all twelve quests together without crowding the location below.
        let heading_y = if f.page == Page::Quests { 109. } else { 134. };
        self.text(heading, vec2(x, y + heading_y), 31., WHITE, true);
        if matches!(f.page, Page::Wardrobe | Page::Colony)
            || f.page == Page::Techniques && (f.changed(p) || f.row == 4 && p.outing.curve)
        {
            let (state, ink) = if f.changed(p) {
                ("Preview", GOLD)
            } else {
                ("Equipped", JADE)
            };
            self.right(state, x + rail - 6., y + 133., 15., ink);
        }
        let pin = tracked_quest(p);
        let tracked = pin.map(|lead| destination(p, lead));
        for row in 0..f.rows(p) {
            let active = f.row == row;
            let hover = matches!(f.over,Some(Hit::Row(i)|Hit::Change(i,_)) if i==row)
                || matches!(f.over,Some(Hit::Node(place)) if f.page==Page::Map && row==place as usize);
            let (origin, size) = b.row_area(f.page, row);
            if active || hover {
                self.ink_button(origin, size, active, hover);
            } else {
                // Quieter edges on the reading list than on command buttons.
                self.framed(origin, size, 0x0e212d, 0.96, 0x2e4751, 1.2);
            }
            let ink = if active {
                GOLD
            } else if hover {
                WHITE
            } else {
                SOFT
            };
            let at = origin + vec2(15., size.y * 0.5 + 6.);
            match f.page {
                Page::Map => {
                    let Some(&place) = PLACES.get(row) else {
                        continue;
                    };
                    self.run_in(atlas::name(p, place), at, rail - 100., 19., ink, false);
                    if p.place == place {
                        self.right("Here", x + rail - 36., at.y, 15., JADE);
                    }
                    if tracked == Some(place) {
                        self.pin_flag(x + rail - 21., at.y - 12.);
                    }
                }
                Page::Quests => {
                    let lead = quests(p).nth(row).unwrap_or_default();
                    self.run_in(title(p, lead), at, rail - 76., 18., ink, false);
                    if pin == Some(lead) {
                        self.pin_flag(x + rail - 21., at.y - 12.);
                    } else if done(p, lead) {
                        self.right("Done", x + rail - 12., at.y, 14.5, JADE);
                    }
                }
                _ => self.fit_row(s, b, row, ink),
            }
        }
        if f.page == Page::Map {
            let hover = match f.over {
                Some(Hit::Node(place)) => Some(place),
                _ => None,
            };
            atlas::draw(self, b.art, b.span, p, f.district(), tracked, hover);
        }
        self.leaf(s, b, p);
        self.book_button(s, b, p);
        self.book_legend(s, b, p, silent);
    }

    fn book_tabs(&mut self, s: &Session, b: Layout, p: Progress) {
        let f = &s.folio;
        for (hit, at, size) in b.navigation() {
            let hot = f.over == Some(hit);
            let y = at.y + size.y * 0.5;
            let Hit::Tab(page) = hit else {
                self.ink_button(at, size, false, hot);
                let ink = if hot { GOLD } else { WHITE };
                let key = if s.pad { "B" } else { "Esc" };
                let advance = self.keycap_width(key, 15.) + 8.;
                let left = at.x + (size.x - advance - self.width("Close", 17., false)) * 0.5;
                self.keycap(key, vec2(left, y), 15., ink);
                self.text("Close", vec2(left + advance, y + 6.), 17., ink, false);
                continue;
            };
            let active = f.page == page;
            self.ink_button(at, size, active, hot);
            let ink = if active || hot { GOLD } else { WHITE };
            let mut x = at.x + 10.;
            if !s.pad {
                let key = ["1", "2", "3", "4", "5"][page as usize];
                x += self.keycap(key, vec2(x, y), 15., ink) + 7.;
            }
            self.run_in(
                page.name(),
                vec2(x, y + 6.),
                at.x + size.x - x - 18.,
                19.,
                ink,
                false,
            );
            if f.changed_on(page, p) {
                self.diamond(vec2(at.x + size.x - 10., y), 3.8, GOLD, 1.);
            }
        }
    }

    fn book_legend(&mut self, s: &Session, b: Layout, p: Progress, silent: bool) {
        let f = &s.folio;
        let y = b.y + 646.;
        let status = s.save_note.unwrap_or(if silent {
            "No audio"
        } else if s.options.muted {
            "Sound off"
        } else {
            district(p.place)
        });
        let mut right = b.x + b.w;
        self.right(
            status,
            right,
            y + 5.,
            15.,
            if s.save_note.is_some() { GOLD } else { SOFT },
        );
        right -= self.width(status, 15., false) + 24.;
        if Page::ALL.into_iter().any(|page| f.changed_on(page, p)) {
            let warning = "Close discards drafts";
            self.right(warning, right, y + 5., 15., GOLD);
            right -= self.width(warning, 15., false) + 11.;
            self.diamond(vec2(right, y), 4., GOLD, 1.);
            right -= 24.;
        }

        // Preserve the notices and omit lower-priority shortcuts if there
        // is a long save warning on a narrow spread.
        let mut x = b.x;
        let mut hint = |key, label| {
            let width = self.width(label, 15., false);
            if x + self.keycap_width(key, 14.) + 8. + width <= right {
                x += self.keycap(key, vec2(x, y), 14., SOFT) + 8.;
                self.text(label, vec2(x, y + 5.), 15., WHITE, false);
                x += width + 23.;
            }
        };
        let editable = f.editable(
            f.row,
            p,
            s.night.as_ref().is_some_and(|n| n.can_fit(&s.game)),
        );
        hint(if s.pad { "LB / RB" } else { "Q / E" }, "Pages");
        if s.pad {
            hint("D-pad", if editable { "Change" } else { "Browse" });
        } else {
            hint("Up / Down", "Browse");
            if editable {
                hint("Left / Right", "Change");
            }
        }
        if f.page == Page::Wardrobe {
            if s.pad {
                hint("RS", "Turn and zoom");
            } else {
                hint(", / .", "Turn");
                hint("- / +", "Zoom");
            }
        }
    }
}

#[test]
fn the_journal_shows_shortcuts_and_warns_about_drafts_across_pages() -> crate::flight::Result<()> {
    use super::feedback::letters;
    use cf_gameplay::flight::ceremony::Lesson;
    use winit::keyboard::KeyCode as Key;

    let mut hud = Hud::new()?;
    hud.size = vec2(960., 720.);
    let mut s = Session::default();
    s.resume_journey(Progress {
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 1,
        trusted: true,
        outing: cf_gameplay::flight::journey::Outing {
            curve: true,
            ..Default::default()
        },
        ..Default::default()
    });
    s.open_journal();
    let mut draw = |s: &Session| {
        hud.vertices.clear();
        hud.book(s, false);
        letters(&hud, 0. ..hud.size.y)
    };
    s.journal_key(Key::Digit3);
    s.journal_key(Key::ArrowRight);
    let look = draw(&s);
    assert!(
        look.contains("1Map2Quests3Wardrobe4Colony5Techniques"),
        "{look}"
    );
    assert!(look.contains("Wearthislook") && look.contains("Undo"));
    s.journal_key(Key::Digit1);
    s.pad = true;
    let map = draw(&s);
    assert!(
        map.contains("Closediscardsdrafts") && map.contains("LB/RB"),
        "{map}"
    );
    s.journal_key(Key::Digit3);
    s.journal_key(Key::Enter);
    let worn = draw(&s);
    assert!(!worn.contains("drafts") && !worn.contains("Undo"));
    assert!(worn.contains("Wearingthislook"));
    s.journal_key(Key::KeyV);
    let camera = draw(&s);
    assert!(
        camera.contains("XReset") && !camera.contains("drafts"),
        "{camera}"
    );
    s.pad = false;
    s.save_note = Some("Times, stamps and flight steering are temporary.");
    for (i, key) in [Key::AltLeft, Key::ShiftLeft, Key::Space, Key::ControlLeft]
        .into_iter()
        .enumerate()
    {
        assert!(s.keys.bind_key(i, key));
    }
    s.journal_key(Key::Digit5);
    s.journal_key(Key::ArrowRight);
    let technique = draw(&s);
    assert!(
        technique.contains("QHoldtobendOptionShiftSpaceCtrlSteer"),
        "{technique}"
    );
    assert!(
        technique.contains("flightsteeringaretemporary.")
            && technique.contains("Closediscardsdrafts")
    );
    Ok(())
}

#[test]
fn after_the_dance_the_story_is_done_even_with_a_detour_tracked() -> crate::flight::Result<()> {
    use super::feedback::letters;
    use cf_gameplay::flight::{ceremony::Lesson, journey::Outing};
    use winit::keyboard::KeyCode as Key;

    let mut hud = Hud::new()?;
    for (chapter, danced, pin, tracked) in [
        (Chapter::Moon, false, Lead::Story, true),
        (Chapter::Home, false, Lead::Story, true),
        (Chapter::Home, false, Lead::Ox, true),
        (Chapter::Home, true, Lead::Story, false),
        (Chapter::Home, true, Lead::Ox, true),
    ] {
        let p = Progress {
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            trusted: true,
            finished: true,
            outing: Outing {
                chapter,
                danced,
                pin,
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(p.valid());
        let mut s = Session::default();
        s.resume_journey(p);
        s.open_journal();
        hud.vertices.clear();
        hud.book(&s, true);
        let map = letters(&hud, 0. ..hud.size.y);
        assert_eq!(map.contains("Tracked"), tracked, "{map}");

        s.journal_key(Key::Digit2);
        hud.vertices.clear();
        hud.book(&s, true);
        let quests = letters(&hud, 0. ..hud.size.y);
        assert_eq!(
            quests.contains("ApromiseattheferryDone"),
            danced,
            "{quests}"
        );
        assert_eq!(quests.contains("goldflag"), tracked, "{quests}");
    }
    Ok(())
}

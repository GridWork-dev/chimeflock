use super::super::FlightKeys;
use super::*;
use cf_gameplay::flight::Species;
use cf_gameplay::flight::journey::Outfit;

impl Hud {
    fn lines(&mut self, text: &str, at: Vec2, span: f32, em: f32, ink: u32) -> f32 {
        let mut start = 0;
        let mut end = 0;
        let mut y = at.y;
        for word in text.split_whitespace() {
            let next = end + usize::from(end > 0) + word.len();
            if end > start && self.width(&text[start..next], em, false) > span {
                self.text(&text[start..end], vec2(at.x, y), em, ink, false);
                start = end + 1;
                y += em * 1.38;
            }
            end = next;
        }
        self.text(&text[start..end], vec2(at.x, y), em, ink, false);
        y
    }
    pub(super) fn pin_flag(&mut self, x: f32, y: f32) {
        self.box_at(x, y, 1.5, 16., GOLD, 1.);
        self.box_at(x + 1., y, 10., 8., GOLD, 1.);
        for i in 0..4 {
            self.box_at(x + 10., y + i as f32, 4. - i as f32, 1., GOLD, 1.);
            self.box_at(x + 10., y + 7. - i as f32, 4. - i as f32, 1., GOLD, 1.);
        }
    }
    pub(super) fn fit_row(&mut self, s: &Session, b: Layout, i: usize, ink: u32) {
        let Some(n) = s.night.as_ref() else { return };
        let p = n.progress;
        let f = &s.folio;
        let y = b.row(f.page, i) + Layout::step(f.page) * 0.5;
        let left = b.x + 16.;
        let can_change = f.editable(i, p, n.can_fit(&s.game));
        let right = b.x + b.rail - if can_change { 90. } else { 15. };
        match f.page {
            Page::Wardrobe => {
                self.text(notes::SLOTS[i], vec2(left, y - 6.), 15., SOFT, false);
                let earned = (1..=2)
                    .filter(|&choice| Outfit::available(p, i, choice))
                    .count();
                self.right(
                    ["1 of 3 earned", "2 of 3 earned", "All earned"][earned],
                    right,
                    y - 6.,
                    15.,
                    if earned == 2 { JADE } else { DIM },
                );
                self.run_in(
                    notes::LOOKS[i][f.garment(i) as usize],
                    vec2(left, y + 19.),
                    right - left,
                    20.,
                    ink,
                    false,
                );
            }
            Page::Colony => {
                let species = f.groups[i];
                self.group_stamp(vec2(left + 10., y), species, true);
                self.text(
                    ["First group", "Second group", "Third group"][i],
                    vec2(left + 34., y - 6.),
                    15.,
                    SOFT,
                    false,
                );
                self.run_in(
                    match species {
                        Species::Beetle => "Porcelain beetles",
                        Species::Starling => "Starlings",
                        Species::Spider => "Silk spiders",
                    },
                    vec2(left + 34., y + 19.),
                    right - left - 34.,
                    20.,
                    ink,
                    false,
                );
            }
            Page::Techniques => {
                self.text(notes::MOVES[i], vec2(left, y + 6.), 19., ink, false);
                let state = match i {
                    4 if !p.outing.curve => "Unlearned",
                    4 if f.tight => "Tight",
                    4 => "Wide",
                    5 if !p.finished => "Unlearned",
                    5 => "Passive",
                    _ => "",
                };
                self.right(
                    state,
                    right,
                    y + 6.,
                    16.,
                    if state == "Unlearned" {
                        DIM
                    } else if i == 4 && f.changed(p) {
                        GOLD
                    } else {
                        JADE
                    },
                );
            }
            _ => return,
        };
        if can_change {
            for (dir, center) in b.adjusters(f.page, i) {
                let hot = f.over == Some(Hit::Change(i, dir));
                let radius = Vec2::splat(Layout::ADJUSTER_RADIUS);
                self.ink_button(center - radius, radius * 2., false, hot);
                self.chevron(center, dir as f32, if hot { GOLD } else { ink });
            }
        }
    }
    pub(super) fn book_button(&mut self, s: &Session, b: Layout, p: Progress) {
        let f = &s.folio;
        let changed = f.changed(p);
        let label = f.primary_label(p, s.night.as_ref().is_some_and(|n| n.can_fit(&s.game)));
        for (hit, at, size) in b.actions(f.can_undo(p)) {
            let hot = f.over == Some(hit);
            let y = at.y + size.y * 0.5;
            if hit == Hit::Apply {
                let ink = if hot { WHITE } else { GOLD };
                self.gold_button(at, size, hot);
                let key = if s.pad { "A" } else { "Enter" };
                let key_x = at.x + size.x - self.keycap_width(key, 15.) - 12.;
                self.run_in(
                    label,
                    vec2(at.x + 15., y + 6.),
                    key_x - at.x - 26.,
                    19.,
                    DARK,
                    false,
                );
                self.keycap(key, vec2(key_x, y), 15., ink);
            } else {
                let ink = if hot { GOLD } else { WHITE };
                self.ink_button(at, size, false, hot);
                let key = if s.pad { "X" } else { "R" };
                let advance = self.keycap(key, vec2(at.x + 7., y), 14., ink) + 13.;
                let action = if changed { "Undo" } else { "Reset" };
                self.run_in(
                    action,
                    vec2(at.x + advance, y + 5.),
                    size.x - advance - 7.,
                    16.,
                    ink,
                    false,
                );
            }
        }
        let note = match f.page {
            Page::Map => notes::waiting(p).unwrap_or_else(|| notes::place(p, f.district())),
            Page::Quests if tracked_quest(p).is_none() => "Free to roam.",
            Page::Quests => "A gold flag marks your current lead.",
            Page::Wardrobe => notes::thread(p, f.row),
            Page::Colony if !p.trusted => "Keep pace with the beetle in the gardens.",
            Page::Colony if p.place != Place::Aviary => "Change groups at the Aviary.",
            Page::Colony if s.night.as_ref().is_some_and(|n| !n.can_fit(&s.game)) => {
                "Gather all three groups at home first."
            }
            Page::Colony => "One call brings every group home.",
            Page::Techniques if changed => "Your new bend is ready to prepare.",
            Page::Techniques if f.row == 4 && !p.outing.curve => {
                "Learn River bend from the wind carp."
            }
            Page::Techniques if f.row == 4 && p.place == Place::Aviary && f.tight => {
                "Switch to Wide to watch the lesson."
            }
            Page::Techniques if f.row == 4 && p.place == Place::Aviary => {
                "Left or right changes the bend."
            }
            Page::Techniques => match f.row {
                2 => "Meet the step beside the Ox.",
                3 => "Send one group ahead in flight.",
                4 if f.tight => "Choose Wide at home to watch the lesson.",
                4 => "Change your bend at the Aviary.",
                5 if !p.finished => "Finish the first night to learn this.",
                5 => "A clean stop can mend one crack.",
                _ => "Practise at the Aviary.",
            },
        };
        self.run_in(
            f.note.unwrap_or(note),
            vec2(b.x + 2., b.y + 529.),
            b.rail - 2.,
            16.,
            if f.note.is_some() { JADE } else { SOFT },
            false,
        );
    }

    /// Draw Watch move and return where the hints beside it must end.
    #[cfg(feature = "dev-viewer")]
    fn watch_button(&mut self, s: &Session, b: Layout, p: Progress) -> Option<f32> {
        s.folio.watch(p)?;
        let (hit, at, size) = b.watch();
        let hot = s.folio.over == Some(hit);
        self.ink_button(at, size, false, hot);
        let middle = at.y + 0.5 * size.y;
        let key = if s.pad { "Y" } else { "V" };
        let advance = self.keycap(key, vec2(at.x + 10., middle), 15., GOLD) + 18.;
        self.run_in(
            "Watch move",
            vec2(at.x + advance, middle + 5.),
            size.x - advance - 9.,
            17.,
            if hot { GOLD } else { WHITE },
            false,
        );
        Some(at.x - 12.)
    }

    fn technique_controls(&mut self, s: &Session, b: Layout, p: Progress, tag: Vec2) {
        let f = &s.folio;
        let right = b.x + b.w;
        #[cfg(feature = "dev-viewer")]
        let right = self.watch_button(s, b, p).unwrap_or(right);
        let k = FlightKeys::new(s);
        let hints: &[(&str, &str)] = match f.row {
            0 => &[(k.grip, "Launch")],
            1 => &[k.recall()],
            2 => &[(&k.strike, "Strike")],
            3 => &[(k.group, "Feint")],
            4 if p.outing.curve => &[(k.group, "Hold to bend"), (&k.steer, "Steer")],
            4 => return self.text("Wind carp    /    Silk Canal", tag, 16., GOLD, false),
            _ if p.finished => {
                return self.text("One clean airborne interrupt", tag, 16., JADE, false);
            }
            _ => return self.text("Finish the first night", tag, 16., GOLD, false),
        };
        // A long remapped steering key can occupy the whole second line.
        // The replay button stays put and the type stays at reading size.
        let width = hints
            .iter()
            .map(|(key, label)| self.keycap_width(key, 15.) + 9. + self.width(label, 16., false))
            .sum::<f32>()
            + 24. * (hints.len() - 1) as f32;
        let stacked = tag.x + width > right;
        let mut next = tag - Vec2::Y * if stacked { 22. } else { 0. };
        for &(key, label) in hints {
            next.x += self.keycap(key, next - Vec2::Y * 5., 15., GOLD) + 9.;
            self.text(label, next, 16., WHITE, false);
            if stacked {
                next.x = tag.x;
                next.y += 30.;
            } else {
                next.x += self.width(label, 16., false) + 24.;
            }
        }
    }

    pub(super) fn leaf(&mut self, s: &Session, b: Layout, p: Progress) {
        let f = &s.folio;
        let at = b.art;
        let span = b.span;
        let x = at.x + 12.;
        let w = span.x - 25.;
        let y = at.y;
        match f.page {
            Page::Map => {
                let head = vec2(b.x + 2., b.y + 456.);
                if let Some(lead) = tracked_quest(p) {
                    let goal = notes::goal(p, lead);
                    let place = district(destination(p, lead));
                    self.right(place, b.x + b.rail, head.y, 14., SOFT);
                    self.run_in(
                        goal,
                        head,
                        b.rail - self.width(place, 14., false) - 16.,
                        18.,
                        GOLD,
                        false,
                    );
                    self.lines(current_action(p), head + vec2(0., 24.), b.rail, 15., WHITE);
                } else {
                    self.text("Free to roam", head, 18., JADE, false);
                    self.text(
                        "Choose a detour in Quests.",
                        head + vec2(0., 24.),
                        15.,
                        WHITE,
                        false,
                    );
                }
            }
            Page::Quests => {
                self.box_at(b.x, b.y + 491., b.rail, 1., SOFT, 0.16);
                self.text("Here", vec2(b.x + 2., b.y + 510.), 15., JADE, false);
                self.text(
                    district(p.place),
                    vec2(b.x + 50., b.y + 510.),
                    15.,
                    WHITE,
                    false,
                );
                let l = f.lead(p);
                let place = destination(p, l);
                let (head, text, action) = notes::quest(p, l);
                atlas::postcard(self, at, vec2(span.x, 184.), place);
                let caption = if done(p, l) {
                    "COMPLETE"
                } else if l == Lead::Story {
                    "MAIN STORY"
                } else {
                    "DETOUR"
                };
                let accent = if done(p, l) { JADE } else { GOLD };
                self.text(caption, vec2(x, y + 222.), 14., accent, false);
                if l == Lead::Race && p.outing.rain_best > 0 {
                    self.text(
                        &format!(
                            "Best {:.2} s",
                            f32::from(p.outing.rain_best) / cf_gameplay::flight::HZ
                        ),
                        vec2(x + 96., y + 222.),
                        15.,
                        WHITE,
                        false,
                    );
                }
                self.right(district(place), x + w, y + 222., 15., SOFT);
                self.run_in(head, vec2(x, y + 265.), w, 30., WHITE, true);
                self.lines(text, vec2(x, y + 305.), w.min(628.), 18., SOFT);
                self.box_at(x, y + 400., w, 1., SOFT, 0.2);
                self.diamond(vec2(x + 6., y + 425.), 6., accent, 1.);
                self.lines(action, vec2(x + 24., y + 431.), w - 24., 18., WHITE);
                if l != Lead::Story
                    && let Some(promise) = notes::waiting(p)
                {
                    self.text(promise, vec2(x, y + 491.), 16., SOFT, false);
                }
            }
            Page::Wardrobe => {
                if !s.pad {
                    self.text("Drag to turn", vec2(x, b.y + 566.), 15., SOFT, false);
                    self.text("Scroll to zoom", vec2(x, b.y + 586.), 15., SOFT, false);
                }
                for (hit, origin, size) in b.portrait() {
                    let hot = f.over == Some(hit);
                    let ink = if hot { GOLD } else { WHITE };
                    self.ink_button(origin, size, false, hot);
                    let center = origin + size * 0.5;
                    if let Hit::Turn(dir) = hit {
                        self.chevron(center, dir as f32, ink);
                    } else {
                        let key = if s.pad { "Y" } else { "V" };
                        let label = if f.flying { "Standing" } else { "In flight" };
                        let advance =
                            self.keycap(key, vec2(origin.x + 8., center.y), 14., ink) + 15.;
                        self.run_in(
                            label,
                            vec2(origin.x + advance, center.y + 5.),
                            size.x - advance - 8.,
                            16.,
                            ink,
                            false,
                        );
                    }
                }
            }
            Page::Colony | Page::Techniques => {
                let size = vec2(span.x, 277.);
                let tag = vec2(x, y + 482.);
                let (head, text) = if f.page == Page::Colony {
                    plates::colony(self, at, size, f.groups, f.row);
                    let group = if f.row == 2 {
                        "The third group takes the feint."
                    } else if f.groups.iter().any(|&g| g != f.groups[0]) {
                        "Mixed flock"
                    } else {
                        "Single species"
                    };
                    self.text(group, tag, 16., GOLD, false);
                    if f.groups[f.row] == Species::Spider {
                        (
                            "Silk spiders",
                            "Bank at speed. The spiders hold that corner for a moment. Call before the thread slips and they come straight back from the turn.",
                        )
                    } else if f.groups[f.row] == Species::Beetle {
                        (
                            "Porcelain beetles",
                            "Heavy wings swing wide on the way back. Turn early so their long arc catches what the starlings miss.",
                        )
                    } else {
                        (
                            "Starlings",
                            "The birds cut a close line through the turn. Leave a bell between you and the flock before you call.",
                        )
                    }
                } else {
                    plates::technique(self, at, size, f.row, f.tight);
                    self.technique_controls(s, b, p, tag);
                    notes::lesson(p, f.row, f.tight)
                };
                self.run_in(head, vec2(x, y + 322.), w, 28., WHITE, true);
                self.lines(text, vec2(x, y + 358.), w.min(628.), 17., SOFT);
            }
        }
    }
}

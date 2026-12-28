//! Keep the action rows stable. Give the selected item one sentence of
//! context and keep the device-specific navigation keys in a fixed footer.
use super::{
    Choice, FlightKeys, GOLD, Hud, LEFT, Panel, RIGHT, SOFT, Session, Style, WHITE, district, vec2,
};
#[cfg(feature = "dev-viewer")]
use crate::flight::sound::Cue;
use crate::flight::{folio, levels::Part};

fn explanation(s: &Session, item: Choice) -> &'static str {
    use Choice::*;
    match item {
        New if s.checkpoint.is_none() => "Learn to fly at the Aviary and meet the Bell Ox.",
        New => "Review what a new game will replace.",
        Continue => s
            .checkpoint
            .map_or("Begin at the Aviary.", folio::current_action),
        Practice => "Fly freely, try the bells or race the lanterns.",
        #[cfg(feature = "dev-viewer")]
        Inspect => "Play a scene, pause time and move the camera.",
        Settings => "Adjust controls, picture, camera and sound.",
        Quit => "Close Chimeflock.",
        Compare => "Try three ways to fly against the same Bell Ox.",
        Flight => "Follow six chimes through Festival Square.",
        DoubleTurn => "Read a false turn. Stop the rush high or low.",
        #[cfg(feature = "dev-viewer")]
        Rival => "It flies where you flew, one beat late.",
        #[cfg(feature = "dev-viewer")]
        Bats => "Wait half a beat. 4 swaps flocks. 5 tries the robe.",
        Bell => "Practice a ring, a rescue and an interrupt.",
        Runs => "Race across the roofs or under the bridge.",
        Controls => "Tune steering, remap buttons or hide the guides.",
        Look => "Adjust how quickly the camera turns.",
        Pitch => "Reverse up and down for the camera and flight.",
        Pilot if s.comparison.is_some() => "Training keeps Fly to aim for all three styles.",
        Pilot if s.records.free_look => "Look freely and control height separately.",
        Pilot => "Fly where you look. Steer to bend your path.",
        Guidance => match s.options.guidance {
            crate::flight::guidance::Level::Full => "Marks, words and keys for every next move.",
            crate::flight::guidance::Level::Light => {
                "Marks for aim and the next goal, without words."
            }
            crate::flight::guidance::Level::Off => "Only the world and the objective. No marks.",
        },
        Audio if !s.audio_available => "No audio output is available.",
        Audio => "Mute music, the festival and event sounds together.",
        Volume(_) if s.options.muted => "Sound is off. Your level is kept.",
        Volume(Part::Effects) => "Steps, wings, bells and menu sounds.",
        // A paused world is silent behind its menu. The title plays on.
        Volume(Part::Ambience) if !s.title => "Rain and wind. Resume to hear it.",
        Volume(Part::Ambience) => "Rain on the paving and wind at the mask.",
        Volume(Part::Music) if !s.title => "The score and the crowd. Resume to hear it.",
        Volume(Part::Music) => "The score and the distant crowd.",
        Sound => "Balance effects, weather and music.",
        Keys => "Choose an action, then press its new key.",
        Pad => "Change jump, landing, strike and group buttons.",
        Picture => "Set camera motion and the intensity of the scene.",
        #[cfg(feature = "dev-viewer")]
        Listen => "Hear a single cue on its own or through the rain.",
        Journal => "Map, quests, wardrobe, colony and techniques.",
        Reset if s.night.is_some() && s.comparison.is_none() => {
            "Start again at your last checkpoint."
        }
        Reset => "Start this attempt over.",
        Home => "Keep your discoveries and return to the Aviary.",
        Title => "Leave this activity and go to the title screen.",
        Night if s.checkpoint.is_none() => "Start your adventure at the Aviary.",
        Night => "Leave practice and load your saved journey.",
        Play => "Return to the same moment.",
        Zoom => "Move the camera closer to or farther from the Saint.",
        Motion => "Reduce camera motion, shake and speed effects.",
        Bloom => "Let bright lanterns cast a soft glow.",
        Reflection => "Show the lanterns in wet paving and water.",
        Rim => "Light the edges of the Saint and the flock.",
        Particles => "Show rain, sparks and traces of movement.",
        Back => "Go back one page.",
        _ => "",
    }
}

impl Hud {
    #[cfg_attr(not(feature = "dev-viewer"), allow(unused_variables))]
    pub(super) fn menu_details(&mut self, s: &Session, selected: usize, silent: bool) {
        let mid = self.size.y * 0.5;
        let active = s
            .panel
            .rows()
            .get(selected)
            .copied()
            .unwrap_or(Choice::Back);
        match s.panel {
            Panel::Styles => self.style_card(s, selected),
            Panel::Pass | Panel::Finish => {
                if let Some(test) = &s.comparison {
                    self.pass_record(test);
                }
            }
            Panel::Journey => {
                if let Some(n) = &s.night {
                    self.journal(s, n);
                }
            }
            Panel::Runs if selected < 2 => self.course_card(selected),
            Panel::Replace => {
                self.text(
                    "Starting over replaces your journey.",
                    vec2(LEFT, mid - 91.),
                    21.,
                    GOLD,
                    true,
                );
                self.text(
                    "Your settings, times and stamps stay.",
                    vec2(LEFT, mid - 56.),
                    16.,
                    WHITE,
                    false,
                );
            }
            Panel::Broken => {
                let (place, why) = if s.comparison.is_some() {
                    (
                        "Festival Square",
                        "This practice pass leaves your journey intact.",
                    )
                } else {
                    (
                        s.checkpoint.map_or("", |p| district(p.place)),
                        "Retry with a whole mask. Your discoveries stay.",
                    )
                };
                self.text(place, vec2(LEFT, mid + 72.), 22., GOLD, true);
                self.run_in(why, vec2(LEFT, mid + 102.), RIGHT - LEFT, 16., SOFT, false);
            }
            #[cfg(feature = "dev-viewer")]
            Panel::Listen => {
                let progress = format!("CUE  {:02}   /   {:02}", s.audio.index + 1, Cue::ALL.len());
                self.text(&progress, vec2(LEFT, mid + 178.), 14., GOLD, false);
                self.run_in(
                    s.audio.description(),
                    vec2(LEFT, mid + 211.),
                    RIGHT - LEFT,
                    16.,
                    WHITE,
                    false,
                );
            }
            Panel::Controls => self.control_guide(s, mid),
            _ => {}
        }
        let mut note = match s.panel {
            Panel::Runs => "Your journey stays at the last checkpoint.",
            Panel::Pass | Panel::Finish if s.comparison.as_ref().is_some_and(|t| t.double_turn) => {
                "Practice leaves your journey unchanged."
            }
            Panel::Pass | Panel::Finish if !s.pad => {
                "1   Carry          2   Launch          3   Wingbeat"
            }
            #[cfg(feature = "dev-viewer")]
            Panel::Listen if silent => "No audio output is available.",
            #[cfg(feature = "dev-viewer")]
            Panel::Listen if s.options.muted => "Turn on Game sound to hear this cue.",
            #[cfg(feature = "dev-viewer")]
            Panel::Listen if s.levels.get(Part::Effects) == crate::flight::levels::Volume::Off => {
                "Effects are off on the Sound page."
            }
            #[cfg(feature = "dev-viewer")]
            Panel::Listen => "Changing the cue plays a sample.",
            Panel::Keys | Panel::Pad => "If a binding is taken, the two actions swap.",
            Panel::Practice if s.night.is_some() && !s.title => {
                "Practice leaves your last checkpoint intact."
            }
            Panel::Broken | Panel::Replace | Panel::Styles => "",
            _ => explanation(s, active),
        };
        let mut color = SOFT;
        if let Some(msg) = s.save_note.filter(|_| s.panel.root()) {
            note = msg;
            color = GOLD;
        }
        // Reserve the glyph ascent and a full line of air after Back, even
        // on the twelve-row keyboard page.
        let bottom = self.button(s.panel, s.panel.rows().len() - 1);
        let baseline = (mid + 244.).max(bottom.top.y + bottom.span.y + 36.);
        self.run_in(note, vec2(LEFT, baseline), RIGHT - LEFT, 17., color, false);
        let y = mid + 310.;
        let blocked = s.panel == Panel::Journey && s.transition_committed();
        if blocked || s.binding.is_some() {
            let reason = if blocked {
                if s.night.as_ref().is_some_and(|n| n.in_bow()) {
                    "Resume to finish the bow and save."
                } else {
                    "Resume to finish crossing and save."
                }
            } else {
                match (s.panel, s.reserved) {
                    (Panel::Keys, true) => "Key unavailable. Try another or press Esc.",
                    (Panel::Keys, false) => "Press a new key. Esc cancels.",
                    (_, true) => "Button unavailable. Try A, B, X, LB or RB.",
                    (_, false) => "Press A, B, X, LB or RB. Start cancels.",
                }
            };
            self.run_in(reason, vec2(LEFT, y), RIGHT - LEFT, 15.5, GOLD, false);
            return;
        }
        self.menu_footer(s, y);
    }

    fn menu_footer(&mut self, s: &Session, y: f32) {
        if s.panel == Panel::Controls {
            let help = if s.pad {
                [("D-pad", "Browse / adjust"), ("A", "Choose"), ("B", "Back")]
            } else {
                [
                    ("Up / Down", "Browse"),
                    ("Left / Right", "Adjust"),
                    ("Esc", "Back"),
                ]
            };
            return self.binding_line(&help, y);
        }
        let choose = if s.pad { "A" } else { "Enter / click" };
        let back = if s.pad { "B" } else { "Esc" };
        let direction = if s.pad { "D-pad" } else { "Arrows" };
        let adjust = matches!(s.panel, Panel::Picture | Panel::Sound);
        #[cfg(feature = "dev-viewer")]
        let adjust = adjust || s.panel == Panel::Listen;
        let label = if adjust { "Adjust" } else { "Browse" };
        let mut keys = [(direction, label), (choose, "Choose"), (back, "Back")];
        let count = match s.panel {
            Panel::First | Panel::Title | Panel::Broken | Panel::Finish => 2,
            #[cfg(feature = "dev-viewer")]
            Panel::Listen if !s.pad => {
                keys[1] = ("Space", "Play");
                3
            }
            page if page.root() => {
                keys[2] = (back, "Resume");
                3
            }
            _ => 3,
        };
        self.binding_line(&keys[..count], y);
    }

    fn control_guide(&mut self, s: &Session, mid: f32) {
        let keys = FlightKeys::new(s);
        let takeoff = match s.style() {
            Style::Carry => "Hold to fly",
            Style::Launch => "Hold for speed. Release to fly.",
            Style::Wingbeat => "Tap to fly, tap again for speed.",
        };
        let pace = if s.pad { "L3" } else { s.keys.pace_key().1 };
        let retry = (if s.pad { "Select" } else { "R" }, "Retry");
        let strike = keys.strike.as_str();
        let special = if s.comparison.is_some() {
            [(strike, "Strike / meet step"), (keys.group, "Feint")]
        } else if s.practice.is_some() {
            [(strike, "Rescue graze"), retry]
        } else if s.title || s.night.is_some() && s.run.is_none() {
            [
                (strike, "Strike / invite"),
                (keys.group, "Change group / feint"),
            ]
        } else {
            [retry, (if s.pad { "Y" } else { "H" }, "Toggle display")]
        };
        let entries = [
            (keys.steer.as_str(), "Move"),
            (keys.grip, takeoff),
            match s.style() {
                Style::Carry => ("Release", "Surge and recall"),
                Style::Launch => (keys.call.as_str(), "Recall / cancel wind-up"),
                Style::Wingbeat => keys.recall(),
            },
            keys.height(),
            (keys.rise, "Jump"),
            (
                pace,
                if s.mouse_aim() {
                    "Walk / hover"
                } else {
                    "Walk"
                },
            ),
            (keys.land, "Land early"),
            special[0],
            special[1],
            (
                if s.pad { "R3" } else { "Tab / Middle click" },
                "Face marker",
            ),
        ];
        // Keep the selected option and its actual navigation controls on
        // the left. A separate reference reflects live remaps immediately.
        let x = self.size.x - 455.;
        let y = mid - 60.;
        self.plate(vec2(x - 19., y - 26.), vec2(428., 345.), super::DARK, 0.97);
        self.text("IN PLAY", vec2(x, y + 2.), 14., GOLD, false);
        self.right(s.style().name(), x + 389., y + 2., 15., WHITE);
        self.box_at(x, y + 15., 389., 1., SOFT, 0.22);
        for (i, (key, action)) in entries.into_iter().enumerate() {
            let baseline = y + 42. + i as f32 * 28.;
            // A four-key steering remap can borrow space from the short Move label.
            let split = (self.width(key, 16., false) + 12.).clamp(159., 320.);
            self.run_in(key, vec2(x, baseline), split - 12., 16., GOLD, false);
            self.run_in(
                action,
                vec2(x + split, baseline),
                389. - split,
                16.,
                WHITE,
                false,
            );
        }
    }

    fn binding_line(&mut self, keys: &[(&str, &str)], y: f32) {
        let width = |em| {
            keys.iter()
                .map(|(k, v)| self.keycap_width(k, em) + 7. + self.width(v, em, false))
                .sum::<f32>()
        };
        let mut em = 16.;
        let span = RIGHT - LEFT;
        let spaces = keys.len().saturating_sub(1) as f32;
        while em > 12. && width(em) + spaces * 12. > span {
            em -= 0.25;
        }
        let gap = ((span - width(em)) / spaces.max(1.)).min(24.);
        let mut x = LEFT;
        for &(key, action) in keys {
            x += self.keycap(key, vec2(x, y - em * 0.32), em, GOLD) + 7.;
            self.text(action, vec2(x, y), em, SOFT, false);
            x += self.width(action, em, false) + gap;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::journey::{CarpReel, Chapter, Lead, Place};

    #[test]
    fn continue_names_a_move_at_the_saved_stage_and_respects_a_detour() {
        let mut s = Session::welcome(Default::default(), None);
        let mut p = CarpReel::start().0.progress;
        p.finished = true;
        for (chapter, place, lead, landmark) in [
            (Chapter::Start, Place::Canal, Lead::Story, "ferryman"),
            (Chapter::Ticket, Place::Canal, Lead::Story, "bench"),
            (Chapter::Landing, Place::Canal, Lead::Story, "ferry"),
            (Chapter::Landing, Place::Opera, Lead::Story, "sisters"),
            (Chapter::Audience, Place::Opera, Lead::Story, "high loop"),
            (Chapter::East, Place::Opera, Lead::Story, "low loop"),
            (Chapter::Moon, Place::Opera, Lead::Story, "ferry"),
            (Chapter::Moon, Place::Canal, Lead::Song, "bridge"),
            (Chapter::Audience, Place::Canal, Lead::Ox, "north arch"),
            (Chapter::Audience, Place::Aviary, Lead::Ox, "gold arch"),
            (Chapter::Audience, Place::Aviary, Lead::Score, "green arch"),
            (Chapter::Home, Place::Canal, Lead::Story, "north arch"),
            (Chapter::Home, Place::Square, Lead::Story, "lit ring"),
            (Chapter::Home, Place::Canal, Lead::Song, "window"),
            // The dance is over once nothing is left to point at.
            (Chapter::Home, Place::Canal, Lead::Story, "Roam"),
        ] {
            p.upstream = false;
            p.place = place;
            p.outing.chapter = chapter;
            p.outing.danced = landmark == "Roam";
            p.outing.pin = lead;
            assert!(p.valid());
            s.checkpoint = Some(p);
            let note = explanation(&s, Choice::Continue);
            assert!(
                note.contains(landmark),
                "{chapter:?} {place:?} {lead:?}: {note}"
            );
            assert!(note.len() <= 46);
        }
    }
}

//! Labels, destinations and shortcuts have separate visual roles. Never
//! display a live shortcut on a page where that key means something else.
use super::{Choice, Panel, Session, Style, district, runs};
use crate::flight::{
    bindings::{COMMANDS, PAD_COMMANDS},
    levels::Part,
};
use cf_gameplay::flight::journey::Place;
use std::borrow::Cow;

pub(super) enum Tail {
    Plain,
    Link,
    Key(&'static str),
    Note(Cow<'static, str>),
    Adjust(Cow<'static, str>),
}

pub(super) fn row(s: &Session, choice: Choice, silent: bool) -> (&'static str, Tail) {
    use Choice::*;
    use Tail::*;
    let key = |kb, pad| Key(if s.pad { pad } else { kb });
    let kb = |label| if s.pad { Plain } else { Key(label) };
    let state = |value| Adjust(if value { "On" } else { "Off" }.into());
    let opt = s.options;
    let saved = || match s.checkpoint {
        Some(p) => ("Continue", Note(district(p.place).into())),
        None => ("New game", Plain),
    };
    match choice {
        New => ("New game", Plain),
        Continue | Night => saved(),
        Recover if s.comparison.is_some() => ("Retry the pass", key("R", "Select")),
        Home if s.comparison.is_some() => ("Compare flight", Link),
        Recover => ("Try again nearby", key("R", "Select")),
        Confirm => ("Replace this journey", Plain),
        Title => ("Title screen", Plain),
        Home => ("Return to the Aviary", Plain),
        Keys => ("Keyboard bindings", Link),
        Pad => ("Controller bindings", Link),
        Bind(i) => {
            let (command, button) = if s.panel == Panel::Keys {
                let action = match i {
                    4 => match s.style() {
                        Style::Launch => "Wind up / launch",
                        Style::Carry => "Hold to fly",
                        Style::Wingbeat => "Fly / wingbeat",
                    },
                    5 if s.mouse_aim() => "Jump",
                    6 if s.mouse_aim() => "Dive in Free look",
                    _ => COMMANDS[i],
                };
                (action, s.keys.key_name(i))
            } else {
                let action = if i == 0 && s.mouse_aim() {
                    "Jump"
                } else {
                    PAD_COMMANDS[i]
                };
                (action, s.keys.pad_name(i))
            };
            (
                command,
                if s.binding == Some(i) {
                    Note("Waiting...".into())
                } else {
                    Key(button)
                },
            )
        }
        Defaults => ("Restore defaults", Plain),
        Play => ("Resume", key("Esc", "Start")),
        Journal => ("Journal", Link),
        Practice => ("Practice", Link),
        Settings => ("Settings", Link),
        Compare => ("Compare flight", Link),
        Fly(Style::Launch) => (
            "Launch",
            Note(if s.pad { "Story" } else { "Story   /   2" }.into()),
        ),
        Fly(Style::Carry) => ("Carry", kb("1")),
        Fly(Style::Wingbeat) => ("Wingbeat", kb("3")),
        Flight => ("Free flight", kb("1")),
        DoubleTurn => ("Bell Ox encore", Link),
        #[cfg(feature = "dev-viewer")]
        Rival => ("The robe", Link),
        #[cfg(feature = "dev-viewer")]
        Bats => ("Velvet bats", Link),
        Bell => ("Bell practice", kb("2")),
        Runs => (
            if s.run.is_some() {
                "Change route"
            } else {
                "Lantern runs"
            },
            Link,
        ),
        Rooftops => ("Lantern Street", Note(runs::score(s, Place::Street).into())),
        River => ("Silk Canal", Note(runs::score(s, Place::Canal).into())),
        #[cfg(feature = "dev-viewer")]
        Inspect => ("Scene viewer", kb("I")),
        #[cfg(feature = "dev-viewer")]
        Listen => ("Sound check", kb("O")),
        Picture => ("Picture & camera", Link),
        Controls => ("Controls", Link),
        Sound => ("Sound", Link),
        Reset => {
            let action = if s.comparison.is_some() {
                "Retry the pass"
            } else if s.run.is_some() {
                "Restart run"
            } else if s.night.is_some() {
                "Retry checkpoint"
            } else {
                "Restart exercise"
            };
            (action, key("R", "Select"))
        }
        Quit => ("Quit", Plain),
        Back => (
            if s.panel == Panel::Replace {
                "Keep this journey"
            } else {
                "Back"
            },
            key("Esc", "B"),
        ),
        Look => (
            "Look sensitivity",
            Adjust(format!("{:.0}%", opt.sensitivity * 100.).into()),
        ),
        Zoom => (
            "Camera distance",
            Adjust(format!("{:.1} m", s.camera.distance).into()),
        ),
        Pitch => ("Invert vertical look", state(opt.invert)),
        Pilot => (
            if s.comparison.is_some() {
                "Story steering"
            } else {
                "Flight steering"
            },
            Adjust(
                if s.records.free_look {
                    "Free look"
                } else {
                    "Fly to aim"
                }
                .into(),
            ),
        ),
        Motion => ("Steady camera", state(opt.steady)),
        Guidance => ("Guidance", Adjust(opt.guidance.name().into())),
        Bloom => ("Lantern glow", state(opt.effects.bloom)),
        Rim => ("Rim lighting", state(opt.effects.rim)),
        Reflection => ("Wet reflections", state(opt.effects.reflections)),
        Particles => ("Rain & trails", state(opt.effects.particles)),
        Audio if silent => ("Game sound", Note("Unavailable".into())),
        Audio => ("Game sound", state(!opt.muted)),
        Volume(part) => (
            match part {
                Part::Effects => "Effects",
                Part::Ambience => "Rain & wind",
                Part::Music => "Music",
            },
            Adjust(s.levels.get(part).name().into()),
        ),
        #[cfg(feature = "dev-viewer")]
        Sample => ("Cue", Adjust(s.audio.name().into())),
        #[cfg(feature = "dev-viewer")]
        Collection => ("Collection", Adjust(s.audio.collection().into())),
        #[cfg(feature = "dev-viewer")]
        Audition => ("Play cue", key("Space", "A")),
        #[cfg(feature = "dev-viewer")]
        Pan => (
            "Stereo position",
            Adjust(
                match s.audio.pan {
                    -1 => "Left",
                    1 => "Right",
                    _ => "Center",
                }
                .into(),
            ),
        ),
        #[cfg(feature = "dev-viewer")]
        Mix => (
            "Background",
            Adjust(
                if s.audio.solo {
                    "Isolated"
                } else {
                    "With rain"
                }
                .into(),
            ),
        ),
    }
}

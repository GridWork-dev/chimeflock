//! One reading of the trial for the heading, the control strip and the key
//! beside the mask, so the three always describe the same step.
use super::{Act, Bout, Pose, Session, View};
use crate::flight::hud::{FlightKeys, Hud};
use cf_gameplay::flight::rival::{CRACKS, LIGHTS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Launch,
    Send,
    /// The scout is ahead. Fly past its light.
    Pass,
    /// Past the light. The robe is still on its way there.
    Hold,
    /// The robe flies beside the line. Curve across it, right if set.
    Turn(bool),
    Call,
    /// Called, with a bird still out.
    Run,
    Pause,
    Part,
    Approach,
    Watch,
    Chase,
    Leave,
    Bow,
    Done,
}

pub(super) fn step(s: &Session, bout: &Bout) -> Step {
    let r = &bout.rival;
    let flying = s.game.slipping();
    let gate = r.gate.filter(|g| !g.called);
    match r.act {
        Act::Caught => Step::Pause,
        Act::Recoil => Step::Part,
        Act::Meet | Act::Bow => Step::Bow,
        Act::Done => Step::Done,
        // Its bird can still be on the way as the robe lands.
        Act::Fly | Act::Open if r.danger().is_some() => Step::Leave,
        Act::Fly => Step::Chase,
        Act::Steps => Step::Watch,
        Act::Cross | Act::Ready => Step::Approach,
        _ if s.game.home() < 3 && !flying => Step::Run,
        _ if !flying => Step::Launch,
        _ => match gate {
            None => Step::Send,
            Some(g) if g.ready => Step::Call,
            Some(g) if g.passed() && r.side().is_some() => Step::Turn(r.side() == Some(1.)),
            Some(g) if r.act == Act::Open || g.passed() => Step::Hold,
            Some(_) => Step::Pass,
        },
    }
}

impl Step {
    pub(super) fn title(self, lights: u8, right: bool, bats: bool) -> &'static str {
        match self {
            Self::Launch if lights == 0 => "Take off. It follows you.",
            Self::Launch if lights == 1 && right => "It flies on your right now",
            Self::Launch if lights == 1 => "It flies on your left now",
            Self::Launch => "Now, while it rests",
            Self::Send if bats && lights == 2 => "Send bats past the robe",
            Self::Send if bats => "Send bats ahead",
            Self::Send if lights == 2 => "Send a bird past the robe",
            Self::Send => "Send a bird ahead",
            Self::Pass => "Fly past the light",
            Self::Hold if lights == 2 => "Wait for green",
            Self::Hold => "Wait for green",
            Self::Turn(true) => "Turn right, across the robe",
            Self::Turn(false) => "Turn left, across the robe",
            Self::Call => "Call it now",
            Self::Run => "Keep running until all are home",
            Self::Pause => "A light for its collar",
            Self::Part => "Never stop in the air",
            Self::Approach => "It leads now. Walk up to it.",
            Self::Watch => "Watch its line",
            Self::Chase => "Fly after it",
            Self::Leave => "Leave its line",
            Self::Bow => "It bows to you",
            Self::Done => "Its three lights are lit",
        }
    }
}

/// The one input that matters now, for the paper beside the mask. Coral says
/// it is about danger.
pub(super) fn near(
    step: Step,
    charging: bool,
    k: &FlightKeys,
) -> Option<(&str, &'static str, bool)> {
    match step {
        _ if charging => Some((k.grip, "Release", false)),
        Step::Launch => Some((k.grip, "Launch", false)),
        Step::Send => Some((k.group, "Send ahead", false)),
        Step::Call => Some((k.call.as_str(), "Call now", false)),
        Step::Turn(true) => Some((k.steer.as_str(), "Turn right", false)),
        Step::Turn(false) => Some((k.steer.as_str(), "Turn left", false)),
        Step::Run => Some((k.steer.as_str(), "Keep running", false)),
        Step::Leave => Some((k.steer.as_str(), "Leave the line", true)),
        _ => None,
    }
}

fn heading(lights: u8, bat: bool) -> &'static str {
    match lights {
        0 if bat => "BAT SCOUT   1 / 3",
        1 if bat => "BAT SCOUT   2 / 3",
        _ if bat => "BAT SCOUT   3 / 3",
        0 => "THE ROBE   1 / 3",
        1 => "THE ROBE   2 / 3",
        _ => "THE ROBE   3 / 3",
    }
}

#[test]
fn bats_keep_their_name_through_all_three_lights() {
    for i in 0..3 {
        assert_eq!(heading(i, true), format!("BAT SCOUT   {} / 3", i + 1));
        assert_eq!(heading(i, false), format!("THE ROBE   {} / 3", i + 1));
    }
}

impl Hud {
    pub(in crate::flight) fn rival(&mut self, s: &Session, bout: &Bout, p: Pose, v: View) {
        let r = &bout.rival;
        let step = step(s, bout);
        let line = step.title(r.lights, r.side() == Some(1.), s.game.bats()[2]);
        self.rival_heading(line, heading(r.lights, s.game.bats()[2]));
        self.rival_status(s, [r.lights, LIGHTS], [r.cracks, CRACKS]);
        if !s.options.guidance.words() {
            return;
        }
        let k = FlightKeys::new(s);
        let steer = k.steer.as_str();
        let hover = k.hover_or_height(s);
        let near = near(step, s.gesture.charging(), &k);
        let far: &[(&str, &str)] = &match step {
            Step::Launch => [(k.grip, "Tap to fly"), (steer, "Run")],
            Step::Send => [(k.group, "Send ahead"), (steer, "Steer")],
            Step::Pass | Step::Hold => [(steer, "Keep moving"), (&k.call, "Recall on green")],
            Step::Turn(_) => [(steer, "Turn"), (&k.call, "Recall on green")],
            Step::Call => [(&k.call, "Recall"), (steer, "Steer")],
            Step::Run => [(steer, "Keep running"), (k.focus, "Face the robe")],
            Step::Chase | Step::Leave => [(steer, "Steer"), hover],
            Step::Done => [
                (if s.pad { "Select" } else { "R" }, "Again"),
                (if s.pad { "Start" } else { "Esc" }, "Menu"),
            ],
            _ => [(steer, "Move"), (k.focus, "Face the robe")],
        };
        if step != Step::Bow {
            self.rival_keys(far);
        }
        if let Some((key, word, coral)) = near
            && let Some(at) = v
                .project(p.center())
                .filter(|q| q.min_element() >= 0. && q.max_element() <= 1.)
        {
            // It follows from behind and rests ahead.
            let way = if r.act == Act::Open { 1. } else { -1. };
            self.rival_key_at(at, key, word, coral, (step == Step::Call).then_some(way));
        }
    }
}

//! One decision for the words around flight: the title and sub-line from
//! the plan, the control strip and the timing word at the mask. The HUD
//! draws what this returns and makes no choices of its own.
use super::{Plan, Step, canal_turn_back, lens, outing, plan};
use crate::flight::{
    comparison::{Comparison, Style},
    gesture::Style as Gesture,
    hud::FlightKeys,
    session::Session,
};
use cf_gameplay::flight::{
    Pose, Species,
    ceremony::{Ceremony, Lesson, Phase},
    journey::{
        CarpPhase, Chapter, Journey, Lead, Place,
        finale::{self, Finale},
        lesson,
        opera::{Act, Adjustment, reprise},
        waters::Roof,
    },
};

/// The control strip as key and action pairs, in reading order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::flight) struct Strip(pub Vec<(String, String)>);

/// The binding that moves beside the mask for one timed decision.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::flight) struct Timing {
    pub key: String,
    pub word: &'static str,
    /// Coral for a strike, jade for every other timed input.
    pub strike: bool,
}

pub(in crate::flight) struct Brief {
    pub plan: Plan,
    pub hints: Strip,
    pub timing: Option<Timing>,
}

/// Everything the journey HUD says this frame. `mask` is true when the
/// mask is inside the frame. A timed input moves its binding from the
/// strip to the mask only while the mask is visible.
pub(in crate::flight) fn brief(
    s: &Session,
    n: &Journey,
    p: Pose,
    captured: bool,
    mask: bool,
) -> Brief {
    let plan = plan(s, n, p);
    let words = s.options.guidance.words();
    let keys = FlightKeys::new(s);
    let timing = if words && mask {
        timing(s, n, p, &keys)
    } else {
        None
    };
    let mut hints = Strip::default();
    if !words {
    } else if timing.is_none() {
        hints.actions(s, n, p, captured);
    } else if s.gesture.charging() {
        // The near-mask release replaces only the grip prompt. Keep the
        // draw and an escape from a mismatched approach.
        hints.hints(&[(&keys.steer, "Line up"), (&keys.call, "Cancel")]);
    } else if let Some(f) = n.finale {
        // Nothing in the dance is hurried. Keep the other controls for
        // this act beside the one that moved to the mask.
        hints.dance(s, n, p, &keys, f);
        hints.0.remove(0);
    }
    Brief {
        plan,
        hints,
        timing,
    }
}

fn timing(s: &Session, n: &Journey, p: Pose, keys: &FlightKeys) -> Option<Timing> {
    let say = |key: &str, word, strike| {
        Some(Timing {
            key: key.to_owned(),
            word,
            strike,
        })
    };
    if let Some(f) = n.finale {
        let charging = s.gesture.charging();
        return match f.act {
            _ if charging && f.act != finale::Act::Leap => None,
            finale::Act::Waiting if n.dance_invitation(&s.game, p) => {
                say(&keys.strike, "Join", false)
            }
            finale::Act::Steps if on_foot(s) => say(&keys.steer, "Step", false),
            finale::Act::Leap if charging => say(keys.grip, "Release", false),
            finale::Act::Leap => say(keys.grip, "Launch", false),
            finale::Act::Air if s.game.slipping() => say(&keys.call, "Recall", false),
            _ => None,
        };
    }
    if let Some(o) = &n.ox {
        let charging = s.gesture.charging();
        let release = o.phase == Phase::Sweep
            && o.time < 1.
            && !o.answered
            && !o.crossed
            && o.loose <= 0.
            && !o.awaiting_return()
            && p.home == [true; 3]
            && charging;
        if o.double_turn && o.phase == Phase::Tell && !o.planted() {
            return None;
        }
        return if lens::strike(s).is_some() {
            say(&keys.strike, "Strike", true)
        } else if o.check_open(&s.game) && !charging {
            say(&keys.strike, "Meet step", false)
        } else if release {
            say(keys.grip, "Release", false)
        } else if !o.release_now() {
            None
        } else if !s.separate_call() {
            // Carry can be held with the mouse, key or trigger.
            say("Release", "Recall", false)
        } else {
            say(&keys.call, "Recall", false)
        };
    }
    if n.progress.place != Place::Opera || s.gesture.charging() {
        return None;
    }
    match n.hall.act {
        Act::Race { gates: 3, .. } if n.hall.landing == reprise::Landing::Drop => {
            say(keys.land, "Drop", false)
        }
        Act::Braced if n.hall.stitch_ready => say(&keys.call, "Recall", false),
        _ => None,
    }
}

/// Only a footfall on the paving counts as one of the two steps.
fn on_foot(s: &Session) -> bool {
    s.game.grounded() && !s.game.slipping()
}

impl Strip {
    pub(in crate::flight) fn hints(&mut self, pairs: &[(&str, &str)]) {
        self.0 = pairs
            .iter()
            .map(|(key, action)| ((*key).to_owned(), (*action).to_owned()))
            .collect();
    }

    pub(in crate::flight) fn pairs(&self) -> Vec<(&str, &str)> {
        self.0
            .iter()
            .map(|(k, a)| (k.as_str(), a.as_str()))
            .collect()
    }

    pub(in crate::flight) fn actions(&mut self, s: &Session, n: &Journey, p: Pose, captured: bool) {
        let keys = FlightKeys::new(s);
        if s.gesture.charging() {
            self.charge_hints(s, &keys);
            return;
        }
        if let Some(f) = n.finale
            && self.dance(s, n, p, &keys, f)
        {
            return;
        }
        if self.outing_actions(s, n, p, &keys) {
            return;
        }
        if let Some(o) = &n.ox {
            return self.bell(s, o, p, &keys, captured);
        }
        let action = keys.strike.as_str();
        let run = keys.steer.as_str();
        let look = if s.pad {
            "RS"
        } else if captured {
            "Mouse"
        } else {
            "Click"
        };
        let focus = keys.focus;
        let flying = s.game.slipping();
        let returning = !flying && s.game.home() < 3;
        if n.pending_group().is_some() {
            if flying {
                self.hints(&[(run, "Keep moving"), keys.recall()]);
            } else {
                self.hints(&[(run, "Steer the return")]);
            }
        } else if n.at_perch(p) {
            let group = keys.group;
            let slot = n.progress.groups[n.group];
            let swap = match (slot, n.progress.cycle(slot, 1)) {
                (Species::Starling, Species::Beetle) => "Trade starlings for beetles",
                (Species::Beetle, Species::Starling) => "Trade beetles for starlings",
                (Species::Beetle, Species::Spider) => "Trade beetles for spiders",
                (Species::Starling, Species::Spider) => "Trade starlings for spiders",
                (Species::Spider, Species::Beetle) => "Trade spiders for beetles",
                (Species::Spider, Species::Starling) => "Trade spiders for starlings",
                _ => "Keep this group",
            };
            self.hints(&[
                (group, "Choose group"),
                (action, swap),
                if flying {
                    keys.recall()
                } else {
                    keys.takeoff()
                },
            ]);
        } else if n.double_invitation(p) {
            self.hints(&[(action, "Bell Ox encore"), (run, "Continue")]);
        } else if n.invitation(p) {
            self.hints(&[(action, "Dance again"), (run, "Continue")]);
        } else if n.progress.place == Place::Canal && n.carp.phase() == CarpPhase::Follow {
            self.hints(&[
                (run, "Lead through the light"),
                (focus, "Face lanterns"),
                if flying {
                    keys.recall()
                } else {
                    keys.takeoff()
                },
            ]);
        } else if n.progress.place == Place::Canal
            && n.carp.inviting()
            && (!canal_turn_back(n) || s.game.feint_group().is_some())
        {
            let dive = n.carp.phase() == CarpPhase::Dive;
            if n.carp.tracking_scout() {
                self.hints(&[
                    (focus, "Watch the turn"),
                    (run, "Stay close"),
                    keys.hover_or_height(s),
                    keys.recall(),
                ]);
            } else if s.game.feint_group().is_some() {
                self.hints(&[
                    (&keys.call, "Recall to try again"),
                    (focus, "Face the dive"),
                ]);
            } else if flying {
                self.hints(&[
                    (
                        keys.group,
                        if dive {
                            "Feint now"
                        } else {
                            "Feint as it dives"
                        },
                    ),
                    (focus, "Face the dive"),
                    keys.hover_or_height(s),
                    keys.recall(),
                ]);
            } else {
                self.hints(&[
                    (
                        keys.grip,
                        if dive { "Tap to fly" } else { "Prepare to fly" },
                    ),
                    (keys.group, "Feint in flight"),
                    (focus, "Face the dive"),
                ]);
            }
        } else if n.progress.place == Place::Garden && !n.progress.trusted {
            if flying {
                self.hints(&[
                    (
                        if s.mouse_aim() { "Aim down" } else { keys.dive },
                        "Descend",
                    ),
                    (&keys.call, "Recall and follow"),
                ]);
            } else {
                self.hints(&[(focus, "Find beetle"), (run, "Follow"), (look, "Look")]);
            }
        } else if flying {
            self.flying_hints(s, &keys);
        } else if returning {
            self.hints(&[
                (run, "Steer the return"),
                (keys.land, "Land early"),
                (focus, "Face marker"),
            ]);
        } else if !n.progress.fitted {
            self.hints(&[
                (run, "Run"),
                keys.takeoff(),
                keys.recall(),
                (focus, "Face the stray"),
            ]);
        } else {
            self.hints(&[
                (run, "Run"),
                keys.takeoff(),
                (focus, "Face marker"),
                if s.pad {
                    (keys.rise, "Jump")
                } else {
                    (s.keys.pace_key().1, "Walk")
                },
            ]);
        }
    }

    /// The control strip for the last dance. The first pair is the binding
    /// that moves beside the mask while the mask is in view.
    fn dance(&mut self, s: &Session, n: &Journey, p: Pose, k: &FlightKeys, f: Finale) -> bool {
        use finale::Act;
        let steer = k.steer.as_str();
        let look = (if s.pad { "RS" } else { "Mouse" }, "Look around");
        match f.act {
            Act::Waiting if n.dance_invitation(&s.game, p) => {
                self.hints(&[(&k.strike, "Join the dance"), (steer, "Move on")]);
            }
            Act::Waiting => return false,
            Act::Steps if on_foot(s) => {
                self.hints(&[(steer, "Walk two steps"), look]);
                if !s.pad {
                    self.0
                        .push((s.keys.pace_key().1.to_owned(), "Slow walk".to_owned()));
                }
            }
            Act::Steps if s.game.slipping() => {
                self.hints(&[k.recall(), (steer, "Steer"), (k.land, "Land early")]);
            }
            Act::Steps => self.hints(&[(k.land, "Land"), (steer, "Steer the return")]),
            Act::Echo => self.hints(&[(k.focus, "Face the Ox"), look]),
            Act::Leap => self.hints(&[k.takeoff(), (steer, "Line up"), k.height()]),
            Act::Air if s.game.slipping() => {
                self.hints(&[
                    k.recall(),
                    (steer, "Steer"),
                    k.height(),
                    k.hover_or_height(s),
                ]);
                // Free look steers height with the same pair of keys.
                self.0.dedup();
            }
            Act::Air => self.hints(&[(steer, "Steer the return"), (k.land, "Land early")]),
            // The card has the foot of the screen to itself.
            Act::Close => {}
        }
        true
    }

    fn rope_hints(&mut self, s: &Session, k: &FlightKeys, adjustment: Adjustment) {
        let retry = (k.call.as_str(), "Recall to retry");
        let back = (k.steer.as_str(), "Back up");
        let hover = k.hover_or_height(s);
        match adjustment {
            Adjustment::Low | Adjustment::High => {
                let low = adjustment == Adjustment::Low;
                let height = match (s.mouse_aim(), low) {
                    (true, true) => (k.altitude.as_str(), "Aim higher"),
                    (true, false) => (k.altitude.as_str(), "Aim lower"),
                    (false, true) => (k.rise, "Climb"),
                    (false, false) => (k.dive, "Dive"),
                };
                // The lens can turn under brake, but the mask stays level
                // until the player releases that particular control.
                let release = (hover.0, "Release hover");
                let keys = [back, height, release, retry];
                if s.mouse_aim() && s.controls.slow() {
                    self.hints(&keys[usize::from(!low)..]);
                } else if low {
                    self.hints(&[back, height, retry]);
                } else {
                    self.hints(&[height, retry]);
                }
            }
            Adjustment::Steady => self.hints(&[hover, (&k.steer, "Ease off"), retry]),
            Adjustment::Wide => {
                self.hints(&[(&k.steer, "Line up"), (k.focus, "Face marker"), retry])
            }
            Adjustment::Near | Adjustment::Room => self.hints(&[back, retry]),
        }
    }

    /// The control strip for the Bell Ox, mapped from the same step as the
    /// title so the two never disagree.
    fn bell(&mut self, s: &Session, o: &Ceremony, p: Pose, keys: &FlightKeys, captured: bool) {
        let step = super::step(s, o, p);
        let flying = s.game.slipping();
        let run = keys.steer.as_str();
        let focus = keys.focus;
        let recall = if s.separate_call() {
            keys.recall()
        } else {
            ("Release", "Recall")
        };
        if o.double_turn {
            if flying {
                self.hints(&[keys.height(), recall]);
            } else if o.check_open(&s.game) {
                self.hints(&[(run, "Steer"), (&keys.strike, "Meet hoof"), keys.takeoff()]);
            } else {
                self.hints(&[(run, "Steer"), keys.takeoff()]);
            }
            return;
        }
        let early = matches!(
            step,
            Step::Cross | Step::Loose | Step::Release | Step::Return | Step::Hold | Step::Meet
        );
        match step {
            Step::Cross => {
                let cross = (run, "Cross the sweep");
                if o.carrying_sweep() {
                    self.hints(&[cross]);
                } else if flying {
                    self.hints(&[cross, keys.height()]);
                } else {
                    let flight = match s.style() {
                        Gesture::Launch => keys.takeoff(),
                        Gesture::Carry => (keys.grip, "Hold to fly"),
                        Gesture::Wingbeat => (keys.grip, "Tap to fly"),
                    };
                    self.hints(&[flight, cross]);
                }
                return;
            }
            Step::Meet => {
                return self.hints(&[(&keys.strike, "Meet step"), (run, "Swing wide")]);
            }
            _ if !early
                && s.comparison.is_none()
                && o.time_for_feint()
                && (o.lesson != Lesson::Charge || o.rematch())
                && flying
                && s.game.feint_group().is_none() =>
            {
                return self.hints(&[
                    (
                        keys.group,
                        if o.wary_side().is_some() {
                            "Try the other side"
                        } else {
                            "Feint low to one side"
                        },
                    ),
                    (run, "Bank away"),
                    keys.height(),
                    recall,
                ]);
            }
            Step::Lane if flying => {
                return self.hints(&[
                    (run, "Leave the marked lane"),
                    keys.height(),
                    (focus, "Face bell"),
                    recall,
                ]);
            }
            _ => {}
        }
        if let Some(test) = &s.comparison {
            return self.test_hints(s, keys, test, o);
        }
        let look = if s.pad {
            "RS"
        } else if captured {
            "Mouse"
        } else {
            "Click"
        };
        match step {
            Step::Loose if lens::strike(s).is_some() => {
                self.hints(&[(&keys.strike, "Strike in passing")]);
            }
            Step::Loose => self.hints(&[
                (focus, "Face bell"),
                if flying {
                    (run, "Close the gap")
                } else {
                    (keys.grip, "Launch close")
                },
            ]),
            Step::Release => self.hints(&[(&keys.call, "Recall now"), (run, "Steer the return")]),
            Step::Return | Step::Hold => self.hints(&[(run, "Steer the return")]),
            Step::RunUp(_) => self.hints(&[(run, "Run out"), (focus, "Face opening")]),
            Step::Rounding => self.hints(&[(keys.grip, "Tap to launch"), (focus, "Face far bell")]),
            Step::Pivot => self.hints(&[
                (focus, "Face far bell"),
                (run, "Line up"),
                if flying {
                    keys.recall()
                } else {
                    (keys.grip, "Wind up")
                },
            ]),
            Step::Recover => self.hints(&[(run, "Reposition"), (focus, "Find Ox")]),
            _ if o.answered => self.hints(&[(run, "Clear the arc"), (look, "Look")]),
            _ if flying => self.hints(&[
                (focus, "Face bell"),
                (run, "Steer"),
                keys.height(),
                keys.recall(),
            ]),
            _ => self.hints(&[(focus, "Face bell"), keys.takeoff()]),
        }
    }

    /// The keeper's control strip, mapped from the same step as its title.
    fn keeper(&mut self, s: &Session, step: outing::Keeper, k: &FlightKeys) {
        use outing::Keeper;
        let hover = k.hover_or_height(s);
        match step {
            Keeper::Send => self.hints(&[(k.group, "Release to send"), hover]),
            Keeper::Cast => self.hints(&[hover, (k.focus, "Watch the pearl")]),
            Keeper::Stitch => self.hints(&[hover, (&k.call, "Close the seam")]),
            Keeper::Hold => self.hints(&[hover, (k.focus, "Watch seam")]),
            Keeper::Steady => self.hints(&[hover, (&k.steer, "Line up")]),
            Keeper::Level => self.hints(&[(k.focus, "Face tassel"), (hover.0, "Release to fly")]),
            Keeper::Braced => self.hints(&[(k.focus, "Face tassel"), (&k.steer, "Steer"), hover]),
            Keeper::Reel => self.hints(&[(&k.steer, "Hold the far side")]),
            Keeper::Loom if !s.game.slipping() => self.hints(&[(k.grip, "Lift off"), hover]),
            Keeper::Loom if s.game.feint_group().is_some() => {
                self.hints(&[(&k.call, "Recall and retry")])
            }
            Keeper::Loom => self.hints(&[hover, (k.focus, "Face pearl"), (k.group, "Tap Feint")]),
        }
    }

    pub(in crate::flight) fn outing_actions(
        &mut self,
        s: &Session,
        n: &Journey,
        p: Pose,
        k: &FlightKeys,
    ) -> bool {
        let state = n.progress;
        let pin = outing::active_lead(n);
        if !state.opened() || s.run.is_some() || s.comparison.is_some() {
            return false;
        }
        let flying = s.game.slipping();
        let aim = (k.focus, "Face marker");
        let hover = k.hover_or_height(s);
        if let Some(press) = outing::action(s, n, p) {
            self.hints(&[(&k.strike, press), (&k.steer, "Move on")]);
            return true;
        }
        if state.place == Place::Opera && state.outing.chapter == Chapter::Home {
            if let Some(step) = outing::keeper(s, n, p) {
                self.keeper(s, step, k);
                return true;
            }
            match n.hall.act {
                Act::Ready => self.hints(&[
                    (k.focus, "Face first fan"),
                    (k.grip, "Launch"),
                    (&k.steer, "Walk away to cancel"),
                ]),
                Act::Race { gates: 3, .. } if n.hall.landing == reprise::Landing::Drop => {
                    self.hints(&[(k.land, "Drop to carpet"), (&k.steer, "Hold line")])
                }
                Act::Race { gates: 3, .. } if flying => {
                    self.hints(&[(k.focus, "Face rail"), hover, (&k.steer, "Over carpet")])
                }
                Act::Race { gates: 3, .. } => self.hints(&[(&k.steer, "Land on carpet")]),
                Act::Race { .. } if flying && n.hall.return_side(p).is_some() => self.hints(&[
                    (k.focus, "Face approach"),
                    k.height(),
                    (&k.steer, "Circle back"),
                ]),
                Act::Race { .. } if flying => {
                    self.hints(&[(k.focus, "Face fan"), k.height(), (&k.steer, "Steer")])
                }
                Act::Race { .. } => self.hints(&[(&k.steer, "Land to retry")]),
                Act::Idle
                    if n.hall.last_result(n.age) == Some(reprise::Beat::Slipped)
                        && s.game.feint_group().is_some() =>
                {
                    self.hints(&[(&k.call, "Recall to retry"), (k.focus, "Find cradle")])
                }
                Act::Idle if matches!(pin, Lead::Race | Lead::Silk | Lead::Encore) => {
                    self.hints(&[
                        aim,
                        if flying && pin != Lead::Silk {
                            (k.land, "Land")
                        } else if flying && s.mouse_aim() {
                            hover
                        } else if flying {
                            (&k.steer, "Steer")
                        } else {
                            k.takeoff()
                        },
                        k.height(),
                    ]);
                }
                _ => return self.other_actions(s, n, p, k),
            }
            return true;
        }
        self.other_actions(s, n, p, k)
    }

    fn other_actions(&mut self, s: &Session, n: &Journey, p: Pose, k: &FlightKeys) -> bool {
        let state = n.progress;
        let pin = outing::active_lead(n);
        let flying = s.game.slipping();
        let glide = if flying { k.recall() } else { k.takeoff() };
        let aim = (k.focus, "Face marker");
        let hover = k.hover_or_height(s);
        if n.at_perch(p) || n.pending_group().is_some() {
            return false;
        }
        if flying
            && state.place == Place::Opera
            && pin == Lead::Secret
            && n.hall.retry_vanes(&s.game)
        {
            self.hints(&[(&k.call, "Recall and retry"), (k.focus, "Face the ring")]);
            return true;
        }
        if flying && let Some((side, tight)) = s.game.feint_choice() {
            let vanes = pin == Lead::Secret && n.hall.sending_to_vanes();
            if side == 0. || vanes && side < 0. {
                self.hints(&[
                    (k.group, "Keep holding"),
                    (
                        &k.steer,
                        if vanes {
                            "Steer right"
                        } else {
                            "Steer to one side"
                        },
                    ),
                    k.recall(),
                ]);
                return true;
            }
            let turn = if tight {
                "Tight bend ready"
            } else {
                "Wide bend ready"
            };
            self.hints(&[(&k.steer, turn), (k.group, "Release to send"), k.recall()]);
            return true;
        }
        if n.ox.is_some() {
            return false;
        }
        if outing::riding_wind(n) {
            self.hints(&[(&k.steer, "Ride the wind"), k.recall()]);
            return true;
        }
        if outing::escort(n, pin) {
            if n.carp.waiting_for_carp() {
                if flying {
                    self.hints(&[hover, k.recall()]);
                } else {
                    self.hints(&[(&k.steer, "Stay close")]);
                }
                return true;
            }
            if n.carp.retry_lamps().is_some() {
                self.hints(&[(k.focus, "Face the turn"), (&k.steer, "Circle back"), glide]);
                return true;
            }
            return false;
        }
        let practising = outing::practice(n, p);
        if practising
            || state.place == Place::Canal
                && matches!(pin, Lead::Story | Lead::Carp)
                && n.carp.teaching()
                && !state.outing.curve
        {
            if !flying {
                self.hints(&[aim, k.takeoff(), (k.group, "Hold in flight")]);
            } else if s.game.feint_arrived() {
                if practising || lesson::ready(n, &s.game) {
                    self.hints(&[(&k.call, "Call at two jade wings")]);
                } else {
                    self.hints(&[(&k.call, "Recall and retry"), (k.focus, "Face reed")]);
                }
            } else if s.game.feint_group().is_some() {
                self.hints(&[
                    hover,
                    (k.focus, if practising { "Face post" } else { "Face reed" }),
                    k.recall(),
                ]);
            } else {
                self.hints(&[
                    hover,
                    (k.group, "Hold feint"),
                    (&k.steer, "Steer aside"),
                    k.recall(),
                ]);
            }
            return true;
        }
        if state.place == Place::Garden && !state.trusted && pin != Lead::Story
            || state.place == Place::Canal && pin == Lead::Ox
        {
            self.hints(&[aim, glide, (&k.steer, "Take the arch")]);
            return true;
        }
        if !state.finished {
            return false;
        }
        match state.place {
            Place::Opera if state.outing.chapter == Chapter::Landing && pin == Lead::Story => {
                self.hints(&[
                    aim,
                    if s.game.grounded() {
                        (&k.steer, "Walk to sisters")
                    } else {
                        (k.land, "Land by the sisters")
                    },
                    (&k.strike, "Speak"),
                ]);
            }
            Place::Opera
                if matches!(pin, Lead::Score | Lead::Secret | Lead::Encore)
                    || matches!(state.outing.chapter, Chapter::Audience | Chapter::East)
                        && pin == Lead::Story =>
            {
                if !flying {
                    self.hints(&[aim, k.takeoff(), k.height()]);
                } else if pin == Lead::Score {
                    self.hints(&[k.height(), aim, k.recall()]);
                } else if pin == Lead::Secret && !state.outing.curve {
                    self.hints(&[aim, k.height(), k.recall()]);
                } else if pin == Lead::Secret && n.hall.sending_to_vanes() {
                    self.hints(&[hover, (k.focus, "Watch the turn")]);
                } else if pin == Lead::Secret {
                    self.hints(&[
                        (k.group, "Hold feint"),
                        (&k.steer, "Bend right"),
                        hover,
                        k.recall(),
                    ]);
                } else if n.hall.aligned {
                    self.hints(&[(&k.call, "Pull now")]);
                } else if let Some(adjustment) = n.hall.setup {
                    self.rope_hints(s, k, adjustment);
                } else if s.game.feint_arrived() {
                    self.hints(&[(&k.call, "Recall and retry"), aim]);
                } else if s.game.feint_group().is_some() {
                    self.hints(&[hover, (k.focus, "Watch the loop")]);
                } else {
                    self.hints(&[aim, hover, (k.group, "Send through")]);
                }
            }
            Place::Canal if pin == Lead::Story && n.carp.inviting() && n.carp.tracking_scout() => {
                return false;
            }
            Place::Canal if pin == Lead::Fish && n.carp.phase() == CarpPhase::Trusted => {
                if n.waters.chase.is_some() {
                    self.hints(&[(k.focus, "Watch the far bank")]);
                } else {
                    self.hints(&[(k.focus, "Face the child"), glide, hover]);
                }
            }
            Place::Canal if pin == Lead::Carp || pin == Lead::Fish => return false,
            Place::Canal if pin == Lead::Weaver => {
                let w = &n.waters.weaver;
                if flying && w.through() && w.exposed() {
                    self.hints(&[
                        (&k.call, "Call through knot"),
                        (&k.steer, "Steer the return"),
                    ]);
                } else if flying && (w.drawn() || w.checked()) {
                    if w.exposed() {
                        self.hints(&[(k.focus, "Face the gap"), (&k.steer, "Bank through")]);
                    } else {
                        self.hints(&[hover, (k.focus, "Watch the hem")]);
                    }
                } else if flying {
                    self.hints(&[
                        (k.group, "Feint"),
                        (&k.steer, "Bank through"),
                        hover,
                        k.recall(),
                    ]);
                } else if w.checked() && w.exposed() && s.game.home() == 3 {
                    self.hints(&[(k.grip, "Launch now"), k.recall()]);
                } else {
                    self.hints(&[aim, (&k.strike, "Meet second tap"), (k.grip, "Launch")]);
                }
            }
            Place::Canal if pin == Lead::Song && flying => {
                if n.waters.through_paper() {
                    self.hints(&[(&k.steer, "Skim low and turn"), hover, k.recall()]);
                } else if s.game.feint_group().is_some() {
                    self.hints(&[(k.focus, "Watch the paper"), hover, k.recall()]);
                } else {
                    self.hints(&[aim, (k.group, "Send past paper"), hover, k.recall()]);
                }
            }
            Place::Canal if pin == Lead::Roof && !s.game.grounded() => {
                if matches!(n.waters.roof, Roof::Tiles(_)) {
                    self.hints(&[aim, (k.land, "Land running"), glide]);
                } else {
                    self.hints(&[aim, (&k.steer, "Bank"), k.height(), glide]);
                }
            }
            Place::Canal | Place::Opera => {
                self.hints(&[
                    aim,
                    glide,
                    if flying {
                        k.height()
                    } else {
                        (&k.steer, "Approach")
                    },
                ]);
            }
            _ => return false,
        }
        true
    }

    pub(in crate::flight) fn flying_hints(&mut self, s: &Session, keys: &FlightKeys) {
        self.hints(&[
            (&keys.steer, "Steer"),
            keys.height(),
            keys.recall(),
            if s.mouse_aim() {
                keys.hover_or_height(s)
            } else {
                (keys.land, "Land early")
            },
        ]);
    }

    pub(in crate::flight) fn charge_hints(&mut self, s: &Session, keys: &FlightKeys) {
        let ready = s.gesture.wind >= 1.;
        let pivot = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .is_some_and(|o| o.phase == cf_gameplay::flight::ceremony::Phase::Pivot);
        let prompt = if pivot {
            "Release on the pulse"
        } else if ready {
            "Release to launch"
        } else {
            "Hold for speed, release to fly"
        };
        self.hints(&[
            (keys.grip, prompt),
            if pivot {
                (keys.focus, "Face far bell")
            } else {
                (&keys.steer, "Line up")
            },
            (&keys.call, "Cancel"),
        ]);
    }

    fn test_hints(&mut self, s: &Session, keys: &FlightKeys, test: &Comparison, o: &Ceremony) {
        let grip = keys.grip;
        let call = if test.style.separate() {
            keys.call.as_str()
        } else {
            "Release"
        };
        let strike = keys.strike.as_str();
        let focus = keys.focus;
        let retry = if s.pad { "Select" } else { "R" };
        let switch = if s.pad { "Start" } else { "1   2   3" };
        let run = keys.steer.as_str();
        let next = match test.style {
            Style::Carry => (grip, "Hold to fly"),
            Style::Launch => keys.takeoff(),
            Style::Wingbeat if s.game.slipping() => (grip, "Wingbeat"),
            Style::Wingbeat => (grip, "Tap to fly"),
        };
        // Compare reads the same Bell Ox step as the title and the story strip.
        let step = super::step(s, o, s.game.pose);
        if step == Step::Loose && lens::strike(s).is_some() {
            self.hints(&[
                (strike, "Save the graze"),
                (focus, "Face bell"),
                (retry, "Retry"),
            ]);
        } else if step == Step::Release {
            self.hints(&[
                (
                    call,
                    if test.style.separate() {
                        "Recall now"
                    } else {
                        "Surge and recall"
                    },
                ),
                (run, "Steer the return"),
            ]);
        } else if matches!(step, Step::Return | Step::Hold) {
            self.hints(&[(run, "Steer the return")]);
        } else if step == Step::Loose {
            self.hints(&[(focus, "Face bell"), (run, "Close the gap")]);
        } else if step == Step::Pivot {
            self.hints(&[
                (focus, "Face far bell"),
                (run, "Line up"),
                (
                    next.0,
                    if test.style == Style::Launch {
                        "Wind up"
                    } else {
                        "Fly on the pulse"
                    },
                ),
            ]);
        } else if o.answered {
            self.hints(&[(run, "Clear the arc")]);
        } else if s.game.slipping() {
            let aim = if s.pad { "Right stick" } else { "Mouse" };
            if test.style == Style::Wingbeat {
                self.hints(&[(aim, "Aim"), (run, "Steer"), next, (call, "Recall")]);
            } else {
                self.hints(&[
                    (aim, "Aim"),
                    (run, "Steer"),
                    (
                        call,
                        if test.style.separate() {
                            "Recall"
                        } else {
                            "Surge and recall"
                        },
                    ),
                ]);
            }
        } else {
            self.hints(&[
                next,
                (
                    call,
                    if test.style.separate() {
                        "Recall"
                    } else {
                        "Surge and recall"
                    },
                ),
                (focus, "Face bell"),
                (retry, "Retry"),
                (switch, "Change style"),
            ]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::guidance::Level;
    use cf_gameplay::flight::HZ;

    // Follow both recorded return lines and read the title and the strip
    // from the same decision on every tick of the ceremony.
    #[test]
    fn the_title_and_the_strip_map_from_one_bell_step() -> crate::flight::Result<()> {
        let mut seen = std::collections::BTreeSet::new();
        let mut released = None;
        for bank in [false, true] {
            let mut s = Session::default();
            for t in 0..900 {
                crate::flight::rehearsal::return_line(&mut s, t, bank);
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                let Some(n) = s.night.as_ref() else { continue };
                let Some(o) = n.ox.as_ref() else { continue };
                if o.release_now() && released.is_none() {
                    released = Some(o.clone());
                }
                if s.gesture.charging() || s.game.feint_choice().is_some() {
                    continue;
                }
                let step = super::super::step(&s, o, s.game.pose);
                let b = brief(&s, n, s.game.pose, true, false);
                let title = b.plan.direction.action;
                let says = |action: &str| b.hints.0.iter().any(|(_, a)| a == action);
                let ok = match step {
                    Step::Release => {
                        ["Recall now", "Release now"].contains(&title) && says("Recall now")
                    }
                    Step::Return => title == "Watch the return" && says("Steer the return"),
                    Step::Hold => title == "Hold the line" && says("Steer the return"),
                    Step::Pivot => {
                        ["Watch the high bell", "Turn to the far bell"].contains(&title)
                            && says("Face far bell")
                    }
                    Step::Recover => says("Reposition"),
                    Step::Cross => title == "Cross the sweep" && says("Cross the sweep"),
                    Step::Loose => {
                        ["Close on the loose bell", "Turn back to the bell"].contains(&title)
                    }
                    _ => true,
                };
                assert!(ok, "{step:?} at {t}: {title} / {:?}", b.hints);
                seen.insert(format!("{step:?}"));
            }
        }
        assert!(seen.len() >= 5, "{seen:?}");
        // The recorded lines never hold these three while uncharged.
        let mut s = Session::default();
        s.resume_journey(cf_gameplay::flight::journey::Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            ..Default::default()
        });
        type Edit = fn(&mut Ceremony);
        let cases: [(Edit, Step, &str, &str); 2] = [
            (|o| o.loose = 0.9, Step::Loose, "", "Face bell"),
            (
                |o| {
                    o.phase = Phase::Sweep;
                    o.answered = true;
                    o.crossed = false;
                },
                Step::Cross,
                "Cross the sweep",
                "Cross the sweep",
            ),
        ];
        let fresh = s
            .night
            .as_ref()
            .and_then(|n| n.ox.clone())
            .ok_or("Missing Ox")?;
        // A tap launch from the square start reaches the call prompt.
        if released.is_none() {
            let mut r = Session::default();
            r.resume_journey(cf_gameplay::flight::journey::Progress {
                place: Place::Square,
                fitted: true,
                through: true,
                ..Default::default()
            });
            r.key(winit::keyboard::KeyCode::ShiftLeft, true);
            r.key(winit::keyboard::KeyCode::ShiftLeft, false);
            for _ in 0..360 {
                r.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                if let Some(o) = r.night.as_ref().and_then(|n| n.ox.as_ref())
                    && o.release_now()
                {
                    released = Some(o.clone());
                    break;
                }
            }
        }
        let released = released.ok_or("No call prompt")?;
        let cases = cases.map(|(edit, step, title, hint)| {
            let mut o = fresh.clone();
            edit(&mut o);
            (o, step, title, hint)
        });
        for (o, expected, title, hint) in [(released, Step::Release, "Recall now", "Recall now")]
            .into_iter()
            .chain(cases)
        {
            let mut t = Session::default();
            t.resume_journey(s.night.as_ref().ok_or("Missing square")?.progress);
            if let Some(n) = t.night.as_mut() {
                n.ox = Some(o.clone());
            }
            let n = t.night.as_ref().ok_or("Missing square")?;
            assert_eq!(super::super::step(&t, &o, t.game.pose), expected);
            let b = brief(&t, n, t.game.pose, true, false);
            assert!(b.plan.direction.action.contains(title), "{expected:?}");
            assert!(
                b.hints.0.iter().any(|(_, a)| a == hint),
                "{expected:?} {:?}",
                b.hints
            );
            // Compare maps its strip from the same step.
            let mut c = Session::default();
            c.compare(Style::Launch);
            if let Some(trial) = c.comparison.as_mut() {
                trial.waiting = false;
            }
            if let Some(n) = c.night.as_mut() {
                n.ox = Some(o.clone());
            }
            let n = c.night.as_ref().ok_or("Missing compare")?;
            assert_eq!(super::super::step(&c, &o, c.game.pose), expected);
            let b = brief(&c, n, c.game.pose, true, false);
            let compare = match expected {
                Step::Release => "Recall now",
                Step::Loose => "Face bell",
                _ => hint,
            };
            assert!(
                b.hints.0.iter().any(|(_, a)| a == compare),
                "Compare {expected:?} {:?}",
                b.hints
            );
        }
        Ok(())
    }

    // The hoof key is offered only while a strike would meet the hoof.
    #[test]
    fn the_double_turn_offers_the_hoof_only_within_reach() -> crate::flight::Result<()> {
        let mut s = Session::default();
        s.resume_journey(cf_gameplay::flight::journey::Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            wins: 2,
            ..Default::default()
        });
        s.night.as_mut().ok_or("Missing square")?.ox = Some(Ceremony::double_turn(1.));
        let offered = |s: &Session| -> crate::flight::Result<(bool, bool)> {
            let n = s.night.as_ref().ok_or("Missing square")?;
            let o = n.ox.as_ref().ok_or("Missing Ox")?;
            let b = brief(s, n, s.game.pose, true, false);
            Ok((
                b.hints.0.iter().any(|(_, a)| a == "Meet hoof"),
                o.check_open(&s.game),
            ))
        };
        let mut seen = [false; 2];
        for t in 0..300 {
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            let o = s.night.as_ref().and_then(|n| n.ox.as_ref());
            let o = o.ok_or("Missing Ox")?;
            // Stand beside the hoof for every other stretch of the dance.
            let beside = o.stamping_hoof().filter(|_| t / 20 % 2 == 0);
            if let Some(hoof) = beside {
                s.game.pose.feet = hoof + glam::vec3(1.3 * o.lead, -hoof.y, 0.);
            } else {
                s.game.pose.feet = glam::vec3(-9., 0., 12.);
            }
            let (hint, open) = offered(&s)?;
            assert_eq!(hint, open, "tick {t}");
            seen[usize::from(open)] = true;
        }
        assert_eq!(seen, [true; 2]);
        Ok(())
    }

    #[test]
    fn only_full_guidance_returns_words() -> crate::flight::Result<()> {
        let mut s = Session::default();
        for t in 0..760 {
            crate::flight::rehearsal::return_line(&mut s, t, false);
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        }
        let n = s.night.as_ref().ok_or("Missing square")?;
        for level in Level::ALL {
            s.options.guidance = level;
            let b = brief(&s, n, s.game.pose, true, true);
            assert_eq!(
                !b.hints.0.is_empty() || b.timing.is_some(),
                level.words(),
                "{level:?}"
            );
            // The title stays at every level.
            assert!(!b.plan.direction.action.is_empty());
        }
        Ok(())
    }

    fn passing_the_gold_circle(s: &Session) -> bool {
        s.game
            .pose
            .center()
            .distance(cf_gameplay::flight::journey::REPLAY)
            < 5.
    }

    // Play the recorded dance and stop once on the way into each prompt.
    fn dance(mut visit: impl FnMut(&str, &mut Session)) {
        use cf_gameplay::flight::journey::{finale::Act, rehearsal::outing::OutingReel};
        let reel = OutingReel::LastDance;
        let (n, g) = reel.start();
        let mut s = Session::default();
        s.enter_scene(n, g);
        let mut last = None;
        for t in 0..reel.ticks() {
            let Some(n) = s.night.as_ref() else { return };
            let moment = n.finale.and_then(|f| {
                let settled = f.age > 0.3;
                Some(match f.act {
                    Act::Waiting if n.dance_invitation(&s.game, s.game.pose) => "ring",
                    Act::Waiting if passing_the_gold_circle(&s) => "circle",
                    Act::Waiting => "approach",
                    Act::Steps if !on_foot(&s) => return None,
                    Act::Steps if f.round == 0 => "steps",
                    Act::Steps => "steps again",
                    Act::Echo if settled => "echo",
                    Act::Leap if settled => "leap",
                    Act::Air if s.game.slipping() && settled => "air",
                    Act::Air if !s.game.slipping() => "return",
                    Act::Close => "close",
                    _ => return None,
                })
            });
            if let Some(moment) = moment
                && last != Some(moment)
            {
                last = Some(moment);
                visit(moment, &mut s);
            }
            let Some(n) = s.night.as_ref() else { return };
            let (input, strike) = reel.input(t, n, &s.game);
            s.travel(input, strike, false, &mut |_, _, _| {});
        }
    }

    #[test]
    fn each_act_of_the_dance_names_one_action_and_its_own_key() {
        // Title, line, then the key, button and word at the mask and the
        // strip that stays below while the mask is in view.
        type Row = (
            &'static str,
            &'static str,
            &'static str,
            Option<[&'static str; 3]>,
            &'static [&'static str],
        );
        let rows: [Row; 8] = [
            (
                "ring",
                "Join the dance",
                "Strike in the lit ring",
                Some(["Left click / J", "X", "Join"]),
                &["Move on"],
            ),
            (
                "steps",
                "Take two steps",
                "Walk at your own pace",
                Some(["W A S D", "LS", "Step"]),
                &["Look around", "Slow walk"],
            ),
            (
                "steps again",
                "Take two steps",
                "Once more, with everyone",
                Some(["W A S D", "LS", "Step"]),
                &["Look around", "Slow walk"],
            ),
            (
                "echo",
                "Watch the square",
                "Your two steps come back to you",
                None,
                &["Face the Ox", "Look around"],
            ),
            (
                "leap",
                "Take to the air",
                "Launch when you are ready",
                Some(["Shift", "RT", "Launch"]),
                &["Line up", "Climb / dive"],
            ),
            (
                "air",
                "Bring the flock home",
                "One call for all three groups",
                Some(["Right click / K", "LB", "Recall"]),
                &["Steer", "Climb / dive", "Hover"],
            ),
            (
                "return",
                "Bring the flock home",
                "One call for all three groups",
                None,
                &["Steer the return", "Land early"],
            ),
            ("close", "A promise kept", "", None, &[]),
        ];
        let mut seen = std::collections::BTreeSet::new();
        dance(|moment, s| {
            let Some((_, title, line, press, strip)) = rows.iter().find(|r| r.0 == moment) else {
                return;
            };
            seen.insert(moment.to_owned());
            for pad in [false, true] {
                s.pad = pad;
                let read = |s: &Session, mask| {
                    s.night
                        .as_ref()
                        .map(|n| brief(s, n, s.game.pose, true, mask))
                };
                s.options.guidance = Level::Full;
                let (Some(b), Some(away)) = (read(s, true), read(s, false)) else {
                    return;
                };
                let d = &b.plan.direction;
                assert_eq!((d.action, d.sub), (*title, *line), "{moment}");
                let shown = b
                    .timing
                    .as_ref()
                    .map(|t| (t.key.as_str(), t.word, t.strike));
                let wanted = press.map(|[key, button, word]| {
                    // A join is an invitation. Coral stays with the bells.
                    (if pad { button } else { key }, word, false)
                });
                assert_eq!(shown, wanted, "{moment} pad={pad}");
                let actions: Vec<_> = b.hints.0.iter().map(|(_, a)| a.as_str()).collect();
                let strip: Vec<_> = strip
                    .iter()
                    .copied()
                    .filter(|a| !pad || *a != "Slow walk")
                    .collect();
                assert_eq!(actions, strip, "{moment} pad={pad}");
                // With the Saint out of frame the binding leads the strip.
                assert!(away.timing.is_none());
                if let Some((key, ..)) = wanted {
                    assert_eq!(away.hints.0[0].0, key, "{moment} pad={pad}");
                    assert_eq!(away.hints.0[1..], b.hints.0[..], "{moment}");
                }
                // The title holds at Light and Off. Words and keys do not.
                for level in [Level::Light, Level::Off] {
                    s.options.guidance = level;
                    let Some(b) = read(s, true) else { return };
                    assert_eq!(b.plan.direction.action, *title, "{moment} {level:?}");
                    assert!(b.timing.is_none() && b.hints.0.is_empty());
                }
                s.options.guidance = Level::Full;
            }
            s.pad = false;
        });
        assert_eq!(seen.len(), rows.len(), "{seen:?}");
    }

    #[test]
    fn the_resting_gold_circle_on_the_way_to_the_ring_offers_nothing() {
        let mut passed = false;
        dance(|moment, s| {
            let Some(n) = s.night.as_ref() else { return };
            if moment != "circle" {
                return;
            }
            passed = true;
            let b = brief(s, n, s.game.pose, true, true);
            assert_eq!(b.plan.direction.action, "Join the dance");
            assert_eq!(b.plan.goal.at, Some(finale::DANCE_MARK));
            assert!(!n.invitation(s.game.pose) && b.timing.is_none());
            let rematch = b.hints.0.iter().any(|(_, a)| a == "Ox rematch");
            assert!(!rematch, "{:?}", b.hints);
        });
        assert!(passed);
    }

    #[test]
    fn an_early_launch_or_a_wind_up_gets_the_key_it_needs() {
        use cf_gameplay::flight::{Input, journey::finale::Act};
        let mut checked = [false; 2];
        dance(|moment, s| {
            let act = |s: &Session| s.night.as_ref().and_then(|n| n.finale).map(|f| f.act);
            let read = |s: &Session| {
                let n = s.night.as_ref()?;
                Some(brief(s, n, s.game.pose, true, true))
            };
            let mut t = Session::default();
            let Some(n) = s.night.clone() else { return };
            t.enter_scene(n, s.game.clone());
            if moment == "steps" {
                // In the air no step can land, so offer the way down.
                for tick in 0..30 {
                    let input = Input {
                        launch: tick == 0,
                        held: true,
                        ..Input::default()
                    };
                    t.travel(input, false, false, &mut |_, _, _| {});
                }
                assert_eq!(act(&t), Some(Act::Steps));
                let Some(b) = read(&t) else { return };
                assert!(b.timing.is_none());
                assert_eq!(b.hints.0[0].1, "Recall");
                checked[0] = true;
            } else if moment == "leap" {
                t.key(winit::keyboard::KeyCode::ShiftLeft, true);
                for _ in 0..40 {
                    t.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                }
                assert!(t.gesture.charging() && act(&t) == Some(Act::Leap));
                let Some(b) = read(&t) else { return };
                assert_eq!(b.timing.map(|t| t.word), Some("Release"));
                assert!(b.hints.0.iter().any(|(_, a)| a == "Cancel"));
                checked[1] = true;
            }
        });
        assert_eq!(checked, [true; 2]);
    }
}

//! Following a lead changes the next landmark, never the camera or unlocks.
//! Active local exchanges take priority over long-distance directions.
use super::{Direction, Session, offer, rest};
use crate::flight::{folio::dance_due, wording::words};
use cf_gameplay::flight::{
    Pose,
    journey::{
        CarpPhase, Chapter, DOCK, FERRY, GATE, Hall, Journey, LANDING, Lead, OPERA_EXIT, Objective,
        Place, REPLAY, SIDE_GATE,
        finale::{self, DANCE_MARK, STAGE},
        lesson,
        opera::{Act, Beat, reprise},
        opera_goal, waters,
    },
};
use glam::Vec3;

pub(in crate::flight) fn action(s: &Session, n: &Journey, p: Pose) -> Option<&'static str> {
    let state = n.progress;
    if !state.finished || n.in_passage() || n.broken() {
        return None;
    }
    if let Some(lead) = reprise::invitation(n, &s.game) {
        return Some(match lead {
            Lead::Race => "Race the boat",
            Lead::Silk => "Try a rematch",
            _ if n.hall.act.lead() == Some(Lead::Encore) => "Pause the duet",
            _ if n.hall.intermission(state.outing.chapter) => "Resume the duet",
            _ => "Ask for an encore",
        });
    }
    if n.dance_invitation(&s.game, p) {
        return Some("Join the dance");
    }
    if n.at_boat(p) {
        return Some(match state.place {
            Place::Opera => "Take ferry back",
            _ if state.outing.chapter == Chapter::Start => "Speak to ferryman",
            _ => "Board the ferry",
        });
    }
    if state.place == Place::Opera
        && state.outing.chapter == Chapter::Landing
        && n.near(Hall::SISTERS, p)
        && s.game.grounded()
    {
        return Some("Meet the sisters");
    }
    if state.place == Place::Canal && !state.outing.weaver && n.waters.weaver.can_meet(&s.game) {
        return Some("Meet the foot");
    }
    None
}

pub(in crate::flight) fn riding_wind(n: &Journey) -> bool {
    n.progress.place == Place::Canal && matches!(n.waters.roof, waters::Roof::Return(_))
}

pub(in crate::flight) fn escort(n: &Journey, pin: Lead) -> bool {
    n.progress.place == Place::Canal
        && matches!(pin, Lead::Story | Lead::Carp | Lead::Fish)
        && n.carp.phase() == CarpPhase::Follow
}

pub(in crate::flight) fn practice(n: &Journey, p: Pose) -> bool {
    n.progress.place == Place::Aviary
        && n.progress.outing.curve
        && p.horizontal_speed() < 4.
        && p.feet.distance(crate::flight::aviary::PRACTICE) < 2.75
}

/// One title and one line for each act of the last dance. The titles stand
/// on their own at Light and Off. Joining takes over from a pinned detour,
/// as any exchange the player began does. Until then the pin leads.
fn dance(s: &Session, n: &Journey, p: Pose, pin: Lead) -> Option<Direction> {
    let f = n.finale?;
    Some(match f.act {
        finale::Act::Waiting if pin != Lead::Story && !n.dance_invitation(&s.game, p) => {
            return None;
        }
        finale::Act::Waiting => offer("Join the dance", DANCE_MARK, "Strike in the lit ring"),
        finale::Act::Steps => rest(
            "Take two steps",
            if f.round == 0 {
                "Walk at your own pace"
            } else {
                "Once more, with everyone"
            },
        ),
        // Focus turns to the Ox and an arrow shows the way back to it.
        finale::Act::Echo => offer(
            "Watch the square",
            STAGE + Vec3::Y * 1.6,
            "Your two steps come back to you",
        ),
        finale::Act::Leap => rest("Take to the air", "Launch when you are ready"),
        finale::Act::Air => rest("Bring the flock home", "One call for all three groups"),
        finale::Act::Close => rest(CARD, ""),
    })
}

/// The closing card. It replaces the objective while the square bows.
pub(in crate::flight) const CARD: &str = "A promise kept";

/// The Ox has turned away but is still leaving the stage. Its lap never
/// comes back this close, so only the end of the dance looks like this.
fn stepping_down(n: &Journey) -> bool {
    n.finale.is_none()
        && n.progress.outing.danced
        && n.progress.outing.pin == Lead::Story
        && n.parade().distance(STAGE) < 5.
}

/// The procession asks for three steps beside it. The end of the story
/// goes first, so the offer waits until the Ox is clear of the stage. One
/// salute answers it for the whole visit.
pub(in crate::flight) fn pacing(n: &Journey, p: Pose) -> bool {
    n.favors.salute.is_none() && n.beside_ox(p) && !stepping_down(n)
}

fn local((at, goal): (Vec3, Objective)) -> Direction {
    let (title, sub) = words(goal);
    offer(title, at, sub)
}

/// A short action the player actually began can take over from the story
/// until it resolves. An explicit detour stays pinned, even through a retry.
pub(in crate::flight) fn active_lead(n: &Journey) -> Lead {
    let state = n.progress;
    let o = state.outing;
    if state.place == Place::Opera
        && let Some(performance) = n.hall.act.lead()
    {
        return performance;
    }
    if state.place == Place::Opera
        && o.chapter == Chapter::Home
        && (o.pin == Lead::Story || o.pin == Lead::Encore && n.hall.intermission(o.chapter))
    {
        if !o.score && n.hall.split.is_some() {
            return Lead::Score;
        }
        if !o.secret && n.hall.sending_to_vanes() {
            return Lead::Secret;
        }
        if let Some(lead) = n.hall.aisle
            && !lead.complete(state)
        {
            return lead;
        }
    }
    if o.pin == Lead::Secret && !o.curve {
        return Lead::Carp;
    }
    if o.pin != Lead::Story || !state.finished {
        return o.pin;
    }
    match state.place {
        Place::Canal if !o.fish && n.waters.chase.is_some() => Lead::Fish,
        Place::Canal if !o.song && n.waters.through_paper() => Lead::Song,
        Place::Canal if !o.roof && !matches!(n.waters.roof, waters::Roof::Idle) => Lead::Roof,
        Place::Canal if n.carp.teaching() && !o.curve => Lead::Carp,
        // The loom taps on its own whenever anyone passes. Wait for the
        // player to answer with a sleeve or scout before moving the flag.
        Place::Canal if !o.weaver && (n.waters.weaver.checked() || n.waters.weaver.drawn()) => {
            Lead::Weaver
        }
        Place::Opera if !o.score && n.hall.split.is_some() => Lead::Score,
        Place::Opera if !o.secret && o.curve && n.hall.turned() > 0 => Lead::Secret,
        _ => o.pin,
    }
}

pub(in crate::flight) fn recovery(slip: Option<reprise::Slip>) -> &'static str {
    use reprise::Slip;
    match slip {
        Some(Slip::Early) => "Let the keeper catch your scout before you recall.",
        Some(Slip::Wide) => "Call it back. Face the pearl for a straight cast.",
        Some(Slip::Short) => "Stay in flight until you reach the far tassel.",
        Some(Slip::Timing) => "The seam moved. Recall on the jade beat.",
        Some(Slip::Line) => "The scout went wide. Steady under the tassel.",
        None => "The thread slipped. Try again at the cradle.",
    }
}

/// A stray scout blocks the invitation until recalled, even after
/// the temporary miss notice has gone away.
pub(in crate::flight) fn at_loom(s: &Session, n: &Journey, p: Pose) -> bool {
    reprise::at_cradle(p) && (!n.progress.outing.silk || s.game.feint_group().is_some())
}

/// One reading of the keeper exchange. Its title and its control strip
/// both map from this, so they never check the hall in different orders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::flight) enum Keeper {
    /// A cast with Feint still held.
    Send,
    Cast,
    /// The seam is open. Recall now.
    Stitch,
    /// The far side is held and the scout lines up with the seam.
    Hold,
    /// Across, still settling under the tassel.
    Steady,
    /// Braced and braking with the mouse. Focus levels the view.
    Level,
    Braced,
    Reel,
    /// A rematch request, or idle in the pearl cradle.
    Loom,
}

pub(in crate::flight) fn keeper(s: &Session, n: &Journey, p: Pose) -> Option<Keeper> {
    let hall = &n.hall;
    Some(match hall.act {
        Act::Cast if s.game.feint_choice().is_some() => Keeper::Send,
        Act::Cast => Keeper::Cast,
        Act::Braced if hall.stitch_ready => Keeper::Stitch,
        Act::Braced if hall.keeper.aligned => Keeper::Hold,
        Act::Braced if reprise::across(p) => Keeper::Steady,
        Act::Braced if s.mouse_aim() && s.controls.slow() => Keeper::Level,
        Act::Braced => Keeper::Braced,
        Act::Reel => Keeper::Reel,
        Act::Challenge => Keeper::Loom,
        Act::Idle if at_loom(s, n, p) => Keeper::Loom,
        _ => return None,
    })
}

fn keeper_direction(s: &Session, n: &Journey, p: Pose) -> Option<Direction> {
    Some(match keeper(s, n, p)? {
        Keeper::Send => offer(
            "Release the scout",
            reprise::EYE,
            "Let go of Feint to finish the cast",
        ),
        Keeper::Stitch => offer(
            "Recall through the seam",
            reprise::SEAM,
            if n.hall.keeper.rematch {
                "Call now while the keeper holds still"
            } else {
                "Keep this line and call the scout home"
            },
        ),
        Keeper::Hold => offer(
            "Hold the far side",
            reprise::SEAM,
            "Wait for the seam to turn jade",
        ),
        Keeper::Steady => offer(
            "Steady the thread",
            reprise::TURN,
            "Slow down under the tassel to line up the scout",
        ),
        Keeper::Loom if s.game.feint_group().is_some() => rest(
            "Bring the scout home",
            "Start the feint inside the pearl cradle",
        ),
        Keeper::Loom if s.game.slipping() => offer(
            "Send a scout to the pearl",
            reprise::EYE,
            "Hover, face the pearl and tap Feint",
        ),
        Keeper::Loom => offer(
            "Lift off over the glass",
            reprise::CRADLE,
            "Hover inside the pearl cradle",
        ),
        Keeper::Level => offer(
            "Face the far tassel",
            reprise::TURN,
            "Focus to level out, then release hover",
        ),
        Keeper::Cast | Keeper::Braced | Keeper::Reel => return None,
    })
}

/// A nearby invitation can be answered without prior tracking. When a
/// performance ends the selected journal lead becomes the guide again.
fn reprise_direction(s: &Session, n: &Journey, p: Pose, pin: Lead) -> Option<Direction> {
    let act = n.hall.act;
    if let Some(lead) = reprise::invitation(n, &s.game) {
        if lead == Lead::Silk {
            return Some(offer(
                "A rematch with the keeper",
                reprise::EYE,
                "Try the moving seam or fly on",
            ));
        }
        if lead == Lead::Race {
            return Some(offer(
                "Race the lantern boat",
                reprise::START,
                "Three fans and a landing in six seconds",
            ));
        }
        if n.hall.intermission(n.progress.outing.chapter) {
            return Some(offer(
                "Resume the duet",
                Hall::SISTERS,
                if n.hall.pulls[1].is_some() {
                    "The west rope holds. Return for the east"
                } else {
                    "The sisters are waiting for the west rope"
                },
            ));
        }
        if act == Act::Idle {
            return Some(offer(
                "An encore for two",
                Hall::SISTERS,
                "Ask the sisters to trade places",
            ));
        }
    }
    if let Some(d) = keeper_direction(s, n, p) {
        return Some(d);
    }
    if let Some(gate) = n.hall.return_side(p) {
        return Some(offer(
            "Circle back to the fan",
            gate,
            "Turn on the near side, then fly through the gold rim",
        ));
    }
    if act != Act::Idle {
        return None;
    }
    match n.hall.last_result(n.age) {
        Some(Beat::Rail | Beat::Time) => {
            return Some(offer(
                "Try the crossing again",
                reprise::START,
                "Land on the gold fan by the doors",
            ));
        }
        Some(Beat::Slipped) => {
            return Some(offer(
                "Try the thread again",
                reprise::CRADLE,
                if s.game.feint_group().is_some() {
                    "Recall the scout, then return to the cradle"
                } else {
                    "Start with a fresh scout at the cradle"
                },
            ));
        }
        _ => {}
    }
    if n.at_boat(p) {
        return None;
    }
    // A paused performance remembers the west rope for the visit. Only
    // show the way back to it when tracking it or nothing else is left.
    let next = match pin {
        Lead::Story => {
            let nearby = [
                (Lead::Silk, reprise::CRADLE),
                (Lead::Score, Hall::SHOAL),
                (Lead::Secret, Hall::WING),
            ]
            .into_iter()
            .find(|&(lead, at)| !lead.complete(n.progress) && p.center().distance(at) < 5.);
            if let Some((lead, _)) = nearby {
                return Some(local(opera_goal(n, lead)));
            }
            // The square comes before a new performance. The invitations
            // still answer in person and stay in the journal.
            if dance_due(n.progress) {
                return None;
            }
            [Lead::Race, Lead::Silk, Lead::Encore]
                .into_iter()
                .find(|l| !l.complete(n.progress))?
        }
        Lead::Encore => Lead::Encore,
        _ => return None,
    };
    if next == Lead::Encore && n.hall.intermission(n.progress.outing.chapter) {
        return Some(offer(
            "Return to the front row",
            Hall::SISTERS,
            "The sisters will pick up where you left off",
        ));
    }
    Some(local(opera_goal(n, next)))
}

pub(super) fn direction(s: &Session, n: &Journey, p: Pose) -> Option<Direction> {
    let state = n.progress;
    let chapter = state.outing.chapter;
    let pin = active_lead(n);
    if n.ox.is_some() || !state.opened() {
        return None;
    }
    if let Some(d) = dance(s, n, p, pin) {
        return Some(d);
    }
    // The high crossing grazes several nearby invitations. The wind
    // carries us to the square lamp without changing the player's pin.
    if riding_wind(n) {
        return Some(local(waters::goal(n, Lead::Roof)));
    }
    if escort(n, pin) {
        if n.carp.waiting_for_carp() {
            return Some(rest(
                "Let the carp catch up",
                "Stay close until it clears the lamps",
            ));
        }
        if let Some(turn) = n.carp.retry_lamps() {
            return Some(offer(
                "Circle back to the lamps",
                turn,
                "Turn on the far side and lead the carp through",
            ));
        }
    }
    if state.place == Place::Canal
        && matches!(pin, Lead::Story | Lead::Carp)
        && n.carp.teaching()
        && !state.outing.curve
    {
        return Some(if lesson::ready(n, &s.game) {
            offer(
                "Call the scout home",
                lesson::reed(n),
                "Recall now to learn River bend",
            )
        } else if s.game.feint_arrived() {
            offer(
                "Turn towards the reed",
                lesson::reed(n),
                "Recall, face the reed and try the bend again",
            )
        } else {
            local(lesson::goal(n))
        });
    }
    if practice(n, p) && !n.at_perch(p) {
        return Some(offer(
            "Try the practice post",
            Vec3::new(0., 2., 0.),
            if state.outing.tight {
                "Hover. Hold a feint longer for a tighter turn"
            } else {
                "Hover. Hold a feint, steer left and release"
            },
        ));
    }
    if pin == Lead::Story && !state.finished {
        return None;
    }
    if state.place == Place::Aviary && n.at_perch(p) {
        return None;
    }
    if state.place == Place::Opera
        && chapter == Chapter::Home
        && let Some(d) = reprise_direction(s, n, p, pin)
    {
        return Some(d);
    }
    let theatre = matches!(
        pin,
        Lead::Score | Lead::Secret | Lead::Race | Lead::Silk | Lead::Encore
    ) || pin == Lead::Story
        && matches!(
            chapter,
            Chapter::Landing | Chapter::Audience | Chapter::East | Chapter::Moon
        );
    let due = pin == Lead::Story && dance_due(state);
    let d = match state.place {
        Place::Aviary if due => offer(
            "Return to Festival Square",
            GATE,
            "Everyone is gathering. Take the gold arch",
        ),
        Place::Aviary if pin == Lead::Ox => offer(
            "Revisit Festival Square",
            GATE,
            "Take the gold arch for a rematch",
        ),
        Place::Aviary if pin == Lead::Story && chapter == Chapter::Home => offer(
            "A night to roam",
            SIDE_GATE,
            "Choose a detour in the Journal or revisit the canal",
        ),
        Place::Aviary => offer(
            "Take the green arch",
            SIDE_GATE,
            if chapter == Chapter::Start && pin == Lead::Story {
                "A ferryman is waiting in Silk Canal"
            } else {
                "The side passage leads to Silk Canal"
            },
        ),
        // The Street keeps its local toy, canopy and chime prompts.
        Place::Street => return None,
        Place::Square if pin == Lead::Ox => offer(
            "Invite the Ox back",
            REPLAY,
            "Walk to the gold circle and offer a dance",
        ),
        Place::Square if n.double_invitation(p) || n.invitation(p) || pacing(n, p) => {
            return None;
        }
        Place::Square if pin == Lead::Story && state.outing.danced => offer(
            "A night to roam",
            GATE,
            "Choose a detour in the Journal or take the north arch",
        ),
        Place::Square => offer(
            "Enter the gardens",
            GATE,
            "Take the north arch to reach Silk Canal",
        ),
        Place::Garden if due || pin == Lead::Ox => offer(
            "Follow the river",
            GATE,
            "Cross Silk Canal to the Aviary, then take the gold arch",
        ),
        Place::Garden if pin == Lead::Carp => offer(
            "Find the wind carp",
            GATE,
            "Take the north arch to the lanterns in Silk Canal",
        ),
        Place::Garden if state.trusted => offer(
            "Follow the river",
            GATE,
            "Take the north arch to Silk Canal",
        ),
        Place::Garden => return None,
        Place::Opera if pin == Lead::Carp && state.outing.pin == Lead::Secret => offer(
            "Learn River bend",
            OPERA_EXIT,
            "Take the ferry back to the wind carp",
        ),
        Place::Opera if !theatre => offer(
            "Take the ferry back",
            OPERA_EXIT,
            "A square lamp marks the boat at the back",
        ),
        Place::Opera if pin == Lead::Secret && n.hall.retry_vanes(&s.game) => offer(
            "Recall and try again",
            Hall::WING,
            "Face the stage and bend right at the corner",
        ),
        Place::Opera => local(opera_goal(n, pin)),
        Place::Canal if pin == Lead::Ox => offer(
            "Return to the Aviary",
            GATE,
            "The gold arch at home leads to the Ox",
        ),
        Place::Canal
            if matches!(pin, Lead::Carp | Lead::Fish)
                && n.carp.inviting()
                && s.game.feint_group().is_some() =>
        {
            return None;
        }
        Place::Canal if pin == Lead::Carp => local(lesson::goal(n)),
        Place::Canal if matches!(pin, Lead::Song | Lead::Fish | Lead::Roof | Lead::Weaver) => {
            local(waters::goal(n, pin))
        }
        Place::Canal
            if pin == Lead::Story
                && (n.carp.inviting() && n.carp.tracking_scout() || escort(n, pin)) =>
        {
            return None;
        }
        Place::Canal if theatre => offer(
            "Board the ferry",
            DOCK,
            "Take the square lamp to the Drowned Opera",
        ),
        Place::Canal if chapter == Chapter::Start => offer(
            "Meet the ferryman",
            FERRY,
            "Find the square lamp on the north quay",
        ),
        Place::Canal if chapter == Chapter::Ticket => offer(
            "Find the singer's seat",
            LANDING,
            "Cross the bridge to the bench by the garden steps",
        ),
        Place::Canal => offer(
            "Two voices home",
            GATE,
            if due {
                "Festival Square is gathering. Return to the Aviary"
            } else {
                "Return to the Aviary or follow a new lead"
            },
        ),
    };
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::{
        ceremony::Lesson,
        journey::{Outing, Progress},
    };

    fn visit(place: Place, pin: Lead) -> (Journey, Session) {
        let progress = Progress {
            place,
            fitted: true,
            through: true,
            wins: 1,
            trusted: true,
            finished: true,
            lesson: Lesson::Final,
            outing: Outing {
                chapter: Chapter::Audience,
                pin,
                ..Outing::default()
            },
            ..Progress::default()
        };
        assert!(progress.valid());
        let (n, game) = Journey::resume(progress);
        let mut s = Session::default();
        s.game = game;
        (n, s)
    }

    #[test]
    fn resting_a_duet_keeps_an_explicit_pin_but_releases_a_free_player() {
        let (mut n, mut s) = visit(Place::Opera, Lead::Story);
        n.progress.outing.chapter = Chapter::Home;
        n.progress.outing.danced = true;
        n.hall.invitation = Some(0.);
        n.hall.pulls[1] = Some(2.);
        n.hall.act = Act::East;
        n.age = 5.9;
        assert!(n.hall.pause_song());
        s.game.pose.feet = reprise::FINISH;
        let target = |s: &Session, n: &Journey| super::super::objective(s, n, s.game.pose).target;
        assert_eq!(target(&s, &n), Some(reprise::START));
        s.game.pose.feet = reprise::CRADLE + Vec3::Z * 3.;
        assert_eq!(target(&s, &n), Some(reprise::CRADLE));
        n.progress.outing.pin = Lead::Encore;
        assert_eq!(target(&s, &n), Some(Hall::SISTERS));
        n.progress.outing.pin = Lead::Story;
        n.progress.outing.encore = true;
        n.progress.outing.silk = true;
        n.progress.outing.rain_best = 341;
        assert_eq!(target(&s, &n), Some(OPERA_EXIT));
        assert_eq!(n.hall.pulls, [None, Some(2.)]);
    }

    #[test]
    fn a_finished_invitation_leads_to_the_next_unless_a_detour_is_pinned() {
        let (mut n, mut s) = visit(Place::Opera, Lead::Story);
        n.progress.outing.chapter = Chapter::Home;
        n.progress.outing.danced = true;
        n.progress.outing.rain_best = 321;
        s.game.pose.feet = reprise::FINISH;
        let target = |n: &Journey| super::super::objective(&s, n, s.game.pose).target;
        assert_eq!(target(&n), Some(reprise::CRADLE));
        n.progress.outing.silk = true;
        assert_eq!(target(&n), Some(Hall::SISTERS));
        n.progress.outing.pin = Lead::Score;
        assert_eq!(target(&n), Some(opera_goal(&n, Lead::Score).0));
        n.progress.outing.pin = Lead::Story;
        n.progress.outing.encore = true;
        assert_eq!(target(&n), Some(OPERA_EXIT));
    }

    #[test]
    fn a_missed_fan_has_a_visible_way_back_in() {
        let (mut n, mut s) = visit(Place::Opera, Lead::Story);
        n.progress.outing.chapter = Chapter::Home;
        for (i, gate) in reprise::GATES.into_iter().enumerate() {
            n.hall.act = Act::Race {
                gates: i as u8,
                ticks: 122,
            };
            let forward = reprise::fan_normal(i);
            s.game.pose.feet = gate + forward;
            let d = super::super::objective(&s, &n, s.game.pose);
            assert!(
                d.target.is_some_and(|pt| (pt - gate).dot(forward) < -2.),
                "{i} {:?}",
                d.target
            );
            s.game.pose.feet = gate - forward;
            assert_eq!(
                super::super::objective(&s, &n, s.game.pose).target,
                Some(gate)
            );
        }
    }

    #[test]
    fn passing_the_loom_keeps_the_ferry_until_a_real_answer_or_pin() {
        use cf_gameplay::flight::{Input, journey::rehearsal::outing::OutingReel};
        let reel = OutingReel::AwningWeaver;
        let (mut n, mut game) = reel.start();
        let mut offered = false;
        let mut answered = false;
        for tick in 0..reel.ticks() {
            let (input, strike) = reel.input(tick, &n, &game);
            n.step(&mut game, input, strike);
            if n.waters.weaver.checked() {
                assert_eq!(active_lead(&n), Lead::Weaver);
                answered = true;
                break;
            }
            if !offered && n.waters.weaver.planted() {
                offered = true;
                let mut idle = n.clone();
                let mut s = Session::default();
                s.game = game.clone();
                idle.progress.outing.pin = Lead::Weaver;
                assert_eq!(active_lead(&idle), Lead::Weaver);
                idle.progress.outing.pin = Lead::Story;
                assert_eq!(action(&s, &idle, s.game.pose), Some("Meet the foot"));
                for _ in 0..400 {
                    idle.step(&mut s.game, Input::default(), false);
                    assert!(idle.waters.weaver.time() > 0.);
                    assert_eq!(
                        super::super::objective(&s, &idle, s.game.pose).target,
                        Some(FERRY)
                    );
                }
            }
        }
        assert!(offered && answered);
    }

    #[test]
    fn the_weaver_can_also_be_answered_by_a_scout_and_releases_focus_on_a_spill() {
        use cf_gameplay::flight::{Flight, Input};
        let (mut n, mut s) = visit(Place::Canal, Lead::Story);
        let start = waters::LOOM.with_y(0.) + Vec3::new(1.65, 0., -8.76);
        s.game = Flight::at(start, 0., s.game.court);
        let post = n.waters.weaver.loose_post() - start;
        let mut answered = false;
        for tick in 1..=90 {
            let input = Input {
                launch: tick == 1,
                held: tick < 84,
                feint: tick == 10,
                yaw: if tick == 10 {
                    (-post.x).atan2(-post.z)
                } else {
                    0.
                },
                hover: true,
                ..Input::default()
            };
            n.step(&mut s.game, input, false);
            if n.waters.weaver.drawn() {
                answered = true;
                assert_eq!(active_lead(&n), Lead::Weaver);
            }
        }
        assert!(answered && n.waters.weaver.spilled());
        assert_eq!(active_lead(&n), Lead::Story);
        assert_eq!(
            super::super::objective(&s, &n, s.game.pose).target,
            Some(DOCK)
        );
    }

    #[test]
    fn a_pinned_glass_case_goes_via_the_teacher_until_the_turn_is_learned() {
        for place in [Place::Opera, Place::Canal] {
            let (mut n, s) = visit(place, Lead::Secret);
            let objective = |n: &Journey| super::super::objective(&s, n, s.game.pose).target;
            let first = if place == Place::Opera {
                OPERA_EXIT
            } else {
                n.carp.target()
            };
            assert_eq!(objective(&n), Some(first));
            n.progress.outing.curve = true;
            let next = if place == Place::Opera {
                Hall::WING
            } else {
                DOCK
            };
            assert_eq!(objective(&n), Some(next));
            assert_eq!(n.progress.outing.pin, Lead::Secret);
        }
    }

    #[test]
    fn onward_markers_keep_the_ox_optional_after_the_first_night() {
        for place in [Place::Street, Place::Square] {
            for pin in [Lead::Story, Lead::Fish, Lead::Score, Lead::Ox] {
                let (n, s) = visit(place, pin);
                let d = super::super::objective(&s, &n, s.game.pose);
                if place == Place::Square && pin == Lead::Ox {
                    assert_eq!(d.target, Some(REPLAY));
                } else {
                    assert_eq!(d.target, Some(GATE));
                    assert_eq!(
                        d.sub.contains("rematch"),
                        pin == Lead::Ox,
                        "{place:?} {pin:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn local_exchanges_can_take_focus_without_replacing_a_story_pin() {
        let (mut n, s) = visit(Place::Canal, Lead::Story);
        let objective = |n: &Journey| super::super::objective(&s, n, s.game.pose).target;
        assert_eq!(objective(&n), Some(DOCK));
        n.waters.roof = waters::Roof::Sign(3);
        assert_eq!(objective(&n), Some(waters::SIGN));
        n.waters.roof = waters::Roof::Idle;
        n.waters.chase = Some(0.1);
        assert_eq!(objective(&n), Some(waters::FAR_BANK));
        n.progress.outing.fish = true;
        assert_eq!(objective(&n), Some(DOCK));
        assert_eq!(n.progress.outing.pin, Lead::Story);
        let (mut hall, h) = visit(Place::Opera, Lead::Story);
        let objective = |n: &Journey| super::super::objective(&h, n, h.game.pose).target;
        assert_eq!(objective(&hall), Some(Hall::EAST));
        hall.hall.split = Some(0.2);
        assert_eq!(objective(&hall), Some(opera_goal(&hall, Lead::Score).0));
        hall.progress.outing.score = true;
        assert_eq!(objective(&hall), Some(Hall::EAST));
    }

    /// The same veteran after the sisters land, before or after the dance.
    fn home(place: Place, danced: bool, pin: Lead) -> (Journey, Session) {
        let (n, _) = visit(place, pin);
        let mut p = n.progress;
        p.toy = true;
        p.outing.chapter = Chapter::Home;
        p.outing.danced = danced;
        assert!(p.valid());
        let (n, game) = Journey::resume(p);
        let mut s = Session::default();
        s.game = game;
        (n, s)
    }

    #[test]
    fn every_district_leads_to_the_dance_and_then_to_a_night_to_roam() {
        let objective = |place, danced, pin| {
            let (n, mut s) = home(place, danced, pin);
            // Past the practice post and the jade chimes. Every lead shares
            // those two on the way to the gold arch.
            match place {
                Place::Aviary => s.game.pose.feet = Vec3::new(-3.8, 0., -8.),
                Place::Street => s.game.pose.feet = GATE.with_y(0.) + Vec3::Z * 5.,
                _ => {}
            }
            super::super::objective(&s, &n, s.game.pose)
        };
        for (place, target, line) in [
            (Place::Opera, OPERA_EXIT, "boat at the back"),
            (Place::Canal, GATE, "Festival Square is gathering"),
            (Place::Aviary, GATE, "gold arch"),
            (Place::Street, GATE, "gathering beyond the gold arch"),
            (Place::Garden, GATE, "then take the gold arch"),
            (Place::Square, DANCE_MARK, "Strike in the lit ring"),
        ] {
            let d = objective(place, false, Lead::Story);
            assert_eq!(d.target, Some(target), "{place:?}");
            assert!(d.sub.contains(line), "{place:?}: {}", d.sub);
            assert_ne!(d.action, "A night to roam", "{place:?}");
            // Once the square has danced nothing mentions it again.
            let d = objective(place, true, Lead::Story);
            assert!(!d.sub.contains("gathering"), "{place:?}: {}", d.sub);
            assert_ne!(d.target, Some(DANCE_MARK), "{place:?}");
            // A pinned detour reads the same either way.
            for pin in [Lead::Song, Lead::Ox, Lead::Score] {
                let read = |danced| {
                    let d = objective(place, danced, pin);
                    (d.action, d.target, d.sub)
                };
                assert_eq!(read(false), read(true), "{place:?} {pin:?}");
            }
        }
        for (place, target) in [(Place::Aviary, SIDE_GATE), (Place::Square, GATE)] {
            let d = objective(place, true, Lead::Story);
            assert_eq!((d.action, d.target), ("A night to roam", Some(target)));
        }
    }

    #[test]
    fn the_story_ends_before_the_ox_offers_company_again() {
        use cf_gameplay::flight::{Input, journey::rehearsal::outing::OutingReel};
        let reel = OutingReel::LastDance;
        let (mut n, game) = reel.start();
        let mut s = Session::default();
        s.game = game;
        let mut titles: Vec<&str> = Vec::new();
        let mut near = false;
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &s.game);
            n.step(&mut s.game, input, strike);
            if n.finale.is_none() {
                let d = super::super::objective(&s, &n, s.game.pose);
                near |= n.beside_ox(s.game.pose);
                assert!(!pacing(&n, s.game.pose), "{t}");
                titles.push(d.action);
            }
        }
        // The Ox starts within a stride of the Saint and says nothing yet.
        assert!(near && titles.len() > 120);
        assert!(titles.iter().all(|&t| t == "A night to roam"));
        // Walking with it still works once it is back in the procession.
        for _ in 0..1200 {
            n.step(&mut s.game, Input::default(), false);
        }
        s.game.pose.feet = n.parade() + Vec3::X * 3.;
        assert!(pacing(&n, s.game.pose));
        // Once it has bowed back, the night stays free all along its lap.
        n.favors.salute = Some(0.);
        for _ in 0..3600 {
            n.step(&mut s.game, Input::default(), false);
            s.game.pose.feet = n.parade() + Vec3::new(3., 0., 4.6);
            let d = super::super::objective(&s, &n, s.game.pose);
            assert_eq!(d.action, "A night to roam", "{}", s.game.pose.feet);
        }
    }

    #[test]
    fn a_performance_waits_for_the_dance_but_answers_in_person() {
        for danced in [false, true] {
            let (n, mut s) = home(Place::Opera, danced, Lead::Story);
            let target = |s: &Session| super::super::objective(s, &n, s.game.pose).target;
            let next = if danced { reprise::START } else { OPERA_EXIT };
            s.game.pose.feet = reprise::FINISH;
            assert_eq!(target(&s), Some(next));
            // Beside the cradle the keeper still asks.
            s.game.pose.feet = reprise::CRADLE + Vec3::Z * 3.;
            assert_eq!(target(&s), Some(reprise::CRADLE));
        }
    }

    #[test]
    fn a_detour_through_the_square_still_offers_the_dance_at_the_ring() {
        let (mut n, mut s) = home(Place::Square, false, Lead::Song);
        let title = |s: &Session, n: &Journey| super::super::objective(s, n, s.game.pose).action;
        assert_eq!(title(&s, &n), "Enter the gardens");
        assert_eq!(action(&s, &n, s.game.pose), None);
        s.game.pose.feet = DANCE_MARK.with_y(0.);
        assert_eq!(title(&s, &n), "Join the dance");
        assert_eq!(action(&s, &n, s.game.pose), Some("Join the dance"));
        // Once joined, the dance has the title until it ends.
        n.step(&mut s.game, Default::default(), true);
        assert!(n.dancing());
        s.game.pose.feet = Vec3::new(9., 0., 18.);
        assert_eq!(title(&s, &n), "Take two steps");
        assert_eq!(n.progress.outing.pin, Lead::Song);
    }
}

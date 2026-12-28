//! A controller and keyboard route through the live pilot, in memory.
//! Verification uses the checkpoint actually restored by the opening trip.
//! The restart at the Opera has to survive the same codec as the window.
use super::{Chapter, Key, Place, Result, Session};
use crate::flight::{
    archive::{Profile, Record},
    capture::feed,
    records::Records,
    sound::Cue,
};
use cf_gameplay::flight::{
    HZ, Input,
    journey::{DOCK, FERRY, Hall, LANDING, OPERA_EXIT, SIDE_GATE, waters::PAPER},
    wrap,
};
use glam::{Vec3, vec2};

pub(super) struct Trip {
    pub(super) s: Session,
    pub(super) tick: usize,
    pub(super) cues: Vec<Cue>,
}

impl Trip {
    pub(super) fn tap(&mut self, key: Key) {
        self.s.key(key, true);
        self.s.key(key, false);
    }

    pub(super) fn step(&mut self) {
        self.s.advance(1. / f64::from(HZ), 16. / 9., |cue, _, _| {
            self.cues.push(cue)
        });
        self.tick += 1;
    }

    pub(super) fn wait(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.step();
        }
    }

    pub(super) fn check(&self, ok: bool, action: &str) -> Result<()> {
        if !ok {
            return Err(format!(
                "Second outing at tick {} near {:?} failed to {action}. Checkpoint {:?}, last cues {:?}",
                self.tick,
                self.s.game.pose.feet,
                self.s.checkpoint,
                &self.cues[self.cues.len().saturating_sub(6)..],
            ).into());
        }
        Ok(())
    }

    pub(super) fn stage(&self, place: Place, chapter: Chapter) -> Result<()> {
        let (saved, danced) = (self.s.profile().journey, self.s.danced().0);
        self.check(
            !self.s.title
                && self.s.night.as_ref().is_some_and(|n| {
                    // The dance is saved beside the adventure, not in it.
                    let mut story = n.progress;
                    story.outing.danced = false;
                    !n.in_passage()
                        && !n.broken()
                        && n.progress.valid()
                        && n.progress.place == place
                        && n.progress.outing.chapter == chapter
                        && saved == Some(story)
                        && danced == n.progress.outing.danced
                }),
            &format!("reach and save {chapter:?} in {place:?}"),
        )
    }

    pub(super) fn steer(&mut self, delta: Vec3) {
        feed(
            &mut self.s,
            Input {
                movement: (vec2(delta.x, -delta.z) * 0.6).clamp_length_max(1.),
                held: true,
                ..Input::default()
            },
            false,
        );
    }

    pub(super) fn walk(&mut self, target: Vec3) -> Result<()> {
        for _ in 0..900 {
            let delta = (target - self.s.game.pose.feet).with_y(0.);
            if delta.length() < 0.15 || self.s.night.as_ref().is_some_and(|n| n.in_passage()) {
                self.steer(Vec3::ZERO);
                self.wait(65);
                return Ok(());
            }
            self.steer(delta);
            self.step();
        }
        self.check(false, &format!("walk to {target:?}"))
    }

    pub(super) fn answer(&mut self) {
        self.tap(Key::KeyJ);
        self.wait(54);
    }

    pub(super) fn face(&mut self, yaw: f32, elevation: f32) {
        for _ in 0..45 {
            let motion = vec2(
                wrap(self.s.camera.yaw - yaw),
                elevation - self.s.camera.elevation,
            );
            self.s.mouse_look(motion.clamp_length_max(0.09), 0.);
            self.step();
        }
    }

    // Observe both sides of the actual catch tick. The hint, an outbound
    // scout and a mask hovering in the hole are insufficient on their own.
    pub(super) fn contact(&self, cue: Cue, from: Vec3) -> bool {
        let Some(n) = self.s.night.as_ref() else {
            return false;
        };
        let repeat = n.hall.reprise(n.progress.outing.chapter);
        if cue == Cue::Slack {
            return n.hall.miss.is_some()
                && n.hall.pulls[0].is_none()
                && (repeat || n.hall.pulls[1].is_none());
        }
        if !self.s.game.homing(2) {
            return false;
        }
        let to = self.s.game.pose.flock[2];
        let (at, index) = match cue {
            Cue::Singer => return n.waters.writing.is_some() && to.distance(PAPER) < 1.4,
            Cue::Rope if repeat => (Hall::WEST, 1),
            Cue::Moon if repeat => (Hall::EAST, 0),
            Cue::Rope => (Hall::EAST, 0),
            Cue::Moon => (Hall::WEST, 1),
            _ => return false,
        };
        n.hall.pulls[index].is_some()
            && n.hall.miss.is_none()
            && from.z < at.z
            && to.z >= at.z
            && from
                .lerp(to, (at.z - from.z) / (to.z - from.z))
                .distance(at)
                < Hall::LIP
    }

    pub(super) fn call(&mut self, cue: Cue) -> Result<()> {
        let start = self.cues.len();
        self.tap(Key::KeyK);
        let mut crossed = false;
        for _ in 0..140 {
            let before = self.cues.len();
            let from = self.s.game.pose.flock[2];
            self.step();
            if self.cues[before..].contains(&cue) {
                crossed = self.contact(cue, from);
            }
        }
        self.s.key(Key::AltLeft, false);
        self.step();
        self.check(
            self.s.game.grounded()
                && self.s.game.home() == 3
                && crossed
                && self.cues[start..].contains(&Cue::Recall),
            &format!("hear {cue:?} on a returning wing and land"),
        )
    }

    fn song(&mut self) -> Result<()> {
        // Start on the ferry side, send the scout through the paper,
        // then ease under the bridge and brake on this side of the strip.
        self.walk(PAPER - Vec3::Z * 5.55)?;
        self.face(std::f32::consts::PI, 0.127);
        self.s.key(Key::AltLeft, true);
        self.tap(Key::ShiftLeft);
        self.wait(9);
        self.tap(Key::KeyQ);
        self.wait(26);
        self.s.key(Key::AltLeft, false);
        self.wait(25);
        self.s.key(Key::AltLeft, true);
        self.wait(28);
        self.check(
            self.s
                .night
                .as_ref()
                .is_some_and(|n| n.waters.through_paper() && !n.progress.outing.song),
            "pass the paper without earning the verse early",
        )?;
        self.call(Cue::Singer)?;
        self.check(
            self.s.checkpoint.is_some_and(|p| p.outing.song),
            "save the paper song",
        )
    }

    pub(super) fn rope(&mut self, at: Vec3, cue: Cue) -> Result<()> {
        let pulls = self.s.night.as_ref().ok_or("No stage")?.hall.pulls;
        // A steeper pitch for the high rope, the same flying time for
        // both. Stop five metres short. On a miss, keep the scout close.
        self.walk(at + Vec3::Z * 13.75)?;
        self.face(0., if at == Hall::EAST { -0.55 } else { -0.16 });
        self.tap(Key::ShiftLeft);
        self.wait(43);
        self.s.key(Key::AltLeft, true);
        self.wait(46);
        if cue != Cue::Slack {
            self.tap(Key::KeyQ);
        }
        self.wait(74);
        self.check(
            self.s.game.pose.center().distance(at + Vec3::Z * 5.) < 1.
                && self.s.night.as_ref().is_some_and(|n| {
                    n.hall.aligned == (cue != Cue::Slack) && n.hall.pulls == pulls
                }),
            &format!("line up {cue:?} without pulling early"),
        )?;
        self.call(cue)
    }

    fn restart(&mut self) -> Result<()> {
        let profile = Profile::parse(&self.s.profile().bytes())
            .map_err(|e| format!("Adventure rejected at East {e:?}"))?;
        let records = Records::parse(&self.s.records.bytes())
            .map_err(|e| format!("Records rejected at East {e:?}"))?;
        self.check(
            profile == self.s.profile() && records == self.s.records,
            "restore both records at East",
        )?;
        self.s = Session::welcome_with_records(profile, records, None);
        self.tap(Key::Enter);
        self.stage(Place::Opera, Chapter::East)
    }

    fn finish(&self) -> Result<()> {
        use Cue::{Feint, Moon, Recall, Rope, Singer, Slack, Split, Ticket};
        self.stage(Place::Canal, Chapter::Home)?;
        self.check(
            self.s
                .checkpoint
                .is_some_and(|p| p.outing.song && !p.upstream),
            "bring the song to the south landing",
        )?;
        let heard: Vec<_> = self
            .cues
            .iter()
            .copied()
            .filter(|c| {
                matches!(
                    c,
                    Feint | Moon | Recall | Rope | Singer | Slack | Split | Ticket
                )
            })
            .collect();
        self.check(
            heard
                == [
                    Ticket, Split, Feint, Recall, Singer, Ticket, Singer, Split, Recall, Slack,
                    Split, Feint, Recall, Rope, Split, Recall, Slack, Split, Feint, Recall, Moon,
                    Singer,
                ],
            &format!("hear the story in order (heard {heard:?})"),
        )?;
        eprintln!(
            "PASS Second outing. Ferry, lost verse, sisters, two missed loops, East restored, both catches and return home."
        );
        Ok(())
    }
}

pub(super) fn run(s: Session, mut show: impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    let (colony, stamps) = (s.game.groups, s.records);
    let mut t = Trip {
        s,
        tick: 0,
        cues: Vec::new(),
    };
    t.stage(Place::Aviary, Chapter::Start)?;
    t.walk(SIDE_GATE)?;
    t.stage(Place::Canal, Chapter::Start)?;
    show("quay", &t.s)?;
    t.walk(FERRY)?;
    show("ticket", &t.s)?;
    t.answer();
    t.stage(Place::Canal, Chapter::Ticket)?;
    t.song()?;
    t.walk(LANDING)?;
    t.stage(Place::Canal, Chapter::Landing)?;
    t.walk(DOCK)?;
    show("boat", &t.s)?;
    t.answer();
    t.stage(Place::Opera, Chapter::Landing)?;
    show("hall", &t.s)?;
    t.walk(Hall::SISTERS)?;
    t.answer();
    t.stage(Place::Opera, Chapter::Audience)?;
    show("sisters", &t.s)?;
    t.rope(Hall::EAST, Cue::Slack)?;
    show("miss", &t.s)?;
    t.stage(Place::Opera, Chapter::Audience)?;
    t.rope(Hall::EAST, Cue::Rope)?;
    t.stage(Place::Opera, Chapter::East)?;
    show("high", &t.s)?;
    t.restart()?;
    let door = t.s.game.pose.feet;
    t.rope(Hall::WEST, Cue::Slack)?;
    t.stage(Place::Opera, Chapter::East)?;
    t.check(
        t.s.game.pose.feet.distance(door) > 10.,
        "leave the Opera door",
    )?;
    t.tap(Key::KeyR);
    t.stage(Place::Opera, Chapter::East)?;
    t.check(t.s.game.pose.feet == door, "retry from the Opera door")?;
    t.rope(Hall::WEST, Cue::Moon)?;
    t.stage(Place::Opera, Chapter::Moon)?;
    show("moon", &t.s)?;
    t.walk(OPERA_EXIT)?;
    t.answer();
    t.check(
        t.s.records == stamps && t.s.game.groups == colony,
        "retain the original colony and festival record",
    )?;
    show("crossing", &t.s)?;
    t.finish()?;
    let home = t.s.checkpoint.ok_or("No save after the ferry")?;
    super::dance::run(home, t.s.records, &mut show)?;
    super::reprise::run(&mut t, show)
}

#[cfg(test)]
#[test]
fn outing_through_the_live_pilot() -> Result<()> {
    run(super::at_the_side_gate(), |_, _| Ok(()))
}

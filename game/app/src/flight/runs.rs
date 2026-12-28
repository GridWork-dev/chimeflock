//! The clock and crossings belong to gameplay. The client connects the
//! practice menu, ceremonial cues and two independent personal bests.
use super::{panel::Panel, session::Session, sound::Cue};
use cf_gameplay::flight::{
    Events, Input,
    ceremony::Lesson,
    journey::{Place, Progress},
    lantern::Run,
};

impl Session {
    pub(super) fn start_run(&mut self, place: Place) {
        let layout = self.layout;
        let (n, flight) = cf_gameplay::flight::journey::Journey::resume_in(
            Progress {
                fitted: true,
                through: place == Place::Canal,
                wins: u16::from(place == Place::Canal),
                lesson: if place == Place::Canal {
                    Lesson::Final
                } else {
                    Lesson::Charge
                },
                place,
                ..Default::default()
            },
            &layout,
        );
        self.enter_scene(n, flight);
        self.prior_best = self.records.time(place);
        self.run = Some(Run::new(place));
        self.panel = Panel::Trial;
        if place == Place::Street {
            self.camera.elevation = 0.;
        }
    }

    pub(super) fn fly_run(&mut self, i: Input, play: &mut impl FnMut(Cue, f32, f32)) -> Events {
        let Some(run) = &mut self.run else {
            return Events::default();
        };
        let mut e = run.step(&mut self.game, i);
        if let Some(n) = &mut self.night {
            n.age = run.age;
        }
        if e.rings != 0 {
            let strength = 0.68 + 0.26 * run.next as f32 / run.count() as f32;
            play(Cue::Ring, strength, 0.);
            e.rings = 0;
        }
        if e.complete {
            self.new_best = self.records.finish(run.place, run.ticks);
        }
        e
    }
}

//! Detail shots begin on real events from the same input track as the long
//! journey. A linked pass earns the bow. Only the actual trade opens the balcony.
use super::Subject::{self, *};
use cf_gameplay::flight::{
    Flight, Input,
    journey::{Journey, Place},
};

#[derive(Default)]
pub(super) struct Bookmarks(Vec<(Subject, Flight, Journey)>);

impl Bookmarks {
    pub fn record(&mut self, night: &Journey, game: &Flight, input: Input) {
        let p = night.progress;
        let subject = match p.place {
            Place::Aviary if !p.fitted => Tailor,
            Place::Street if !p.toy => Children,
            Place::Square if night.age < 0.1 => Spectators,
            Place::Street if p.toy => Float,
            Place::Square
                if night.in_bow() && night.ox.as_ref().is_some_and(|o| o.time >= 0.74) =>
            {
                Bow
            }
            Place::Garden if !night.trust.following => Beetle,
            Place::Aviary if p.mixed() && input.launch => Mixed,
            _ => return,
        };
        if !self.0.iter().any(|(key, ..)| *key == subject) {
            self.0.push((subject, game.clone(), night.clone()));
        }
    }

    pub fn select(&self, subject: Subject) -> Option<(Flight, Journey)> {
        self.0
            .iter()
            .find(|(key, ..)| *key == subject)
            .map(|(_, game, night)| (game.clone(), night.clone()))
    }
}

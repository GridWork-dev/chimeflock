//! A practice trial in the plain square against the robe that follows. Dev
//! only. It has no checkpoint, unlock, time or record, and a restart is the
//! whole of its state. The rules stay in gameplay.
use super::{camera::View, panel::Panel, session::Session, sound::Cue};
use cf_gameplay::flight::{
    Court, Events, Flight, Input, Pose, Release,
    rival::{Act, Feedback, Rival},
};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::FRAC_PI_2;

mod hud;
mod lens;
pub(super) mod pilot;
pub(super) mod scene;
#[cfg(test)]
mod tests;

/// Where the last of each event happened and when, on the flight clock.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Moments {
    /// When the light changed, while it is still on.
    pub ready: Option<f32>,
    pub caught: Option<(f32, Vec3)>,
    pub hit: Option<(f32, Vec3)>,
    /// The last view this trial's lens was given to move.
    pub given: Option<View>,
}

#[derive(Clone)]
pub(super) struct Bout {
    pub rival: Rival,
    pub seen: Moments,
    pub comparing_scouts: bool,
    lens: lens::Lens,
}

impl Bout {
    fn new(game: &Flight) -> Self {
        Self {
            rival: Rival::new(game),
            seen: Moments::default(),
            comparing_scouts: false,
            lens: lens::Lens::default(),
        }
    }

    /// The scout goes ahead on its own key. The two bows take the stick. The
    /// light is judged by the hands a call would come home under.
    pub fn guide(&mut self, game: &Flight, input: &mut Input, group: bool, hand: Release) {
        self.rival.feel(hand);
        input.feint = group;
        if self.rival.holds(game) {
            *input = Input {
                yaw: input.yaw,
                ..Input::default()
            };
        }
    }

    fn step(
        &mut self,
        game: &mut Flight,
        events: Events,
        yaw: f32,
        mut play: impl FnMut(Cue, f32, f32),
    ) -> Feedback {
        let out = self.rival.step(game, events);
        out.apply_hit(game);
        let now = game.pose.time;
        let robe = self.rival.pose.center();
        self.lens.step(game, &self.rival);
        let right = Quat::from_rotation_y(yaw) * Vec3::X;
        let pan = |at: Vec3| ((at - game.pose.center()).dot(right) * 0.17).clamp(-0.87, 0.87);
        if out.beat {
            // The festival's own two soles, kept under everything else.
            let second = self.rival.beat() as u32 % 2 == 1;
            play(
                if second {
                    Cue::DanceSecond
                } else {
                    Cue::DanceFirst
                },
                0.5,
                0.,
            );
        }
        if events.feint {
            play(Cue::Feint, 0.76, game.feint_target().map_or(0., pan));
        }
        if out.ready {
            self.seen.ready = Some(now);
            // The jade chime already means "call now" over Lantern Street.
            play(Cue::Jade, 1., 0.);
        } else if self.rival.gate.is_none_or(|g| !g.ready) {
            self.seen.ready = None;
        }
        if out.sent {
            play(Cue::Feint, 0.7, pan(robe));
        }
        if out.called {
            play(Cue::Recall, 0.8, pan(robe));
        }
        if out.landed {
            play(Cue::LightLand, 0.6, pan(robe));
        }
        if out.caught {
            self.seen.caught = Some((now, robe));
            play(Cue::Mend, 1., pan(robe));
        }
        if out.hit {
            self.seen.hit = Some((now, game.pose.center()));
            play(Cue::Stumble, 1., 0.);
        }
        if out.broken {
            play(Cue::Crack, 0.9, 0.);
        }
        if out.bow {
            play(Cue::DanceBow, 0.92, 0.);
        }
        out
    }
}

impl Session {
    /// Start the trial, or start it over. Nothing here reaches the save.
    pub(super) fn face_rival(&mut self) {
        self.exercise(false);
        let groups = self.checkpoint.unwrap_or_default().groups;
        let court = Court::square(&self.layout.square);
        let mut game = Flight::at(vec3(-15., 0., 24.), -FRAC_PI_2, court);
        game.feel = self.feel;
        game.layout = self.layout;
        game.groups = groups;
        self.rival = Some(Bout::new(&game));
        // Look where the Saint looks, or the first launch flies at the bridge.
        self.camera.yaw = game.pose.yaw;
        self.game = game;
        self.panel = Panel::Square;
        self.want_mouse = !self.pad;
    }

    /// One step of the trial after the flight has moved.
    pub(super) fn answer_rival(
        &mut self,
        events: &mut Events,
        yaw: f32,
        play: impl FnMut(Cue, f32, f32),
    ) {
        let Some(bout) = &mut self.rival else { return };
        // The chimes are out of the way for the length of the trial.
        self.game.chimes = 0;
        self.game.last_chime = None;
        events.rings = 0;
        events.complete = false;
        let out = bout.step(&mut self.game, *events, yaw, play);
        let lit = bout.rival.lights;
        if out.broken {
            self.tell("Three cracks. This exchange starts again.");
        } else if out.hit {
            self.tell("The robe touched the open mask");
        } else if out.caught {
            self.tell(match lit {
                1 => "One light. It follows closer now.",
                2 => "Two lights. Now it leads.",
                _ => "All three lights",
            });
        } else if out.missed {
            self.tell(match lit {
                0 => "Missed. Call while the ring is green.",
                1 => "It flew beside the line. Turn across it.",
                _ if self.game.bats()[2] => "Missed. Send bats over the robe first.",
                _ => "Missed. Send a bird over the robe first.",
            });
        } else if out.left {
            self.tell("It rests only if you fly after it and leave its line.");
        }
    }

    pub(super) fn rival_view(&mut self, view: View, mask: Vec3) -> View {
        let Some(bout) = &mut self.rival else {
            return view;
        };
        bout.seen.given = Some(view);
        let heading = Quat::from_rotation_y(self.camera.yaw) * Vec3::NEG_Z;
        let (court, fraction) = (&self.game.court, self.debt as f32);
        bout.lens.view(view, mask, heading, court, fraction)
    }
}

/// What the trial asks for at this moment, for the viewer's caption.
pub(super) fn caption(s: &Session) -> Option<&'static str> {
    let bout = s.rival.as_ref()?;
    let r = &bout.rival;
    Some(hud::step(s, bout).title(r.lights, r.side() == Some(1.), s.game.bats()[2]))
}

/// Seconds since a moment, while it is still younger than `span`.
fn since(now: f32, then: Option<f32>, span: f32) -> Option<f32> {
    then.map(|t| (now - t).max(0.)).filter(|&age| age < span)
}

impl Session {
    pub(super) fn bat_trial(&mut self, robe: bool, bats: bool) {
        if robe {
            self.face_rival();
            if let Some(bout) = &mut self.rival {
                bout.comparing_scouts = true;
            }
        } else {
            self.exercise(true);
        }
        self.game.groups = [cf_gameplay::flight::Species::Starling; 3];
        self.game
            .rehearse_bats([!robe && bats, !robe && bats, bats]);
        self.tell(match (robe, bats) {
            (false, true) => "Velvet bats    /    4 Starlings    /    5 The robe",
            (false, false) => "Starlings    /    4 Velvet bats",
            (true, true) => "Bat scout    /    5 Starling scout",
            (true, false) => "Starling scout    /    5 Bat scout",
        });
    }
}

//! First night. The clock and devices live in the host. A crossing, a contact
//! and a changed world all come from the same fixed-step observations.
mod carp;
mod favors;
pub mod finale;
pub mod lesson;
mod map;
mod objective;
pub mod opera;
mod outing;
pub mod waters;
pub use objective::Objective;
pub use opera::{EXIT as OPERA_EXIT, Hall, goal as opera_goal};
pub use outing::*;
pub use waters::Waters;
mod procession;
pub mod rehearsal;
mod street;
mod trust;
use super::{
    DT, Events, Flight, Input, Pose, Species, Vec2, Vec3,
    ceremony::{Ceremony, Feedback, Lesson, Phase},
    ease, vec3,
};
pub use favors::{Favor, Favors, KITE, lotus};
pub use finale::{Act, DanceCue, Finale};
pub use map::*;
pub use procession::Parade;
pub use street::{AWNING, Market, StreetChime};
use trust::Change;
pub use trust::{BANK, Trust};

// Map selection uses the zero-based discriminant. Saves reserve zero for
// an empty adventure, so a place keeps its permanent code minus one here.
macro_rules! places {
    ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Place { $($name = $code - 1,)* }
    };
}
crate::districts!(places);
impl Default for Place {
    fn default() -> Self {
        Self::Aviary
    }
}

/// Checkpoint state contains durable facts only. A midair bell, an active
/// performance or a half-finished bend cannot turn into a saved victory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub place: Place,
    pub fitted: bool,
    pub through: bool,
    pub toy: bool,
    pub lesson: Lesson,
    pub wins: u16,
    pub trusted: bool,
    pub groups: [Species; 3],
    pub upstream: bool,
    pub finished: bool,
    pub outing: Outing,
}
impl Progress {
    pub fn opened(self) -> bool {
        self.wins > 0
    }
    pub fn mixed(self) -> bool {
        self.groups.iter().any(|&g| g != self.groups[0])
    }
    pub fn knows(self, species: Species) -> bool {
        match species {
            Species::Starling => true,
            Species::Beetle => self.trusted,
            Species::Spider => self.outing.silk,
        }
    }
    pub fn cycle(self, from: Species, direction: i32) -> Species {
        let choices = Species::ALL;
        let mut i = from as i32;
        for _ in choices {
            i = (i + direction.signum()).rem_euclid(choices.len() as i32);
            let next = choices[i as usize];
            if self.knows(next) {
                return next;
            }
        }
        from
    }
    pub fn valid(self) -> bool {
        let at_least_street = self.through || self.toy || self.place != Place::Aviary;
        let at_least_square =
            self.lesson != Lesson::Charge || self.opened() || self.place == Place::Square;
        let over_arch = self.trusted || matches!(self.place, Place::Garden | Place::Canal);
        self.outing.valid(self)
            && (!at_least_street || self.fitted)
            && (!at_least_square || self.through)
            && (!over_arch || self.opened())
            && (!self.opened() || self.lesson == Lesson::Final)
            && (!self.upstream || self.place == Place::Canal)
            && (self.trusted || !self.finished)
            && self.groups.iter().all(|&g| self.knows(g))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Sill,
    Children,
    Gap,
    MissedGap,
    PaperOx,
    Follow,
    Fold,
    Trust,
    Perch,
    Starlings,
    Spiders,
    Queued,
    NewBody,
    ClearPaper,
    Nick,
    Break,
    Rematch,
    JoinParade,
    HaveCompany,
    Bridge,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tick {
    pub flight: Events,
    pub carp: Option<CarpCue>,
    pub outing: Option<OutingCue>,
    /// A forced return cancels the pilot's flight latch independently of
    /// any story cue on the same tick.
    pub spilled: bool,
    pub bell: Feedback,
    pub favor: Option<Favor>,
    pub dance: Option<DanceCue>,
    pub chime: Option<StreetChime>,
    pub moment: Option<Moment>,
    pub entered: bool,
    pub tap: bool,
    pub strip: bool,
    pub shells: u8,
}

impl Tick {
    // A prompt can replace another prompt. A collision or an earned
    // discovery keeps its sound and message over incidental route hints.
    fn hint(&mut self, cue: OutingCue) {
        use OutingCue::{Flash, Fold, Miss, Thread};
        if matches!(self.outing, None | Some(Flash | Fold | Miss | Thread)) {
            self.outing = Some(cue);
        }
    }

    fn spill(&mut self, game: &mut Flight) {
        game.spill();
        self.spilled = true;
        self.hint(OutingCue::Spill);
    }
}

#[derive(Clone, Copy, Debug)]
struct Passage {
    to: Place,
    upstream: bool,
    left: f32,
}

pub use carp::{CarpCue, CarpPhase, CarpReel, WindCarp};

/// Metres from each square mark at which a strike accepts its invitation.
const REPLAY_REACH: f32 = 6.;
const DOUBLE_REACH: f32 = 3.25;

#[derive(Clone, Debug)]
pub struct Journey {
    pub carp: WindCarp,
    pub hall: Hall,
    pub waters: Waters,
    repair: Option<(u8, f32)>,
    pub progress: Progress,
    pub favors: Favors,
    /// The gathered square after the sisters come home.
    pub finale: Option<Finale>,
    pub street: Market,
    /// Static architecture. The travelling float is only part of the
    /// physical flight court, so the view can fade through paper panels.
    pub scenery: super::Court,
    pub ox: Option<Ceremony>,
    pub age: f32,
    pub trust: Trust,
    pub collar: f32,
    pub mask: u8,
    pub group: usize,
    pub flick: [f32; 2],
    /// First returning group touching each ribbon on the current pass.
    pub brushed: [Option<usize>; 2],
    /// The last group that actually changed, independent of the cursor.
    pub exchanged: usize,
    pub swapped: f32,
    pub previous_group: Species,
    pub ending: f32,
    pub hurt: f32,
    pub opened_for: f32,
    pub travelled: f32,
    pub parade_speed: f32,
    pub parade_yaw: f32,
    /// When the Ox left the dance for the procession, on `opened_for`.
    from_stage: Option<f32>,
    previous_parade: Option<Parade>,
    pub river_echo: bool,
    pub crossed_here: bool,
    passage: Option<Passage>,
    resume_slip: bool,
    guide_angle: f32,
    stray: bool,
    queued: Option<usize>,
    tandem: bool,
}

impl Journey {
    /// Resume from a checkpoint with the built layout.
    pub fn resume(progress: Progress) -> (Self, Flight) {
        Self::resume_in(progress, &super::layout::EMBEDDED)
    }
    /// Resume from a checkpoint with the collision of `layout`. The flight
    /// keeps that layout for every court the run reaches.
    pub fn resume_in(progress: Progress, layout: &super::layout::Layout) -> (Self, Flight) {
        // A resumed sweep starts on the pivot itself. Face across the far
        // shoulder, clear of the float, as if we just answered the charge.
        let (feet, yaw) = if progress.place == Place::Square
            && !progress.opened()
            && progress.lesson == Lesson::Sweep
        {
            (vec3(3., 0., -12.), std::f32::consts::FRAC_PI_4 * 3.)
        } else {
            progress.place.spawn(progress.upstream)
        };
        let scenery = progress.place.court_in(layout);
        let mut flight = Flight::at(feet, yaw, scenery.clone());
        flight.layout = *layout;
        flight.groups = progress.groups;
        let opened_for = if progress.opened() { 12. } else { 0. };
        let mut ox = None;
        match progress.place {
            Place::Square if progress.opened() => {
                flight.set_float(Some(procession::cart(opened_for)))
            }
            Place::Square => {
                let c = Ceremony::new(progress.lesson, 1.);
                flight.set_float(Some(c.float()));
                ox = Some(c);
            }
            Place::Street => flight.set_float(Some(cart(0.))),
            _ => {}
        }
        (
            Self {
                progress,
                scenery,
                carp: WindCarp::new(progress.upstream),
                hall: Default::default(),
                waters: Default::default(),
                repair: None,
                favors: Favors::default(),
                finale: Finale::gather(progress),
                street: Market::default(),
                ox,
                age: 0.,
                mask: 3,
                group: 2,
                flick: [0.; 2],
                brushed: [None; 2],
                exchanged: 2,
                swapped: 0.,
                previous_group: progress.groups[2],
                trust: Trust {
                    join: f32::from(progress.trusted),
                    ..Trust::default()
                },
                collar: f32::from(progress.fitted),
                hurt: 0.,
                ending: 0.,
                river_echo: false,
                travelled: 0.,
                parade_speed: 0.,
                parade_yaw: if Finale::gather(progress).is_some() {
                    0.
                } else {
                    std::f32::consts::FRAC_PI_2
                },
                from_stage: None,
                opened_for,
                previous_parade: None,
                crossed_here: false,
                passage: None,
                resume_slip: false,
                guide_angle: 0.,
                stray: false,
                queued: None,
                tandem: false,
            },
            flight,
        )
    }

    pub fn stray_ready(&self) -> bool {
        self.stray && !self.progress.fitted
    }
    pub fn mended(&self) -> bool {
        self.repair.is_some()
    }
    /// Which fracture closed, and how long ago in this performance.
    /// A later hit takes precedence, even if it lands during the flourish.
    pub fn repair(&self) -> Option<(u8, f32)> {
        let (slot, at) = self.repair?;
        (self.mask > slot).then_some((slot, self.age - at))
    }
    pub fn broken(&self) -> bool {
        self.mask == 0
    }
    pub fn pending_group(&self) -> Option<usize> {
        self.queued
    }
    pub fn at_perch(&self, p: Pose) -> bool {
        self.progress.place == Place::Aviary
            && self.progress.trusted
            && p.center().distance(PERCH) < 4.4
    }
    /// The perch and journal change the same three groups. Neither may
    /// reassign a bird in mid-call or change which species crossed a ribbon.
    pub fn can_fit(&self, game: &Flight) -> bool {
        self.progress.place == Place::Aviary
            && self.progress.trusted
            && self.queued.is_none()
            && !self.tandem
            && game.home() == 3
            && !game.slipping()
            && !self.in_passage()
            && !self.broken()
    }
    pub fn fit_group(&mut self, game: &mut Flight, group: usize, species: Species) -> bool {
        if group >= self.progress.groups.len()
            || !self.can_fit(game)
            || !self.progress.knows(species)
            || self.progress.groups[group] == species
        {
            return false;
        }
        self.group = group;
        self.exchange(game, group, species);
        true
    }
    fn exchange(&mut self, game: &mut Flight, i: usize, species: Species) {
        self.previous_group = std::mem::replace(&mut self.progress.groups[i], species);
        game.groups = self.progress.groups;
        self.exchanged = i;
        self.swapped = 1.;
    }
    pub fn double_practice(layout: &super::layout::Layout, groups: [Species; 3]) -> (Self, Flight) {
        let (mut n, _) = Self::resume_in(
            Progress {
                place: Place::Square,
                groups,
                through: true,
                fitted: true,
                ..Progress::default()
            },
            layout,
        );
        let mut game = Flight::at(vec3(3.4, 0., 2.), 0., n.scenery.clone());
        game.layout = *layout;
        game.groups = groups;
        let ox = Ceremony::double_turn(1.);
        game.set_float(Some(ox.float()));
        n.ox = Some(ox);
        (n, game)
    }
    /// The Ox offers its circles, except while the square waits for the last
    /// dance. The gold one lies on the way to the ring, so a stray strike
    /// would start a fight. A player who tracks the Ox still finds it open.
    pub fn ox_invites(&self) -> bool {
        self.ox.is_none()
            && (self.finale.is_none() || (!self.dancing() && self.progress.outing.pin == Lead::Ox))
    }
    pub fn double_invitation(&self, p: Pose) -> bool {
        self.progress.place == Place::Square
            && self.ox_invites()
            && self.progress.wins >= 2
            && p.center().distance(DOUBLE_MARK) < DOUBLE_REACH
    }
    pub fn invitation(&self, p: Pose) -> bool {
        self.progress.place == Place::Square
            && self.ox_invites()
            && self.progress.opened()
            && (p.center() - REPLAY).length() < REPLAY_REACH
    }
    pub fn in_passage(&self) -> bool {
        self.passage.is_some()
    }
    pub fn in_bow(&self) -> bool {
        self.ox.as_ref().is_some_and(|o| o.phase == Phase::Bow)
    }
    pub fn select(&mut self, direction: i32) {
        self.group = (self.group as i32 + direction).rem_euclid(3) as usize;
    }
    pub fn fade(&self) -> f32 {
        if let Some(o) = &self.ox
            && o.phase == Phase::Bow
        {
            return 1. - ease((o.duration() - o.time) / 0.32);
        }
        self.passage
            .map_or_else(|| 1. - ease(self.age / 0.37), |p| 1. - ease(p.left / 0.21))
    }
    pub fn beetle(&self, p: Pose) -> Vec3 {
        let f = ease(self.trust.join);
        let arm = p.center() + p.forward().cross(Vec3::Y) * 0.48;
        let high = Vec3::Y * (0.1 * (self.age * 3.8).sin() + f * (1. - f) * 5.);
        Trust::at(self.guide_angle).lerp(arm, f) + high
    }
    fn leave(&mut self, to: Place, upstream: bool) {
        self.passage = Some(Passage {
            to,
            upstream,
            left: 0.21,
        });
    }
    fn arrive(&mut self, game: &mut Flight, dest: Passage, tick: &mut Tick) {
        let mut p = Progress {
            place: dest.to,
            upstream: dest.upstream,
            ..self.progress
        };
        // Keep the pre-boarding checkpoint intact through the whole fade.
        // Only reaching the canal brings both voices home.
        if self.progress.place == Place::Opera
            && dest.to == Place::Canal
            && p.outing.chapter == Chapter::Moon
        {
            p.outing.chapter = Chapter::Home;
            tick.outing = Some(OutingCue::Home);
        }
        let previous = game.pose;
        let slot = self.group;
        let intact = self.mask;
        // The run keeps its tuning and layout through every arch.
        let feel = game.feel;
        (*self, *game) = Self::resume_in(p, &game.layout);
        game.feel = feel;
        self.group = slot;
        if p.place != Place::Aviary {
            self.mask = intact;
        }
        // The arch gathers the body. Carry the last stride and forward
        // momentum into the next street even when the canal leads south.
        game.pose.stride = previous.stride;
        game.pose.gait_speed = previous.gait_speed.min(10.);
        game.pose.velocity = game.pose.forward() * previous.horizontal_speed().min(10.);
        game.previous = game.pose;
    }
    fn damage(&mut self, tick: &mut Tick) {
        if self.hurt > 0. {
            return;
        }
        self.hurt = 1.7;
        self.mask = self.mask.saturating_sub(1);
        tick.moment = Some(if self.broken() {
            Moment::Break
        } else {
            Moment::Nick
        });
    }

    /// Use the same returning groups for the paper, ribbons and hanging
    /// chime. A decorative bird and a group still drifting outward never count.
    fn brush(game: &Flight, before: Pose, at: Vec3, r: f32) -> Option<usize> {
        Self::brushes(game, before, at, r).next()
    }
    fn brushes(game: &Flight, before: Pose, at: Vec3, r: f32) -> impl Iterator<Item = usize> {
        (0..3).filter(move |&i| {
            if !game.homing(i) {
                return false;
            }
            let a = before.flock[i] - at;
            let d = game.pose.flock[i] - before.flock[i];
            let u = (-a.dot(d) / d.length_squared().max(f32::EPSILON)).clamp(0., 1.);
            (a + d * u).length() < r
        })
    }
    fn home(&mut self, game: &mut Flight, before: Pose, strike: bool, tick: &mut Tick) {
        let p = game.pose;
        if !self.progress.fitted {
            self.stray |=
                (game.slipping() || tick.flight.recall) && p.center().distance(SILL) < 5.3;
            if tick.flight.recall && self.stray {
                self.progress.fitted = true;
                tick.moment = Some(Moment::Sill);
            }
        }
        if self.progress.fitted {
            self.collar = (self.collar + DT * 1.6).min(1.);
        }
        if strike && self.at_perch(p) {
            self.queued = Some(self.group);
            if game.home() != 3 {
                tick.moment = Some(Moment::Queued);
            }
        }
        if game.home() == 3
            && let Some(i) = self.queued.take()
        {
            let next = self.progress.cycle(self.progress.groups[i], 1);
            self.exchange(game, i, next);
            tick.moment = Some(match next {
                Species::Beetle => Moment::Perch,
                Species::Starling => Moment::Starlings,
                Species::Spider => Moment::Spiders,
            });
        }
        if tick.flight.split {
            self.tandem = false;
            self.brushed = [None; 2];
        }
        // The flock proves the line. Braking to hover above a ribbon
        // must not invalidate a real contact made by the returning group.
        if tick.flight.recall && self.progress.mixed() {
            self.tandem = true;
        }
        // A pass is proved by returning animals crossing a real hanging
        // strip. A nearby mask on the wrong side of the post is not enough.
        for (i, at) in STRIPS.into_iter().enumerate() {
            if self.brushed[i].is_none()
                && let Some(hit) = Self::brush(game, before, at, 1.14)
            {
                self.brushed[i] = Some(hit);
                self.flick[i] = 1.;
                tick.strip = true;
            }
        }
        if self.tandem && game.home() == 3 {
            self.tandem = false;
            if !self.progress.finished && self.brushed.iter().any(Option::is_some) {
                self.progress.finished = true;
                self.ending = 7.;
                tick.moment = Some(Moment::NewBody);
            } else if !self.progress.finished && tick.moment.is_none() {
                tick.moment = Some(Moment::ClearPaper);
            }
        }
        if self.collar >= 1. && in_gate(&self.scenery, p.feet, GATE, 4.) {
            self.leave(Place::Street, false);
        } else if self.progress.opened() && in_gate(&self.scenery, p.feet, SIDE_GATE, 2.6) {
            self.leave(Place::Canal, true);
        }
    }

    fn square(&mut self, game: &mut Flight, before: Pose, strike: bool, tick: &mut Tick) {
        let Some(ox) = &mut self.ox else {
            game.skirt_ox(self.parade(), self.parade_yaw);
            let double = self.double_invitation(game.pose);
            if (double || self.invitation(game.pose)) && strike {
                // Answer the familiar steps to volunteer for another dance.
                let side = if self.progress.wins % 2 == 1 { -1. } else { 1. };
                let mut c = if double {
                    Ceremony::double_turn(side)
                } else {
                    Ceremony::encore(side)
                };
                if game.slipping() && !game.recall_pending {
                    // Only the approach flown after the invitation counts.
                    c.join_in_flight(game.pose);
                }
                game.set_float(Some(c.float()));
                self.ox = Some(c);
                self.repair = None;
                self.mask = 3;
                // The square waits through a rematch and gathers after it.
                self.finale = None;
                tick.moment = Some(Moment::Rematch);
            } else if in_gate(&self.scenery, game.pose.feet, GATE, 4.2) {
                self.leave(Place::Garden, false);
            }
            self.dance(game, strike, tick);
            return;
        };
        tick.bell = ox.step(game, before, tick.flight, strike);
        if self.progress.finished
            && ox.mends()
            && tick.bell.interrupt
            && !tick.bell.hit
            && self.repair.is_none()
            && (1..3).contains(&self.mask)
        {
            self.repair = Some((self.mask, self.age));
            self.mask += 1;
            self.hurt = 0.;
            tick.outing = Some(OutingCue::Mend);
        }
        if !self.progress.opened() && tick.bell.learned {
            self.progress.lesson = ox.lesson;
        }
        if ox.phase == Phase::Bow && !tick.bell.bow {
            // Start the turn on the last stride and finish on a planted foot.
            // Even a backwards rescue gets a turn, never a one-frame flip.
            let offset = game.pose.feet - ox.origin();
            let settle = ease(1. - offset.distance(BOW_MARK) / 2.1);
            let stride = super::wrap(game.pose.yaw - before.yaw);
            let face = super::wrap(offset.x.atan2(offset.z) - before.yaw);
            let turn = stride * (1. - settle) + face * 0.125 * settle;
            game.pose.yaw = super::wrap(before.yaw + turn.clamp(-0.115, 0.115));
        }
        if tick.bell.complete {
            self.progress.wins = self.progress.wins.saturating_add(1);
            self.progress.lesson = Lesson::Final;
            self.repair = None;
            self.mask = 3;
            self.opened_for = 0.;
            self.previous_parade = None;
            self.favors = Favors::default();
            self.travelled = 0.;
            self.from_stage = None;
            self.finale = Finale::gather(self.progress);
            // The Ox either waits on its stage for the last dance or leads
            // the procession from where the two of them bowed.
            let (feet, yaw) = if self.finale.is_some() {
                (finale::RETURN, 0.)
            } else {
                (vec3(0., 0., -9.), std::f32::consts::PI + 0.33)
            };
            self.parade_yaw = yaw;
            self.parade_speed = 0.;
            self.ox = None;
            *game = Flight {
                feel: game.feel,
                layout: game.layout,
                ..Flight::at(feet, 0., Place::Square.court_in(&game.layout))
            };
            game.set_float(Some(procession::cart(self.opened_for)));
            game.groups = self.progress.groups;
            self.age = 0.;
            tick.entered = true;
            tick.moment = Some(Moment::JoinParade);
        } else if tick.bell.hit && !tick.bell.bow {
            self.damage(tick);
        }
    }

    fn garden(&mut self, p: Pose, tick: &mut Tick) {
        if !self.progress.trusted {
            match self.trust.step(p.feet) {
                Change::None => {}
                Change::Tick => tick.tap = true,
                Change::Follow => tick.moment = Some(Moment::Follow),
                Change::Fold => tick.moment = Some(Moment::Fold),
                Change::Join => {
                    self.progress.trusted = true;
                    tick.moment = Some(Moment::Trust);
                }
            }
        } else {
            self.trust.join = (self.trust.join + DT * 0.8).min(1.);
        }
        // The guide curves back along the bank if we cut through the basin.
        // This is display motion only. The crossing checks use the physical bank.
        let target = self.trust.guide();
        let angle = target.x.atan2(target.z).rem_euclid(std::f32::consts::TAU);
        self.guide_angle += (angle - self.guide_angle) * (1. - (-12. * DT).exp());
        if in_gate(&self.scenery, p.feet, GATE, 4.2)
            && (!self.progress.trusted || self.trust.join >= 1.)
        {
            self.leave(Place::Canal, false);
        }
    }

    fn canal(&mut self, before: Pose, p: Pose, tick: &mut Tick) {
        if before.feet.z * p.feet.z <= 0. && !self.river_echo && before.feet.z != p.feet.z {
            self.river_echo = true;
            tick.moment = Some(Moment::Bridge);
        }
        // Rushing into a stone pier can chip the mask. A low glide through
        // the arch and a high pass over its crown are equally safe.
        // The solver leaves us up to a step short of the stone. Use its
        // actual impact, never a second, smaller trigger behind the wall.
        if let Some((at, normal_speed)) = tick.flight.wall
            && (at.x.abs() - 6.).abs() < 0.01
            && at.z.abs() < 0.01
            && before.horizontal_speed() > 14.
            && normal_speed > 10.
        {
            self.damage(tick);
        }
        if p.feet.z > 24. && p.feet.x.abs() < 5. {
            self.leave(Place::Garden, false);
        } else if in_gate(&self.scenery, p.feet, GATE, 4.2) {
            self.leave(Place::Aviary, false);
        }
    }

    /// Called once per fixed tick. Host sound, animation and saves observe the
    /// result. They cannot score a hit, add a creature or force a crossing.
    pub fn step(&mut self, game: &mut Flight, input: Input, strike: bool) -> Tick {
        let release = super::Release {
            yaw: input.yaw,
            coast: input.coast,
            ..super::Release::default()
        };
        self.step_with_return(game, input, strike, release)
    }

    /// Only the flight pilot knows which part of the current glide came
    /// from real steering. Preview a call with that steering still held.
    /// The release command never enters the running flight or its score.
    pub fn step_with_return(
        &mut self,
        game: &mut Flight,
        input: Input,
        strike: bool,
        returning: super::Release,
    ) -> Tick {
        let mut tick = Tick::default();
        if self.broken() {
            return tick;
        }
        self.age += DT;
        self.swapped = (self.swapped - DT).max(0.);
        self.ending = (self.ending - DT).max(0.);
        self.hurt = (self.hurt - DT).max(0.);
        for value in &mut self.flick {
            *value = (*value - DT * 1.4).max(0.);
        }
        // The player may press again while a recall is finishing or while
        // the bow owns the pose. Only carry a grip that is still down when
        // control returns. Letting go or landing cancels the deferred press.
        let mut input = input;
        lesson::prepare(self, game, &mut input);
        let held = input.held && !input.land;
        input.launch |= std::mem::take(&mut self.resume_slip) && held;
        let carry = held && (input.launch || game.slipping() || game.launches > 0);
        if let Some(mut passage) = self.passage {
            passage.left -= DT;
            if passage.left <= 0. {
                self.arrive(game, passage, &mut tick);
                self.resume_slip = carry;
                tick.entered = true;
                return tick;
            }
            self.passage = Some(passage);
        }
        if let Some(ox) = &self.ox {
            ox.prepare(game);
        } else if self.progress.place == Place::Street {
            game.set_float(Some(cart(self.age)));
        } else if self.progress.place == Place::Square && self.passage.is_none() {
            self.advance_parade(game);
        }
        let before = game.pose;
        let bow = self.ox.as_ref().filter(|o| o.phase == Phase::Bow);
        let bowing = bow.is_some();
        tick.flight = game.step(bow.map_or(input, |o| approach_bow(before.feet - o.origin())));
        tick.flight.rings = 0;
        tick.flight.complete = false;
        for (i, group) in game.groups.iter().enumerate() {
            if *group == Species::Beetle && !before.home[i] && game.pose.home[i] {
                tick.shells += 1;
            }
        }
        if self.passage.is_some() {
            return tick;
        }
        match self.progress.place {
            Place::Aviary => self.home(game, before, strike, &mut tick),
            Place::Street => self.visit_street(game, before, &mut tick),
            Place::Square => self.square(game, before, strike, &mut tick),
            Place::Garden => self.garden(game.pose, &mut tick),
            Place::Canal => {
                self.canal(before, game.pose, &mut tick);
                if !self.broken() && self.passage.is_none() {
                    let paper_fish = (self.progress.finished
                        && !self.progress.outing.fish
                        && self.waters.chase.is_none())
                    .then_some(waters::FISH);
                    tick.carp = self.carp.step(game, paper_fish);
                    lesson::learn(self, game, before, &mut tick);
                    if self.progress.finished && !self.crossing(game.pose, strike, &mut tick) {
                        waters::step(self, game, before, strike, &mut tick);
                    }
                }
            }
            Place::Opera => {
                if !self.crossing(game.pose, strike, &mut tick) {
                    opera::step(self, game, before, strike, returning, &mut tick);
                }
            }
        }
        if self.progress.outing.pin != Lead::Story
            && self.progress.outing.pin.complete(self.progress)
        {
            self.progress.outing.pin = Lead::Story;
        }
        if bowing || tick.bell.bow {
            self.resume_slip = carry;
            // A pending press belongs to the procession, never to the bow.
            game.launches = 0;
            game.jumps = 0;
        }
        self.visit_favors(game, before, &mut tick);
        tick
    }
}

const BOW_MARK: Vec3 = crate::flight::layout::v(crate::flight::layout::SQUARE.place.bow_mark);

/// Steer around the near shoulder and brake on the stones opposite the Ox.
/// The last recall, landing, footsteps and homecoming notes all belong to
/// normal flight. The scoring step still belongs entirely to the player.
fn approach_bow(offset: Vec3) -> Input {
    let flank = vec3(offset.x.signum() * 3.55, 0., 2.4);
    let goal = flank.lerp(BOW_MARK, ease((offset.z + 0.95) / 3.35));
    let delta = goal - offset;
    Input {
        movement: Vec2::new(delta.x, -delta.z) * 1.25,
        ..Input::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gold_and_jade_invitations_never_share_ground() {
        let gap = map::DOUBLE_MARK.distance(map::REPLAY);
        assert!(gap >= DOUBLE_REACH + REPLAY_REACH, "{gap}");
    }

    #[test]
    fn damage_invulnerability_blocks_a_second_hit_until_hurt_expires() {
        let (mut n, mut g) = Journey::resume(Progress {
            place: Place::Canal,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            trusted: true,
            ..Progress::default()
        });
        let mut first = Tick::default();
        n.damage(&mut first);
        assert_eq!((n.mask, first.moment), (2, Some(Moment::Nick)));
        assert!(n.hurt > 0.);

        // A second hit during the hurt window leaves the mask intact.
        let mut blocked = Tick::default();
        n.damage(&mut blocked);
        assert_eq!((n.mask, blocked.moment), (2, None));

        // Once the grace period decays, another hit chips the mask again.
        for _ in 0..1200 {
            if n.hurt == 0. {
                break;
            }
            n.step(&mut g, Input::default(), false);
        }
        assert_eq!(n.hurt, 0.);
        let mut second = Tick::default();
        n.damage(&mut second);
        assert_eq!((n.mask, second.moment), (1, Some(Moment::Nick)));
    }

    #[test]
    fn progress_valid_rejects_upstream_outside_the_canal() {
        let canal = Progress {
            place: Place::Canal,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            trusted: true,
            finished: true,
            upstream: true,
            outing: Outing {
                chapter: Chapter::Landing,
                ..Outing::default()
            },
            ..Progress::default()
        };
        assert!(canal.valid());
        for place in [
            Place::Aviary,
            Place::Street,
            Place::Square,
            Place::Garden,
            Place::Opera,
        ] {
            assert!(!Progress { place, ..canal }.valid(), "{place:?}");
        }
    }
}

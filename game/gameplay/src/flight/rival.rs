//! A practice opponent that flies where the Saint flew, one beat late.
//! It reads the finished flight tick and owns only its own body, light and
//! bird. It never steps the flight, steers it or moves a group.
use super::{
    Court, DT, Events, Flight, HZ, Input, Pose, Release, Species, Vec3, ceremony::contact, damp,
    ease, seconds, wrap,
};
use glam::Vec2;

mod body;
mod lead;
pub mod rehearsal;
mod trail;
pub use lead::Bird;
use lead::MARKS;
use trail::Trail;

/// Seconds in one beat at the festival's 112 per minute.
pub const BEAT: f32 = 60. / 112.;
pub const LIGHTS: u8 = 3;
pub const CRACKS: u8 = 3;
/// Reach of the robe around a homing scout. The widest beetle still fits.
const CATCH: f32 = 1.7;
/// Between the two bodies, or between the mask and the robe's own bird.
const TOUCH: f32 = 1.25;
/// A scout this far to one side of the line was not flown past.
const WIDE: f32 = 4.;
/// Metres the Saint has to cover in a beat. Below this the robe gains.
const TRAVEL: f32 = 3.;
/// Metres a second below which a Saint in the air has stopped for the robe.
const MOVING: f32 = 9.;
/// Beats behind the Saint in the first exchange, then in the second.
const BEHIND: [f32; 2] = [1.25, 1.];
/// Metres beside the Saint's line in the second exchange.
const WING: f32 = 3.;
/// The robe hesitates at a call. It keeps this share of its pace until the
/// scout is home.
const HEED: f32 = 0.25;
/// Metres of open court a turn across the robe needs.
const TURN: f32 = 11.;
/// The farthest it moves in one step, three times the Saint's own flight.
const STRIDE: f32 = 0.5;
/// The longest a call is followed ahead of time to see whether it catches.
const FORESEE: u16 = 150;
/// Steps ahead on its line that it closes up for a wall.
const CORNER: f32 = 36.;
/// Calls this many steps later have to catch as well before it comes on.
const STEADY: [u16; 3] = [36, 24, 12];
/// Beats of safety after a catch, and after a crack.
const PAUSE: f32 = 3.;
const GRACE: f32 = 2.;
const BOW: f32 = 3.2;

/// Whole simulation steps nearest to a number of beats.
fn beats(count: f32) -> u16 {
    seconds(count * BEAT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// On foot a few steps away until the mask next opens.
    Wait,
    /// The first two exchanges, on the Saint's own path.
    Follow,
    /// A light is lit. Nothing can hurt the Saint here.
    Caught,
    /// A crack was taken. The two part before the next attempt.
    Recoil,
    /// On the way to the start of its own line.
    Cross,
    /// At the mark until the Saint comes near on foot.
    Ready,
    /// Two beats of warning before it leaves.
    Steps,
    Fly,
    /// Landed and open after its own call.
    Open,
    /// All three lights are lit. It comes to stand in front of the Saint.
    Meet,
    Bow,
    Done,
}

/// The spot where the Saint sent a scout ahead, until that scout is home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub at: Vec3,
    pub group: usize,
    from: Vec3,
    /// Ticks since the Saint flew past.
    passed: Option<u16>,
    /// A call on the next step catches the robe. Nothing else lights it.
    pub ready: bool,
    pub called: bool,
    /// Steps a called scout still hangs before its dive. Only bats wait.
    hang: u16,
    /// Called from the far side of a landed robe.
    beyond: bool,
    /// Called by a Saint in full flight, not one who stopped to wait.
    moving: bool,
}

impl Gate {
    pub fn passed(&self) -> bool {
        self.passed.is_some()
    }
}

/// Everything that happened on one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feedback {
    pub beat: bool,
    pub ready: bool,
    /// The robe's own bird leaves, then hears its call.
    pub sent: bool,
    pub called: bool,
    pub landed: bool,
    pub caught: bool,
    /// The scout came home without meeting the robe.
    pub missed: bool,
    pub hit: bool,
    /// It landed and went straight on, because nobody earned an opening.
    pub left: bool,
    /// The last crack. The exchange starts over with its lights.
    pub broken: bool,
    pub bow: bool,
    pub done: bool,
    away: Vec3,
}

impl Feedback {
    /// Part the two on a hit, as the wave does in bell practice.
    pub fn apply_hit(&self, game: &mut Flight) {
        if self.hit {
            let v = game.pose.velocity;
            game.pose.velocity = Vec3::new(v.x * 0.28, v.y, v.z * 0.28) + self.away * 10.;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rival {
    pub act: Act,
    /// Lights lit on the robe's collar, which is also the exchange.
    pub lights: u8,
    /// Cracks still to spare on the Saint's mask.
    pub cracks: u8,
    pub pose: Pose,
    pub gate: Option<Gate>,
    pub bird: Option<Bird>,
    /// Steps in this act.
    pub age: u16,
    previous: Pose,
    ticks: u32,
    grace: u16,
    trail: Trail,
    /// Where the robe stood when it began to join a moving line.
    held: Pose,
    join: f32,
    /// Steps between the Saint and the pose being repeated.
    lag: f32,
    exposed: u16,
    /// Whether the repeated step was off the ground.
    aloft: bool,
    leg: usize,
    spot: Option<Vec3>,
    /// The Saint's side it keeps to in the second exchange, and the one it
    /// would rather have. Right is one.
    side: f32,
    wish: f32,
    /// Metres beside the line on this step.
    wide: f32,
    /// The share of its width it may use, and the step on the Saint's line
    /// up to which that holds.
    narrow: [f32; 2],
    along: Vec3,
    /// A miss sends it to the Saint's other side once it is back on foot.
    fooled: bool,
    /// Steps the Saint has flown after this line of its own, and whether the
    /// robe or its bird hit the mask on it.
    chased: u16,
    struck: bool,
    /// What the player's hands were doing on this step, and how far the aim
    /// turned since the last one.
    hand: Option<Release>,
    /// Set while a call is being tried out, so the trial stays one deep.
    blind: bool,
}

/// Closest approach of a relative segment to the origin, within reach.
fn sweep(a: Vec3, b: Vec3, reach: f32) -> bool {
    contact::sweep_group(a, b, 0., reach).0
}

fn phase(ticks: f32) -> f32 {
    ticks * DT / BEAT
}

impl Rival {
    /// It starts in view, a few steps ahead and to one side.
    pub fn new(game: &Flight) -> Self {
        let saint = game.pose;
        let ahead = saint.forward();
        let off = ahead * 3.6 + Vec3::Y.cross(ahead) * 2.4;
        let feet = saint.feet + off * body::room(saint.feet, off, &game.court);
        let pose = Pose {
            feet: feet.with_y(game.court.floor(feet, super::RADIUS, 0.)),
            yaw: wrap(saint.yaw + std::f32::consts::PI),
            time: saint.time,
            ..Pose::default()
        }
        .gathered();
        Self {
            act: Act::Wait,
            lights: 0,
            cracks: CRACKS,
            pose,
            gate: None,
            bird: None,
            age: 0,
            previous: pose,
            ticks: 0,
            grace: 0,
            trail: Trail::new(saint),
            held: pose,
            join: 0.,
            lag: 0.,
            exposed: 0,
            aloft: false,
            leg: 0,
            spot: None,
            side: 1.,
            wish: 1.,
            wide: 0.,
            narrow: [1., 0.],
            along: ahead,
            fooled: false,
            chased: 0,
            struck: false,
            hand: None,
            blind: false,
        }
    }

    pub fn interpolated(&self, fraction: f32) -> Pose {
        self.previous.between(self.pose, fraction)
    }

    /// Beats since the exercise began. The fraction is the time into one.
    pub fn beat(&self) -> f32 {
        phase(self.ticks as f32)
    }

    /// Beats into the present act.
    pub fn since(&self) -> f32 {
        phase(f32::from(self.age))
    }

    /// The robe follows by a beat and a quarter, then by one.
    pub fn delay(&self) -> f32 {
        BEAT * BEHIND[usize::from(self.lights.min(1))]
    }

    /// The Saint's side it flies on in the second exchange. Right is one.
    pub fn side(&self) -> Option<f32> {
        (self.lights == 1).then_some(self.side)
    }

    /// Only while the robe is on a line of its own does it lead.
    pub fn leads(&self) -> bool {
        matches!(
            self.act,
            Act::Cross | Act::Ready | Act::Steps | Act::Fly | Act::Open
        )
    }

    /// The two bows share one hold. The Saint stands still through it.
    pub fn holds(&self, game: &Flight) -> bool {
        matches!(self.act, Act::Meet | Act::Bow) && game.grounded() && game.pose.home == [true; 3]
    }

    pub fn bow(&self) -> f32 {
        if self.act != Act::Bow {
            return 0.;
        }
        let t = f32::from(self.age) * DT;
        ease(t / 0.8) * (1. - ease((t - BOW + 0.8) / 0.8))
    }

    /// How far the opening still is, from one to nothing. In the first
    /// exchange only time is left. In the second the robe also has to come
    /// under the scout's way home, so a straight line never closes it.
    pub fn opening(&self, game: &Flight) -> Option<f32> {
        let gate = self.gate.filter(|g| self.act == Act::Follow && !g.called)?;
        let way = (gate.at - gate.from).with_y(0.).normalize_or_zero();
        let before = match gate.passed {
            Some(ticks) => -f32::from(ticks),
            None => {
                let left = (gate.at - game.pose.center()).dot(way).max(0.);
                left / game.pose.horizontal_speed().max(4.) * HZ
            }
        };
        let time = phase((before + self.lag - hears(game, gate.group)).max(0.)) / 2.;
        let aside = if self.lights == 1 {
            let (a, b) = (gate.at, game.pose.center());
            let robe = self.pose.center();
            let gap = (b - a).with_y(0.);
            let t = (robe - a).dot(gap) / gap.length_squared().max(0.1);
            let off = (robe - a - gap * t.clamp(0., 1.)).with_y(0.).length();
            (off - CATCH) / (WING - CATCH)
        } else {
            0.
        };
        Some(time.max(aside).clamp(0., 1.))
    }

    /// Where it will fly beside the Saint's line, from itself at nothing to
    /// abreast of the Saint at one. On foot it runs ahead of the shoulder.
    pub fn lane(&self, u: f32) -> Option<Vec3> {
        let side = self.side()?;
        match self.act {
            Act::Wait => Some(self.pose.feet + self.pose.forward() * (1. + 9. * u)),
            Act::Follow if self.gate.is_none_or(|g| !g.called) => {
                let p = self.trail.sample(self.lag * (1. - u)).0;
                Some(p.feet + p.forward().cross(Vec3::Y) * (side * WING))
            }
            _ => None,
        }
    }

    /// Metres beside the Saint's line, and which way that line runs.
    fn beside(&self) -> Vec3 {
        self.along.cross(Vec3::Y) * self.wide
    }

    /// The stretch of its line that its own bird still has to fly home
    /// along, as two distances on that line.
    pub fn danger(&self) -> Option<[f32; 2]> {
        let bird = self.bird.filter(|b| b.waiting() || b.homing)?;
        Some([bird.along(), self.flown().max(bird.along())])
    }

    /// Its next line, or the one it is on, from mark to mark.
    pub fn line(&self, t: f32) -> Option<Vec3> {
        self.leads().then(|| lead::path(self.leg, t))
    }

    fn enter(&mut self, act: Act) {
        if act == Act::Wait && std::mem::take(&mut self.fooled) {
            self.wish = -self.wish;
        }
        self.act = act;
        self.age = 0;
        self.held = self.pose;
    }

    /// The stick, the aim and the coasting that a call on the next step would
    /// come home under. Tell it before each step. Without it, the light can
    /// only guess from the way the Saint is moving.
    pub fn feel(&mut self, mut hand: Release) {
        if let Some(last) = self.hand
            && hand.turn == 0.
        {
            hand.turn = wrap(hand.yaw - last.yaw).clamp(-0.06, 0.06);
        }
        self.hand = Some(hand);
    }

    /// Advance after one flight step.
    pub fn step(&mut self, game: &Flight, events: Events) -> Feedback {
        let mut out = Feedback::default();
        let before = self.beat() as u32;
        self.ticks += 1;
        self.age = self.age.saturating_add(1);
        out.beat = self.beat() as u32 != before;
        self.grace = self.grace.saturating_sub(1);
        self.previous = self.pose;
        self.trail.push(game.pose, !game.grounded());
        let exposed = game.pose.home != [true; 3];
        self.exposed = if exposed {
            self.exposed.saturating_add(1)
        } else {
            0
        };
        self.advance(game, exposed, &mut out);
        self.pose.time = game.pose.time;
        self.scout(game, events, &mut out);
        self.meet(game, exposed, &mut out);
        // The Saint is whole again and may take off at any moment. From here
        // the robe is only waiting, wherever it is, and picks a side afresh.
        if self.act == Act::Follow && !exposed {
            self.enter(Act::Wait);
        }
        out
    }

    fn advance(&mut self, game: &Flight, exposed: bool, out: &mut Feedback) {
        let saint = game.pose;
        let court = &game.court;
        match self.act {
            Act::Wait => {
                self.wait(saint, court);
                if exposed {
                    self.join(saint, court);
                }
            }
            Act::Follow => self.follow(saint, court),
            Act::Caught | Act::Recoil => {
                // Come back to the Saint while the light is still settling.
                if self.act == Act::Caught && self.lights < 2 && self.age > beats(1.) {
                    self.wait(saint, court);
                } else {
                    self.drift(saint, court);
                }
                let rest = if self.act == Act::Caught {
                    PAUSE
                } else {
                    GRACE
                };
                if self.age >= beats(rest) {
                    match self.lights {
                        LIGHTS => self.enter(Act::Meet),
                        2 => self.cross(),
                        _ => self.enter(Act::Wait),
                    }
                }
            }
            Act::Cross | Act::Ready | Act::Steps | Act::Fly | Act::Open => {
                self.lead(game, exposed, out);
            }
            Act::Meet => {
                if !self.holds(game) {
                    self.spot = None;
                    self.stand(saint, court);
                    self.age = 0;
                } else if saint.horizontal_speed() < 0.6 || self.spot.is_some() {
                    let spot = *self
                        .spot
                        .get_or_insert_with(|| body::facing(saint, self.pose.feet, court));
                    let left = self.walk_to(spot, saint, court);
                    if left < 0.25 || self.age > seconds(4.) {
                        out.bow = true;
                        self.enter(Act::Bow);
                    }
                } else {
                    self.stand(saint, court);
                }
            }
            Act::Bow | Act::Done => {
                self.rest(saint, court);
                if self.act == Act::Bow && self.age >= seconds(BOW) {
                    out.done = true;
                    self.enter(Act::Done);
                }
            }
        }
    }

    // Repeat the Saint's recorded pose. The robe first steps from its waiting
    // place onto the line, in time for the first repeated takeoff.
    fn follow(&mut self, saint: Pose, court: &Court) {
        // Stopping, circling on the spot or drifting lets it catch up along
        // the same line. A beat of real travel restores the full delay.
        let beat = BEAT * HZ;
        let idle =
            f32::from(self.exposed) > beat && saint.feet.distance(self.trail.feet(beat)) < TRAVEL;
        let full = self.delay() * HZ;
        // It heeds a call from a Saint in flight, and only once a hanging
        // scout lets go. One who stopped in the air gets no such grace.
        let heeds = self
            .gate
            .is_some_and(|g| g.called && g.moving && g.hang == 0);
        self.lag = if heeds {
            (self.lag + 1. - HEED).min(full + trail::SPARE)
        } else if self.lag > full {
            (self.lag - 1.).max(full)
        } else {
            (self.lag + if idle { -1. } else { 0.5 }).clamp(0., full)
        };
        let (mut line, aloft) = self.trail.sample(self.lag);
        line.feet = self.beside_line(line, court);
        let joined = ease(f32::from(self.age) / self.join);
        self.pose = self.held.between(line, joined);
        // The line can turn past the half circle while the robe still joins
        // it, so the heading chases it instead of blending from the start.
        let turn = joined.powi(4).max(damp(9.));
        let yaw = self.previous.yaw;
        self.pose.yaw = wrap(yaw + wrap(line.yaw - yaw) * turn);
        // Whatever pulls on it, it flies there, and round what is solid. It
        // never jumps.
        self.pose.feet = body::reach(self.previous.feet, self.pose.feet, STRIDE, court);
        self.pose.flock = [self.pose.center(); 3];
        self.aloft = aloft;
    }

    // In the second exchange it has learned the line and keeps to one side.
    // A robe that gains on a loiterer comes back onto the line, and one
    // beside a wall or a pier closes up.
    fn beside_line(&mut self, line: Pose, court: &Court) -> Vec3 {
        let turn = damp(9.);
        self.along = self
            .along
            .lerp(line.forward(), turn)
            .normalize_or(line.forward());
        let Some(side) = self.side() else {
            return body::inside(line.feet);
        };
        let near = (self.lag / (self.delay() * HZ)).min(1.);
        let full = WING * near;
        // Its way for the next moments is already flown, so it can close up
        // before a corner instead of at it, and stays closed until it is past.
        let step = self.ticks as f32 - self.lag;
        let soon = self.corner(CORNER, side * full, court);
        if soon <= self.narrow[0] || step >= self.narrow[1] {
            self.narrow = [soon, step + CORNER];
        }
        self.wide += (side * full * self.narrow[0] - self.wide) * turn;
        // Here and now it takes no more than there is.
        let most = full * body::room(line.feet, self.along.cross(Vec3::Y) * (side * full), court);
        self.wide = self.wide.clamp(-most, most);
        body::inside(line.feet + self.beside())
    }

    /// The share of a width beside the line that is clear some steps ahead.
    fn corner(&self, soon: f32, wide: f32, court: &Court) -> f32 {
        let p = self.trail.sample((self.lag - soon).max(0.)).0;
        body::room(p.feet, p.forward().cross(Vec3::Y) * wide, court)
    }

    // Farther across the court it takes longer to reach the line.
    fn join(&mut self, saint: Pose, court: &Court) {
        self.lag = self.delay() * HZ;
        self.along = saint.forward();
        self.wide = self.side().map_or(0., |side| side * WING);
        let clear = [0., 12., 24., CORNER]
            .map(|soon| self.corner(soon, self.wide, court))
            .into_iter()
            .fold(1_f32, f32::min);
        self.narrow = [clear, self.ticks as f32 - self.lag + CORNER];
        let far = self.pose.feet.distance(self.trail.feet(self.lag));
        self.join = (self.lag * 0.9).max(far / 17. * HZ);
        self.enter(Act::Follow);
    }

    fn joined(&self) -> bool {
        self.act == Act::Follow && f32::from(self.age) >= self.join
    }

    /// The robe can only be caught in the air, or while it has landed open.
    pub fn catchable(&self) -> bool {
        self.act == Act::Open || self.joined() && self.aloft
    }

    fn armed(&self) -> bool {
        self.grace == 0 && (self.joined() || self.act == Act::Fly && self.pose.airborne > 0.5)
    }

    fn scout(&mut self, game: &Flight, events: Events, out: &mut Feedback) {
        if events.split {
            self.gate = None;
        }
        if events.feint
            && let (Some(at), Some(group)) = (game.feint_target(), game.feint_group())
        {
            self.gate = Some(Gate {
                at,
                group,
                from: game.pose.center(),
                passed: None,
                ready: false,
                called: false,
                hang: 0,
                beyond: false,
                moving: false,
            });
        }
        let Some(mut gate) = self.gate else { return };
        gate.hang = gate.hang.saturating_sub(1);
        if events.recall {
            gate.called = true;
            #[cfg(any(test, feature = "dev-viewer"))]
            {
                gate.hang = game.bat_delay(gate.group);
            }
            gate.ready = false;
            let robe = self.pose.center();
            let over = (robe - game.pose.center()).normalize_or_zero();
            gate.moving = game.previous.horizontal_speed() > MOVING;
            gate.beyond = (game.pose.flock[gate.group] - robe).dot(over) > CATCH;
        }
        if let Some(ticks) = &mut gate.passed {
            *ticks = ticks.saturating_add(1);
        }
        if !gate.called && gate.passed.is_none() {
            let mask = game.pose.center();
            let line = (gate.at - gate.from).with_y(0.).normalize_or_zero();
            if (mask - gate.at).dot(line) >= 0. && mask.distance(gate.at) <= WIDE {
                gate.passed = Some(0);
            }
        }
        self.gate = Some(gate);
        if !gate.called && !self.blind {
            // It comes on only if it can stay on for a moment, and goes out
            // on the first step a call would miss.
            let ready = self.close(game, gate)
                && self.foresee(game, 0)
                && (gate.ready
                    || self.act == Act::Open
                    || STEADY.iter().all(|&wait| self.foresee(game, wait)));
            out.ready = ready && !gate.ready;
            gate.ready = ready;
            self.gate = Some(gate);
        }
    }

    /// Whether trying a call out is worth the work.
    fn close(&self, game: &Flight, gate: Gate) -> bool {
        match self.act {
            Act::Follow => gate
                .passed
                .is_some_and(|t| f32::from(t) + hears(game, gate.group) >= self.lag - 2.),
            Act::Open => true,
            _ => false,
        }
    }

    // Make the call on a copy of both and watch what happens. The light is
    // on only if it catches with the hands as they are, with the stick let go
    // or pushed forward, and with the aim turning on as it does now, so
    // nothing the player is already doing spoils it.
    fn foresee(&self, game: &Flight, wait: u16) -> bool {
        let hand = self.hand.unwrap_or_else(|| {
            let v = game.pose.velocity;
            let moving = v.with_y(0.).length() > 1.;
            Release {
                movement: Vec2::Y,
                yaw: if moving {
                    (-v.x).atan2(-v.z)
                } else {
                    game.pose.yaw
                },
                ..Release::default()
            }
        });
        let ahead = Release {
            movement: Vec2::Y,
            turn: 0.,
            ..hand
        };
        if wait > 0 {
            return self.trial(game, ahead, wait);
        }
        let still = Release { turn: 0., ..hand };
        let loose = Release {
            movement: Vec2::ZERO,
            ..ahead
        };
        let apart = |a: Release, b: Release| a.movement.distance(b.movement) > 0.05;
        self.trial(game, ahead, 0)
            && self.trial(game, loose, 0)
            && (!apart(hand, ahead) || !apart(hand, loose) || self.trial(game, still, 0))
            && (hand.turn.abs() < 0.002
                || [hand.turn, -hand.turn]
                    .into_iter()
                    .all(|turn| self.trial(game, Release { turn, ..hand }, 0)))
    }

    fn trial(&self, game: &Flight, hand: Release, wait: u16) -> bool {
        let (mut game, mut robe) = (game.clone(), self.clone());
        robe.blind = true;
        for t in 1..=FORESEE + wait {
            let events = game.step(Input {
                yaw: hand.yaw + hand.turn * f32::from(t.min(30)),
                movement: hand.movement,
                coast: hand.coast,
                held: t <= wait,
                ..Input::default()
            });
            let out = robe.step(&game, events);
            if out.caught {
                return true;
            }
            if out.hit || robe.gate.is_none() || robe.act != self.act {
                return false;
            }
        }
        false
    }

    fn meet(&mut self, game: &Flight, exposed: bool, out: &mut Feedback) {
        let (before, saint) = (game.previous, game.pose);
        let (was, robe) = (self.previous.center(), self.pose.center());
        let met = |a: Vec3, b: Vec3| sweep(before.center() - a, saint.center() - b, TOUCH);
        let bitten =
            self.grace == 0 && self.bird.is_some_and(|b| b.homing && met(b.previous, b.at));
        if exposed && (bitten || self.armed() && met(was, robe)) {
            out.away = (saint.feet - self.pose.feet)
                .with_y(0.)
                .normalize_or(saint.forward());
            return self.crack(out);
        }
        let Some(gate) = self.gate.filter(|g| g.called) else {
            return;
        };
        let (a, b) = (before.flock[gate.group], saint.flock[gate.group]);
        // The robe has to have followed the Saint past the scout, so that the
        // scout overtakes it. One coming home from ahead mends nothing.
        let way = saint.center() - a;
        let ahead = was - a;
        let between = ahead.dot(way) > 0. && ahead.length_squared() < way.length_squared();
        let behind = between
            && match self.act {
                Act::Open => gate.beyond,
                _ => {
                    gate.moving
                        && gate.passed.is_some_and(|t| f32::from(t) >= self.lag)
                        && self.across(gate, saint.center())
                }
            };
        if game.homing(gate.group) && self.catchable() && behind && sweep(a - was, b - robe, CATCH)
        {
            out.caught = true;
            self.lights += 1;
            self.grace = beats(PAUSE);
            self.gate = None;
            self.bird = None;
            self.enter(Act::Caught);
        } else if saint.home[gate.group] {
            out.missed = matches!(self.act, Act::Follow | Act::Open);
            self.gate = None;
            self.fooled |= out.missed && self.lights == 1;
        }
    }

    /// Beside the line, the robe is only caught by a Saint who has turned
    /// across it. Sliding back along a wall on the far side does not count.
    fn across(&self, gate: Gate, mask: Vec3) -> bool {
        let line = (gate.at - gate.from).with_y(0.).normalize_or_zero();
        self.side()
            .is_none_or(|side| (mask - gate.at).dot(line.cross(Vec3::Y)) * side > 0.)
    }

    fn crack(&mut self, out: &mut Feedback) {
        out.hit = true;
        out.ready = false;
        self.struck = true;
        self.cracks -= 1;
        self.grace = beats(GRACE);
        self.gate = None;
        out.broken = self.cracks == 0;
        if out.broken {
            self.cracks = CRACKS;
            self.bird = None;
        }
        // Its own line carries on past a single hit, but its bird can still
        // bite as it lands. That was not earned, so it does not rest.
        if out.broken || self.act == Act::Follow {
            self.enter(Act::Recoil);
        } else if self.act == Act::Open {
            self.move_on();
        }
    }

    /// The mark nearest the robe starts its next line.
    fn cross(&mut self) {
        let here = self.pose.feet;
        self.leg = (0..MARKS.len())
            .min_by(|&a, &b| {
                here.distance_squared(MARKS[a])
                    .total_cmp(&here.distance_squared(MARKS[b]))
            })
            .unwrap_or(0);
        self.enter(Act::Cross);
    }
}

/// Ticks before a called group turns for home, without a bat's wait. The
/// robe's own bird keeps this time whatever the Saint sends.
fn turns(game: &Flight, group: usize) -> f32 {
    let species: Species = game.groups[group];
    let late = game.feel.colony.late_start[species as usize];
    f32::from(game.feel.motion.return_delays[group] + late)
}

/// Ticks before the Saint's called scout turns for home.
fn hears(game: &Flight, group: usize) -> f32 {
    #[cfg(any(test, feature = "dev-viewer"))]
    let wait = f32::from(game.bat_delay(group));
    #[cfg(not(any(test, feature = "dev-viewer")))]
    let wait = 0.;
    turns(game, group) + wait
}

#[cfg(test)]
mod tests;

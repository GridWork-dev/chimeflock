//! The last dance. Everyone the Saint helped stands around one lit ring.
//! The rules only say which act it is and for how long. Each guest reads
//! that through a [`Part`], so the whole square moves on the same beats and
//! nobody jumps when the player ends an act early.
//!
//! Every pose at the end of an act equals the pose at the start of the next
//! one. The player times Steps, Leap and Air, so a gesture has to finish
//! inside the answer or wait at its end until the flock comes home.
use super::super::{aviary, guardian, ink::Material, mesh::Mesh, opera, procession, scene, waters};
use cf_gameplay::flight::{
    RADIUS,
    journey::{
        Act, Finale, Journey, Parade, Place, Progress,
        finale::{CLOSE, DANCE_MARK, ECHO, ROUNDS, STAGE, STEPS},
    },
    wrap,
};
use glam::{Quat, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

const BEAT: f32 = ECHO / 4.;
/// Seconds into the answer at which the square's first and second soles
/// land. The arms open on the third beat and hold through the fourth.
pub(in crate::flight) const LANDINGS: [f32; 2] = [BEAT, 2. * BEAT];
/// Seconds into the close at which the two bells touch, on the second beat.
pub(in crate::flight) const BELLS_MEET: f32 = 2. * BEAT;
/// The furthest guest answers this long after the nearest.
const RIPPLE: f32 = 0.24;
/// Everyone is back on both feet this long after the flock comes home.
const SETTLE: f32 = 0.42;
/// Seconds until the last guest has walked back to the rail.
const HOMEWARD: f32 = 11.;

const ROSE: u32 = 0xff5d73;
const BLUSH: u32 = 0xffb39c;
const IVORY: u32 = 0xfff0d2;
const GOLD: u32 = 0xffc761;

fn ease(u: f32) -> f32 {
    let u = u.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

/// Nobody here is solid, so a guest slides out from under a low pass. The
/// steady sideways bias gives them one way round even in a direct hit.
fn make_room(at: Vec3, mask: Vec3) -> Vec3 {
    const ROOM: f32 = 1.8;
    let low = 1. - ease((mask.y - 2.4) / 1.4);
    let gap = (at - mask).with_y(0.);
    let near = low * ease((ROOM + 0.5 - gap.length()) / 0.9);
    if near <= 0. {
        return at;
    }
    let out = (gap + Vec3::X * at.x.signum() * 0.7).normalize_or(Vec3::X);
    at.lerp(mask.with_y(at.y) + out * ROOM.max(gap.length()), near)
}

fn heading(d: Vec3) -> f32 {
    d.x.atan2(d.z)
}

/// What one body is doing at this instant. All zero is standing at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::flight) struct Part {
    /// Left and right sole, from home to one step forward.
    pub soles: [f32; 2],
    /// Weight sinking onto the second step.
    pub dip: f32,
    /// Arms, lanterns and the paper fish.
    pub lift: f32,
    pub bow: f32,
    /// Sleeves following through at the end of a street bar.
    pub recoil: f32,
}

impl Part {
    /// Offset of the foot on this side, in the body's own frame.
    pub fn sole(&self, side: f32) -> Vec3 {
        let k = self.soles[usize::from(side > 0.)];
        vec3(0., 0.2 * (k * PI).sin(), 0.24 * k)
    }
    /// Fold something above the waist forward with the bow.
    pub fn bend(&self, v: Vec3) -> Vec3 {
        if self.bow == 0. {
            return v;
        }
        Quat::from_rotation_x(0.82 * self.bow) * v
    }
    pub fn carry(&self, waist: Vec3, point: Vec3) -> Vec3 {
        if self.bow == 0. {
            return point;
        }
        waist + self.bend(point - waist)
    }
    fn hold(joined: bool) -> Self {
        Self {
            soles: [f32::from(joined); 2],
            lift: if joined { 1. } else { WONDER },
            ..Self::default()
        }
    }
    /// Finish an earlier movement underneath a new one.
    fn over(mut self, rest: Self) -> Self {
        for (sole, rest) in self.soles.iter_mut().zip(rest.soles) {
            *sole = sole.max(rest);
        }
        self.dip = self.dip.max(rest.dip);
        self.lift = self.lift.max(rest.lift);
        self
    }
    /// One foot after the other, back to where they stood.
    fn settle(mut self, age: f32) -> Self {
        for (i, sole) in self.soles.iter_mut().enumerate() {
            *sole *= 1. - ease((age - 0.17 * i as f32) / 0.25);
        }
        self.lift *= 1. - ease(age / SETTLE);
        self
    }
}

/// Someone who is only watching still lifts a sleeve and looks up.
const WONDER: f32 = 0.42;

/// Where a guest stands and what they do there.
#[derive(Clone, Copy, Debug)]
pub(in crate::flight) struct Guest {
    pub feet: Vec3,
    pub yaw: f32,
    pub part: Part,
    /// Signed swing of the legs on the walk back to the rail.
    pub stride: f32,
    pub mask: Vec3,
    /// Their own clock, so two neighbours never breathe together.
    pub t: f32,
}

impl Guest {
    /// Lift of the head that keeps the Saint in view, from eye height.
    pub fn tilt(&self, eye: f32) -> f32 {
        let d = self.mask - (self.feet + Vec3::Y * eye);
        0.8 * d.y.atan2(d.with_y(0.).length().max(1.4)).clamp(-0.2, 1.)
    }
}

/// An onlooker from the rail or the row by the north arch.
#[derive(Clone, Copy, Debug)]
pub(in crate::flight) struct Invited {
    pub feet: Vec3,
    pub facing: Vec3,
    /// How far they have turned from the procession to the ring.
    pub turned: f32,
    pub part: Part,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// One of the four from Lantern Street.
    Child(usize),
    Tailor,
    Fish,
    Ferryman,
    Singer,
    Stagehand,
}

struct Spot {
    who: Who,
    at: Vec3,
    /// Beside the rail, clear of the Ox's lap and the lantern houses.
    rail: Vec3,
    /// The round this guest first answers.
    joins: u8,
}

const fn spot(who: Who, at: [f32; 2], rail: [f32; 2], joins: u8) -> Spot {
    Spot {
        who,
        at: vec3(at[0], 0., at[1]),
        rail: vec3(rail[0], 0., rail[1]),
        joins,
    }
}

/// A horseshoe open towards the south, where the Saint comes in. The line
/// from the ring around either flank of the Ox to the north arch stays free,
/// and so do both of its invitations.
const CAST: [Spot; 9] = [
    spot(Who::Child(0), [-4.3, -0.5], [-16.4, 1.6], 0),
    spot(Who::Child(1), [4.3, -0.5], [16.2, 1.9], 0),
    spot(Who::Child(2), [-5.6, 1.5], [-17.3, 3.2], 0),
    spot(Who::Child(3), [5.6, 1.5], [17.2, 3.3], 0),
    spot(Who::Singer, [-5.2, -6.4], [-16.6, -4.6], 1),
    spot(Who::Stagehand, [5.2, -6.4], [16.6, -4.6], 1),
    spot(Who::Tailor, [-7.1, -3.1], [-17.4, -1.2], 1),
    spot(Who::Ferryman, [8.2, -2.7], [17.3, -1.3], 1),
    spot(Who::Fish, [6.9, -3.6], [18.2, 0.4], 1),
];

/// Where the row by the north arch stands once it has come forward, behind
/// the cast and in the gaps between them as seen from the ring. The first
/// three on each side always come. The second place is beside the rail,
/// where they stay for the rest of the visit: the way back to the arch would
/// cross the Ox's lap and the lantern houses.
const SEATS: [[[f32; 2]; 2]; 8] = [
    [[8.6, -10.], [17., -12.8]],
    [[11.1, -9.1], [16.2, -9.1]],
    [[12.1, -7.2], [16., -7.2]],
    [[9.8, -10.7], [18.9, -11.2]],
    [[11.9, -5.2], [19.7, -4.7]],
    [[12.7, -3.2], [19.8, -2.6]],
    [[13., -0.4], [19.9, -0.5]],
    [[12.8, 2.7], [19.6, 3.9]],
];

fn seat(side: f32, k: usize) -> [Vec3; 2] {
    let [[x, z], [rail, along]] = SEATS[k % SEATS.len()];
    // Two mirrored rows would read as a pattern instead of a crowd.
    let stagger = if side < 0. { 0.45 } else { 0. };
    [
        vec3(side * (x - stagger), 0., z + stagger),
        vec3(side * rail, 0., along),
    ]
}

/// How many of the row on this side of the arch have come forward. Each deed
/// brings one more, first from the west and then from the east.
fn coming(p: Progress, side: f32) -> usize {
    3 + (deeds(p) + usize::from(side < 0.)) / 2
}

/// Everything the Saint chose to do along the way.
fn deeds(p: Progress) -> usize {
    let o = p.outing;
    [
        p.toy, o.curve, o.tight, o.song, o.fish, o.roof, o.weaver, o.score, o.secret, o.silk,
        o.encore,
    ]
    .into_iter()
    .filter(|&d| d)
    .count()
}

/// The dance at the instant being drawn.
#[derive(Clone, Copy, Debug)]
pub(in crate::flight) struct Dance {
    /// None once the card has closed and everyone walks back.
    finale: Option<Finale>,
    /// Seconds since the dance ended.
    after: f32,
    progress: Progress,
    steady: bool,
}

impl Dance {
    pub fn of(n: &Journey, lag: f32, steady: bool) -> Option<Self> {
        if n.progress.place != Place::Square || n.ox.is_some() {
            return None;
        }
        let finale = n.finale.map(|f| Finale {
            age: (f.age - lag).max(0.),
            clock: (f.clock - lag).max(0.),
            ..f
        });
        // A finished rematch or a return visit has no guests to walk home.
        let since = n.since_dance();
        (finale.is_some() || since.is_some()).then_some(Self {
            finale,
            after: since.map_or(0., |t| (t - lag).max(0.)),
            progress: n.progress,
            steady,
        })
    }

    /// The part of a guest who first joins in round `joins`.
    fn part(&self, joins: u8, delay: f32) -> Part {
        let Some(f) = self.finale else {
            return Part::default();
        };
        // What is left of the round before.
        let settling = |age| match f.round.checked_sub(1) {
            Some(last) => Part::hold(last >= joins).settle(age),
            None => Part::default(),
        };
        match f.act {
            Act::Waiting => Part::default(),
            Act::Steps => settling(f.age),
            Act::Echo => {
                let u = f.age - delay;
                let open = ease((u - 2.5 * BEAT) / (0.95 * BEAT));
                if f.round < joins {
                    return Part {
                        lift: WONDER * open,
                        ..Part::default()
                    };
                }
                let sink = ease((u - LANDINGS[1] + 0.04) / 0.17);
                let answer = Part {
                    soles: LANDINGS.map(|land| ease((u - land + 0.36) / 0.36)),
                    dip: sink * (1. - ease((u - 2.45 * BEAT) / 0.36)),
                    lift: open,
                    ..Part::default()
                };
                answer.over(settling(f.walked + f.age))
            }
            Act::Leap | Act::Air => Part::hold(f.round >= joins),
            Act::Close => {
                let u = f.age - delay;
                let settled = Part::hold(true).settle(f.age);
                let watch = ease((u - 5.) / 1.1) * (1. - ease((u - 7.2) / 1.3));
                Part {
                    bow: ease((u - 0.74) / 0.76) * (1. - ease((u - 3.5) / 0.95)),
                    lift: settled.lift.max(0.8 * watch),
                    ..settled
                }
            }
        }
    }

    fn delay(at: Vec3) -> f32 {
        (at.distance(DANCE_MARK.with_y(0.)) * 0.0135 - 0.04).clamp(0., RIPPLE)
    }

    /// Walk from the ring to the rail once the dance is over. Returns the
    /// ground, the heading while walking and the distance covered.
    fn walk(&self, at: Vec3, rail: Vec3) -> (Vec3, f32, f32) {
        if self.finale.is_some() {
            return (at, 0., 0.);
        }
        // Nearest the rail leaves first, so nobody walks through a neighbour.
        let far = at.distance(rail);
        let wait = 0.25 + 0.12 * (far - 8.).max(0.);
        let u = ease((self.after - wait) / (HOMEWARD - wait - 1.));
        let moving = ease(u * 14.) * ease((1. - u) * 14.);
        (at.lerp(rail, u), moving, u * far)
    }

    /// One of the forty who already stand around the square.
    pub fn onlooker(&self, index: usize, spot: Vec3, facing: Vec3, mask: Vec3) -> Invited {
        let ring = DANCE_MARK.with_y(0.);
        let turned = match self.finale {
            None => 0.65 * (1. - ease(self.after / 1.4)),
            Some(f) if f.act == Act::Close => 1. - 0.35 * ease(f.age - 8.),
            Some(_) => 1.,
        };
        let (feet, facing) = match aviary::forward(index) {
            Some((side, k)) if k < coming(self.progress, side) => {
                let [at, rail] = seat(side, k);
                let (feet, moving, _) = self.walk(at, rail);
                let inward = (ring - feet).normalize_or(facing);
                let along = (rail - at).normalize_or(facing);
                (feet, inward.lerp(along, moving).normalize_or(facing))
            }
            _ => (
                spot,
                facing
                    .lerp((ring - spot).with_y(0.).normalize_or(facing), turned)
                    .normalize_or(facing),
            ),
        };
        // Across a wide square they watch the Saint more than the paving.
        let gaze = (mask - feet).with_y(0.);
        let near = 0.45 * turned * ease((gaze.length() - 2.) / 3.);
        let facing = facing
            .lerp(gaze.normalize_or(facing), near)
            .normalize_or(facing);
        Invited {
            feet,
            facing,
            turned,
            part: self.part(1, Self::delay(feet)),
        }
    }

    fn guest(&self, s: &Spot, i: usize, mask: Vec3, t: f32) -> Guest {
        let (feet, moving, metres) = self.walk(s.at, s.rail);
        let ring = heading(DANCE_MARK - feet);
        let along = heading(s.rail - s.at);
        let yaw = ring + wrap(along - ring) * moving;
        let mut part = self.part(s.joins, Self::delay(s.at));
        let own = t + i as f32 * 1.37;
        let phase = metres * 3.1 + i as f32;
        if let Who::Child(k) = s.who {
            // While they wait, the children practise what they taught. The
            // front pair counts and the small ones come in just behind.
            let part_of = self.rehearsal();
            if part_of > 0. {
                let (street, ..) = aviary::count_in(self.clock() - 0.13 * k as f32);
                part = part.over(Part {
                    soles: street.soles.map(|s| s * part_of),
                    dip: street.dip * part_of,
                    lift: 0.45 * street.lift * part_of,
                    ..Part::default()
                });
                part.recoil = street.recoil * part_of;
            }
            // They skip back to the rail.
            let hop = phase.sin();
            part.soles[0] += moving * (0.5 + 0.5 * hop);
            part.soles[1] += moving * (0.5 - 0.5 * hop);
        }
        let feet = match s.who {
            // These two already step aside with their own feet.
            Who::Child(_) | Who::Tailor => feet,
            _ => make_room(feet, mask),
        };
        Guest {
            feet: feet + Vec3::Y * (0.03 * moving * (2. * phase).sin().abs()),
            yaw,
            part,
            stride: 0.85 * moving * phase.sin(),
            mask,
            t: own,
        }
    }

    /// Seconds since the dance ended. Zero while it lasts.
    fn after(&self) -> f32 {
        if self.finale.is_some() {
            0.
        } else {
            self.after
        }
    }

    fn clock(&self) -> f32 {
        self.finale.map_or(0., |f| f.clock)
    }

    /// How much of the children's own practice is left. It runs on the
    /// gathering's clock, so joining at any moment lets it die away.
    fn rehearsal(&self) -> f32 {
        match self.finale {
            _ if self.steady => 0.,
            Some(f) if f.act == Act::Waiting => 1.,
            Some(f) if f.act == Act::Steps && f.round == 0 => 1. - ease(f.age / 0.3),
            Some(f) if f.act == Act::Echo && f.round == 0 => 1. - ease((f.walked + f.age) / 0.3),
            _ => 0.,
        }
    }

    /// How brightly the paper on the paving burns, from dim to answered.
    fn warmth(&self) -> f32 {
        self.finale.map_or(1., |f| f.joined())
    }

    /// The Ox on its stage. None lets the procession draw its own gait.
    pub fn ox(&self, mask: Vec3) -> Option<guardian::Dancer> {
        let f = self.finale?;
        let part = self.part(0, 0.);
        let calm = if self.steady { 0.55 } else { 1. };
        // A hoof is only ever in the air on its way to a landing. Two metres
        // of leg need a high knee to read from the ring.
        let taps = part.soles.map(|k| 1.9 * (PI * k).sin() * calm);
        let d = mask - (STAGE + vec3(0., 3.1, 1.9));
        let flat = d.with_y(0.).length();
        let turn = d.x.atan2(d.z.max(1.8)).clamp(-0.6, 0.6);
        let climb = d.y.atan2(flat.max(2.)).clamp(-0.3, 0.62);
        let upright = 1. - part.bow;
        // Look down at the ring, then up with the flock. The last second of
        // the close straightens the neck for the walk.
        let watch = if f.act == Act::Close {
            1. - ease((f.age - 7.4) / 1.4)
        } else {
            1.
        };
        let arrive = ease(f.clock / 0.6);
        let (bow, meet) = if f.act == Act::Close {
            (
                part.bow,
                ease((f.age - 0.15) / (BELLS_MEET - 0.15)) * (1. - ease((f.age - 3.4) / 1.05)),
            )
        } else {
            (0., 0.)
        };
        Some(guardian::Dancer {
            taps,
            dip: part.dip * calm,
            rise: part.lift * upright,
            gaze: vec2(turn, climb) * (watch * upright * arrive),
            bow,
            meet,
        })
    }

    /// The bells' answering light, once, as their lips touch.
    fn chord(&self) -> Option<f32> {
        self.finale
            .filter(|f| f.act == Act::Close && f.age >= BELLS_MEET)
            .map(|f| f.age - BELLS_MEET)
    }
}

/// Where and how long ago the bells met, for the square's one wash of gold.
pub(in crate::flight) fn chord(n: &Journey) -> Option<(Vec3, f32)> {
    let age = Dance::of(n, 0., false)?.chord()?;
    Some((STAGE + guardian::MEETING, age))
}

/// Everything the dance adds to the square besides the forty onlookers and
/// the lantern houses.
pub(in crate::flight) fn draw(
    m: &mut Mesh,
    dance: &Dance,
    parade: Parade,
    t: f32,
    now: f32,
    quiet: bool,
    visitor: aviary::Visitor<'_>,
) {
    let previous = m.material;
    match dance.ox(visitor.mask) {
        Some(pose) => {
            m.material = Material::Bronze;
            guardian::dancing(m, parade.ox, parade.yaw, t, &pose);
        }
        None => {
            // The rules turn it towards the procession within a few frames.
            // Bring the body round over the first slow strides instead.
            let yaw = wrap(parade.yaw) * ease(dance.after / 1.9);
            super::parade(m, parade.ox, yaw, t, parade.metres, parade.speed);
        }
    }
    if dance.progress.outing.curve {
        carp(m, dance, t, visitor.mask);
    }
    m.scenery(|m| {
        ring(m, dance);
        answers(m, dance, now, quiet, visitor);
        for i in 0..LANTERNS {
            paper(m, dance, i, t, visitor.mask);
        }
    });
    for (i, s) in CAST.iter().enumerate() {
        if s.who == Who::Fish && !dance.progress.outing.fish {
            continue;
        }
        let guest = dance.guest(s, i, visitor.mask, t);
        match s.who {
            Who::Child(k) => aviary::troupe(m, k, &guest, dance.rehearsal(), visitor),
            Who::Tailor => aviary::seamstress(m, &guest, visitor),
            Who::Fish => waters::fish_flyer(m, &guest),
            Who::Ferryman => waters::boatman(m, &guest),
            Who::Singer => opera::sister(m, &guest, true),
            Who::Stagehand => opera::sister(m, &guest, false),
        }
    }
    m.material = previous;
}

/// The wind carp that learned to trust the Saint circles over the roofs. It
/// climbs with the flock and swims off to the north when the square empties.
fn carp(m: &mut Mesh, dance: &Dance, t: f32, mask: Vec3) {
    let leave = dance.after();
    if leave > 14. {
        return;
    }
    let height = (mask.y - 1.16).max(0.);
    let at = |t: f32| {
        let (s, c) = (t * 0.36).sin_cos();
        vec3(
            9.5 * s,
            8.7 + 0.5 * (t * 0.9).sin() + 0.35 * height + 0.12 * leave * leave,
            -12.5 + 5.5 * c - 0.16 * leave * leave,
        )
    };
    let forward = (at(t + 0.05) - at(t - 0.05)).normalize_or(Vec3::X);
    scene::carp(m, at(t), forward, 0.34, t);
}

/// A peony of rose paper light with the two soles printed at its heart. The
/// Ox's own circles are thin gold and jade rims, twice as wide and empty.
fn ring(m: &mut Mesh, dance: &Dance) {
    let Some(f) = dance.finale else { return };
    let fade = if f.act == Act::Close {
        1. - ease((f.age - 0.2) / 1.3)
    } else {
        1.
    };
    if fade <= 0.001 {
        return;
    }
    let beat = if dance.steady { 0. } else { f.clock };
    let center = DANCE_MARK.with_y(0.026);
    m.material = Material::Silk;
    let petals = 20;
    for i in 0..petals {
        let u = i as f32 / petals as f32;
        // Answered petals stay open. The rest breathe around the ring.
        let lit = f32::from(u < f.joined());
        let breath = 0.5 + 0.5 * (u * TAU * 2. - beat * 2.4).cos();
        let glow = (1.2 + 0.7 * breath * (1. - lit) + 0.9 * lit) * fade;
        let turn = Quat::from_rotation_y(u * TAU);
        let out = turn * Vec3::Z;
        let side = turn * Vec3::X;
        // Upright enough to be a flower, not a line, from the south arch.
        let rise = Vec3::Y * (0.36 + 0.13 * breath * (1. - lit) + 0.06 * lit) * fade;
        let long = i % 2 == 0;
        let (root, tip) = (1.44, if long { 2.12 } else { 1.9 });
        let wide = side * if long { 0.2 } else { 0.15 };
        let base = center + out * root;
        let belly = center + out * (root + 0.3) + rise * 0.55;
        let point = center + out * (root + (tip - root) * fade) + rise;
        let ink = if long { ROSE } else { BLUSH };
        m.quad(base, belly - wide, point, belly + wide, ink, glow);
        // A thin ivory rim joins the roots into one clear circle.
        let next = Quat::from_rotation_y((u + 1. / petals as f32) * TAU) * Vec3::Z;
        m.quad(
            center + out * 1.4,
            center + next * 1.4,
            center + next * 1.3,
            center + out * 1.3,
            IVORY,
            1.25 * fade,
        );
    }
    // Left, then right, at the pace the children count.
    let (street, ..) = aviary::count_in(f.clock);
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let taken = f.act != Act::Waiting && (f.act != Act::Steps || usize::from(f.steps) > i);
        let cue = if dance.steady { 0.5 } else { street.soles[i] };
        let glow = if taken { 2.2 } else { 0.5 + 1.25 * cue } * fade;
        let ink = if taken { GOLD } else { IVORY };
        let at = center + vec3(0.34 * side, 0.002, if i == 0 { -0.3 } else { 0.28 });
        sole(m, at, side, 1. + 0.12 * cue * f32::from(!taken), ink, glow);
    }
}

/// The print of one foot, pointing north to the Ox.
fn sole(m: &mut Mesh, at: Vec3, side: f32, size: f32, ink: u32, glow: f32) {
    let q = |x: f32, z: f32| at + vec3(x * side, 0., -z) * size;
    let front = [
        q(-0.13, 0.08),
        q(-0.15, 0.32),
        q(-0.03, 0.52),
        q(0.13, 0.4),
        q(0.14, 0.1),
    ];
    for pair in front.windows(2) {
        m.tri(q(0., 0.05), pair[0], pair[1], ink, glow);
    }
    m.quad(
        q(-0.1, -0.08),
        q(0., 0.),
        q(0.11, -0.08),
        q(0., -0.26),
        ink,
        glow,
    );
}

/// Each of the Saint's two footfalls opens a small flower at the sole that
/// made it. The wake already knows where that was.
fn answers(m: &mut Mesh, dance: &Dance, now: f32, quiet: bool, visitor: aviary::Visitor<'_>) {
    let Some(f) = dance.finale else { return };
    // Seconds since the second step, once it has turned the act.
    let second = match f.act {
        Act::Steps if f.steps == 1 => None,
        Act::Echo => Some(f.age),
        _ => return,
    };
    let contacts = visitor.wake.puddles(now);
    let mut landed = contacts.into_iter().filter(|c| c[3] > 0.);
    let mut mark = |c: Option<[f32; 4]>, step: u8| {
        if let Some([x, z, age, _]) = c {
            blossom(m, vec3(x, 0.03, z), age, step, quiet);
        }
    };
    match second {
        None => mark(landed.next(), 1),
        Some(age) => {
            // More footfalls can follow while the square is answering.
            let mut landed = landed.skip_while(|c| c[2] < age - 0.02);
            mark(landed.next(), STEPS);
            mark(landed.next(), 1);
        }
    }
}

fn blossom(m: &mut Mesh, at: Vec3, age: f32, step: u8, quiet: bool) {
    let life = age / 0.58;
    if !(0. ..1.).contains(&life) {
        return;
    }
    let (ink, count) = if step == STEPS { (GOLD, 10) } else { (ROSE, 7) };
    // Without particles the flower opens at once and simply goes out.
    let open = if quiet { 0.8 } else { 1. - (1. - life).powi(3) };
    let fade = 1. - ease((life - 0.35) / 0.65);
    let reach = 0.3 + (0.62 + 0.24 * f32::from(step)) * open;
    m.material = Material::Silk;
    for i in 0..count {
        let turn = Quat::from_rotation_y(TAU * (i as f32 + 0.5 * f32::from(step)) / count as f32);
        let q = |x: f32, y: f32, z: f32| at + turn * vec3(x, y, z);
        let lift = 0.26 * (PI * life.sqrt()).sin() * f32::from(!quiet);
        let wide = 0.14 * fade;
        m.quad(
            q(0., 0., reach * 0.45),
            q(-wide, lift * 0.4, reach * 0.78),
            q(0., lift, reach),
            q(wide, lift * 0.4, reach * 0.78),
            if i % 2 == 0 { ink } else { IVORY },
            2.1 * fade,
        );
    }
}

const LANTERNS: usize = 12;

/// Paper lanterns mark the horseshoe on the wet stones. They take light as
/// the square joins, leave the paving on the second answer, wait overhead
/// for the flock and climb out over the roofs after the bow. Returns the
/// middle of the paper, its size and how brightly it burns.
fn afloat(dance: &Dance, i: usize, t: f32, mask: Vec3) -> (Vec3, f32, f32) {
    let side = if i.is_multiple_of(2) { -1. } else { 1. };
    let row = (i / 2) as f32;
    let seed = i as f32 * 2.39;
    let angle = 0.6 + 0.235 * row;
    let ring = DANCE_MARK.with_y(0.);
    let out = vec3(side * angle.sin(), 0., -angle.cos());
    let home = ring + out * (4. + 0.3 * (row % 2.));
    // How far off the paving, and seconds since the bow let them go.
    let (hover, climb) = match dance.finale {
        None => (1., CLOSE - 0.4 + dance.after),
        Some(f) => match f.act {
            Act::Echo if f.round + 1 == ROUNDS => {
                let from = LANDINGS[1] + 0.035 * row;
                (ease((f.age - from) / (ECHO - LANDINGS[1] - 0.22)), 0.)
            }
            Act::Leap | Act::Air if f.round + 1 == ROUNDS => (1., 0.),
            Act::Close => (1., (f.age - 0.4).max(0.)),
            _ => (0., 0.),
        },
    };
    // Lit from the Ox outward as more of the square joins in.
    let flame = 0.42 + 0.68 * ease(dance.warmth() * 8. - row);
    let sway = vec3((t * 0.7 + seed).sin(), 0., (t * 0.53 + seed).cos()) * 0.22 * hover;
    // The whole ring of paper leans after the Saint and rises around them,
    // but never strays far from the square's own middle.
    let height = (mask.y - 1.16).max(0.);
    let follow = hover * (1. - ease(climb / 2.6));
    let across = (mask - ring).with_y(0.) * ease(height / 3.5);
    let lean = across * (0.8 * follow * 11. / (11. + across.length()));
    let aloft = 2.5 + 0.75 * (0.5 + 0.5 * seed.sin()) + 0.1 * (t * 1.1 + seed).sin();
    // After the bow they climb slowly to the north, into the part of the sky
    // the chase camera sees over the Ox.
    let over = 1. - (-climb * 0.2).exp();
    let drift = vec3(
        side * (1.1 + 1.5 * row) + 1.3 * (seed * 1.3).sin(),
        0.,
        -18. + 2.2 * row,
    ) * over;
    let sky = (5.2 + 2.3 * (seed * 1.7).cos()) * over + 0.27 * climb;
    let mut at = home + sway + lean + drift;
    at.y = 0.27 + (aloft - 0.27) * hover + 0.62 * height * follow + sky;
    // The paper gives way to the mask instead of crossing in front of it.
    let away = at - mask;
    let gap = away.length();
    let clear = 1.25 + RADIUS;
    if gap < clear {
        at += away.with_y(0.).normalize_or(out) * (clear - gap);
    }
    // Burn down to a spark high over the roofs after everyone has gone.
    let left = 1. - ease((dance.after() - 5.) / 6.);
    (at, (0.4 + 0.1 * hover + 0.26 * over) * left, flame)
}

fn paper(m: &mut Mesh, dance: &Dance, i: usize, t: f32, mask: Vec3) {
    let (at, size, flame) = afloat(dance, i, t, mask);
    if size > 0.01 {
        procession::paper(m, at, size, t + i as f32 * 2.39, 4, flame);
    }
}

#[cfg(test)]
mod tests;

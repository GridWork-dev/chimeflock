//! The robe flies behind the Saint, and behind a chase camera as well. While
//! it does, this trial's arm backs off and rises far enough to hold the
//! scout's light, the robe and the Saint together. The heading, the aim and
//! the campaign's camera are untouched.
use super::super::camera::View;
use cf_gameplay::flight::{
    Court, DT, Flight, HALF_DEPTH, HALF_WIDTH, Solid,
    rival::{Act, Rival},
};
use glam::{Vec3, vec3};

/// Spring rate of the whole move, critically damped.
const RATE: f32 = 6.;
/// Lanterns hang from the rails this far into the court.
const RAIL: f32 = 2.6;
/// Room round the eye, a little more than its near plane needs.
const SKIN: f32 = 0.2;
/// Looking steeply up or down it goes no lower and no higher than this,
/// unless the view it was given does.
const LOW: f32 = 0.7;
const HIGH: f32 = 13.;
/// The least it backs off level for every metre along the sight line.
const STEEP: f32 = 0.4;
/// Metres it stays behind the Saint if the given view does.
const BEHIND: f32 = 3.6;
/// The middle of the open court south of the bridge.
const CENTRE: Vec3 = vec3(0., 0., 14.);

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Lens {
    /// Metres to the side, up and back, on the last two steps.
    shift: [Vec3; 2],
    speed: Vec3,
    /// How much of the move had room at the last look, and how much is used.
    /// A corner that crosses the arm for a moment never cuts the picture.
    free: f32,
    open: f32,
    /// Length of the arm it was given, and its level direction.
    arm: f32,
    out: Vec3,
    /// How far behind the Saint the robe was on the last step.
    far: f32,
}

impl Lens {
    pub(super) fn step(&mut self, game: &Flight, rival: &Rival) {
        let saint = game.pose;
        let travel = saint.velocity.with_y(0.).normalize_or(saint.forward());
        let right = travel.cross(Vec3::Y);
        // Lean over the open court, never over the stalls behind a wall.
        let lean = 1_f32.copysign((CENTRE - saint.feet).dot(right));
        // From here the robe stands clear of the lower edge of the frame. The
        // Saint leaves it at full speed, so the spring aims ahead of the gap.
        let far = (rival.pose.feet - saint.feet).dot(self.out);
        let opens = ((far - self.far) / DT).clamp(0., 20.) * 2. / RATE;
        self.far = far;
        let margin = if rival.side().is_some() { 11. } else { 8.8 };
        let back = (far + opens + margin - self.arm).clamp(4., 20.);
        // It rises only as it backs off. Straight above, it would look over
        // the robe's head.
        let rise = (self.shift[1].z / 14.).clamp(0.2, 1.);
        let goal = match rival.act {
            // Across the robe's line the light falls off to one side. Lean
            // that way and look down on all three.
            Act::Follow if rival.side().is_some() => {
                let light = rival
                    .gate
                    .filter(|g| !g.called)
                    .map_or(Vec3::ZERO, |g| g.at - saint.feet);
                vec3((light.dot(right) * 0.5).clamp(-6., 6.), 6.5 * rise, back)
            }
            Act::Follow => vec3(2.8 * lean, 3.6 * rise, back),
            // Stay with the robe while its light comes on.
            Act::Caught | Act::Recoil => vec3(1.8 * lean, 3.6 * rise, back),
            // The robe may still have to walk up from behind. Keep it in view
            // and lean out of its way.
            Act::Wait if far > 0.5 => {
                let robe = (rival.pose.feet - saint.feet).dot(Vec3::Y.cross(self.out));
                vec3(-2.4_f32.copysign(robe), 3.6 * rise, back.clamp(2.2, 11.))
            }
            Act::Wait => vec3(1.4 * lean, 0.4, 2.2),
            Act::Meet | Act::Bow | Act::Done => vec3(2.4, 0.2, 0.6),
            _ => vec3(1.6 * lean, 3., 2.4),
        };
        self.shift[0] = self.shift[1];
        let pull = (goal - self.shift[1]) * (RATE * RATE) - self.speed * (2. * RATE);
        self.speed += pull * DT;
        self.shift[1] += self.speed * DT;
        self.open += (self.free - self.open) * (1. - (-RATE * DT).exp());
    }

    /// Pull the given view back along its own sight line. It keeps looking at
    /// the Saint from wherever there is room. `heading` is the level way the
    /// player looks.
    pub(super) fn view(
        &mut self,
        v: View,
        mask: Vec3,
        heading: Vec3,
        court: &Court,
        fraction: f32,
    ) -> View {
        let shift = self.shift[0].lerp(self.shift[1], fraction.clamp(0., 1.));
        let out = (v.eye - v.aim).normalize_or(Vec3::Z);
        self.arm = (v.eye - mask).dot(out).max(1.);
        self.out = -heading;
        // Against a wall the given view can hang overhead or lean the wrong
        // way. This one always backs off behind the way the player looks.
        let lean = (STEEP - out.dot(self.out)).max(0.);
        let back = (out + self.out * lean).normalize();
        let side = Vec3::Y.cross(self.out) * shift.x;
        let mut eye = v.eye + back * shift.z + side + Vec3::Y * shift.y;
        // Keep off the rails, but never at the price of the far side of the
        // Saint, who can stand right against a wall.
        let most = vec3(HALF_WIDTH - RAIL, HIGH.max(v.eye.y), HALF_DEPTH - RAIL);
        eye = eye.clamp((-most).with_y(LOW.min(v.eye.y)), most);
        let behind = |p: Vec3| (p - mask).dot(self.out);
        let short = behind(v.eye).min(BEHIND) - behind(eye);
        // Eased in, so the picture never changes its way in one step.
        eye += self.out * (short + short.hypot(0.8)) * 0.5;
        // The eye it starts from is already clear of the bridge and steps,
        // so a tight corner falls back toward that one.
        self.free = court.camera_limit(v.eye, eye, SKIN);
        // It may pass behind a post on its way there, but not through it.
        let at = v.eye.lerp(eye, self.open);
        if !clear(court, at) {
            self.open = self.open.min(self.free);
        }
        let [given, own] = [out, back].map(|way| v.eye - way * self.arm);
        View {
            eye: v.eye.lerp(eye, self.open),
            aim: given.lerp(own + side * 0.35, self.open),
            ..v
        }
    }
}

/// Room for an eye here, inside the walls, over the floor and in no solid.
fn clear(court: &Court, p: Vec3) -> bool {
    let inside = p.x.abs() < HALF_WIDTH - SKIN && p.z.abs() < HALF_DEPTH - SKIN;
    let within =
        |s: &Solid| (p - s.min + SKIN).min_element() > 0. && (s.max - p + SKIN).min_element() > 0.;
    inside && p.y > SKIN && !court.solids.iter().any(within)
}

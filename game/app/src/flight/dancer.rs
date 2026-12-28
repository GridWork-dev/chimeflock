use cf_gameplay::flight::Species;
use std::f32::consts::{PI, TAU};

use cf_gameplay::flight::{Impulse, journey::Outfit};
use glam::{Quat, Vec3};

use super::{ink::Material, mesh::Mesh};

mod finery;
mod mantle;

#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    pub revised: bool,
    pub robe: f32,
    pub plumes: f32,
    pub thread: f32,
    pub arc: f32,
}
impl Default for Cut {
    fn default() -> Self {
        super::study::Tuning::default().cut(false)
    }
}
#[cfg(test)]
mod fitting;
mod gait;
#[cfg(test)]
mod mechanics;
mod plumage;
mod portrait;
mod response;
#[cfg(feature = "dev-viewer")]
mod robe;
mod sash;
#[cfg(test)]
mod steps;
mod wardrobe;

use gait::Gait;
pub(super) use gait::{Stance, footfall};
pub(super) use response::Response;
#[cfg(feature = "dev-viewer")]
pub(super) use robe::draw_robe;

pub(super) fn portrait(m: &mut Mesh, p: &Pose) {
    portrait::draw(m, p);
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    pub stance: Stance,
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub bank: f32,
    pub stride: f32,
    pub speed: f32,
    pub airborne: f32,
    pub scatter: f32,
    pub landing: f32,
    pub time: f32,
    pub home: usize,
    pub bow: f32,
    pub response: Response,
    pub groups: [Species; 3],
    pub bats: [bool; 3],
    pub settled: [bool; 3],
    pub swapped: f32,
}

// Palette: ink-black indigo plumage, antique-to-luminous gold embroidery,
// vivid vermilion silk, glazed ivory porcelain.
const INK_DEEP: u32 = 0x0D111E;
const INK_MID: u32 = 0x161D33;
const INK_INDIGO: u32 = 0x222F50;
const INK_SHEEN: u32 = 0x334775;

const GOLD_DARK: u32 = 0x8F6828;
const GOLD_RICH: u32 = 0xD6A13E;
const GOLD_BRIGHT: u32 = 0xF5CB6B;
const GOLD_GLOW: u32 = 0xFFE9A6;

const VERMILION_DEEP: u32 = 0x941915;
const VERMILION: u32 = 0xCF291E;
const VERMILION_BRIGHT: u32 = 0xEF4531;

const IVORY_SHADE: u32 = 0xDAD0BC;
const IVORY_MAIN: u32 = 0xF5EEE1;
const IVORY_BRIGHT: u32 = 0xFFFBF2;

const EYE_VOID: u32 = 0x090A10;
const COLLAR_DIM: u32 = 0x38435E;

#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    rot: Quat,
    scale: f32,
}

impl Frame {
    fn new(origin: Vec3, rot: Quat) -> Self {
        Self {
            origin,
            rot,
            scale: 1.,
        }
    }

    fn point(self, local: Vec3) -> Vec3 {
        self.origin + self.rot * (local * self.scale)
    }

    fn dir(self, local: Vec3) -> Vec3 {
        self.rot * local
    }

    fn child(self, local_offset: Vec3, local_rot: Quat) -> Self {
        Self {
            origin: self.point(local_offset),
            rot: self.rot * local_rot,
            scale: self.scale,
        }
    }
}

#[derive(Clone, Copy)]
struct Motion {
    cut: Cut,
    outfit: Outfit,
    pitch: f32,
    bank: f32,
    stride: f32,
    speed: f32,
    airborne: f32,
    flight: f32,
    scatter: f32,
    landing: f32,
    hem: f32,
    time: f32,
    home: usize,
    bow: f32,
    response: Response,
    palms: f32,
    groups: [Species; 3],
    bats: [bool; 3],
    settled: [bool; 3],
    petals: [f32; 3],
    swapped: f32,
    gait: Gait,
    windup: f32,
    stroke: Option<(Impulse, f32)>,
    air_speed: f32,
    stream: f32,
    ground: f32,
    scatter_t: f32,
    dive: f32,
    climb: f32,
}

#[derive(Clone, Copy)]
struct Rig {
    yaw_frame: Frame,
    pelvis: Frame,
    chest: Frame,
    mantle: Frame,
    mask: Frame,
    legs: [Leg; 2],
    arms: [Arm; 2],
}

#[derive(Clone, Copy)]
struct Leg {
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
    pitch: f32,
    yaw: f32,
    push: f32,
}

#[derive(Clone, Copy)]
struct Arm {
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
}

#[cfg(test)]
fn draw(m: &mut Mesh, p: &Pose) {
    draw_prepared(m, p, 0., None);
}

#[cfg(test)]
pub(super) fn draw_prepared(
    m: &mut Mesh,
    p: &Pose,
    wind: f32,
    pulse: Option<(Impulse, f32)>,
) -> Vec3 {
    draw_outfit(m, p, wind, pulse, Outfit::default(), Cut::default())
}

// All fittings use the same bones and the same fold. Return the rendered
// mask center so the chasing flock can clear it even above the flight hull.
pub(super) fn draw_outfit(
    m: &mut Mesh,
    p: &Pose,
    wind: f32,
    stroke: Option<(Impulse, f32)>,
    outfit: Outfit,
    cut: Cut,
) -> Vec3 {
    let mot = &Motion {
        cut,
        outfit,
        ..Motion::prepared(p, wind, stroke)
    };
    let rig = build_rig(p, mot);
    if rig.pelvis.scale > 0.001 {
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            draw_leg(m, &rig, mot, rig.legs[i]);
            draw_arm_and_sleeve(m, &rig, mot, rig.arms[i], side);
        }
        draw_torso_and_obi(m, &rig, mot);
        draw_layered_skirt(m, &rig, mot);
    }
    draw_cloak(m, &rig, mot);
    draw_collar(m, &rig, mot);
    draw_mask_and_headdress(m, &rig, mot);
    finery::temples(m, rig.mask, mot);
    rig.mask.origin
}

impl Motion {
    fn prepared(p: &Pose, wind: f32, pulse: Option<(Impulse, f32)>) -> Self {
        let mut motion = Self::from_pose(p);
        motion.windup = finite(wind).clamp(0., 1.) * (1. - motion.scatter_t);
        motion.stroke = pulse;
        motion
    }

    fn from_pose(p: &Pose) -> Self {
        let (pace, phase) = p.stance.depart(p);
        let pitch = finite(p.pitch).clamp(-1.42, 1.42);
        let bank = finite(p.bank).clamp(-1.42, 1.42);
        let speed = finite(pace).clamp(0., 30.);
        let scatter = finite(p.scatter).clamp(0., 1.);
        // Gameplay already eases the split. Move the mask and limbs together
        // through the middle, leaving room to plant the boot and hide the cuffs.
        let fold = (scatter - 0.10) / 0.85;
        // Round just the ends. This matches the still body and the fully
        // open mantle in both position and speed, including on the return.
        let scatter_t = if fold < 0.5 {
            soft_ramp(fold, 0.056)
        } else {
            1. - soft_ramp(1. - fold, 0.056)
        };
        let airborne = finite(p.airborne).clamp(0., 1.);
        // A dive can touch down in one tick while the mantle is still open.
        // The feet reach for the floor on time. The cloth keeps its pitch
        // and bank until the wings have folded.
        let flight = airborne.max(scatter);
        let bow = finite(p.bow).clamp(0., 1.) * (1. - airborne) * (1. - scatter);
        Self {
            cut: Cut::default(),
            outfit: Outfit::default(),
            pitch,
            bank,
            speed,
            airborne,
            flight,
            scatter,
            stride: finite(phase),
            landing: finite(p.landing).clamp(0., 1.),
            hem: finite(p.stance.hem(p)).clamp(0., 1.),
            time: finite(p.time),
            home: p.home.min(3),
            bow,
            response: p.response,
            palms: smoothstep(0., 0.75, bow),
            groups: p.groups,
            bats: p.bats,
            settled: p.settled,
            petals: p.stance.petals(p),
            swapped: finite(p.swapped).clamp(0., 1.),
            gait: Gait::new(speed),
            windup: 0.,
            stroke: None,
            air_speed: (speed / 21.).min(1.),
            stream: p.stance.stream(p),
            ground: (1. - airborne) * (1. - scatter),
            scatter_t,
            dive: (-pitch * flight).clamp(0., 1.),
            climb: (pitch * flight).clamp(0., 1.),
        }
    }

    // Stagger the middle of each quill's arc without squeezing the whole
    // motion into the last few ticks. Leads below a quarter in magnitude
    // keep this curve monotonic with shared endpoints at 0 and 1.
    fn opening(self, lead: f32) -> f32 {
        self.scatter + lead * 4. * self.scatter * (1. - self.scatter)
    }

    // The pulse is timed by the actual thrust, so a blocked or buffered
    // press cannot animate a second beat. The tip follows the shoulder
    // and the rear edge catches the air last.
    fn downstroke(self, u: f32, v: f32) -> f32 {
        let (time, weight) = match self.stroke {
            Some((i @ Impulse::Beat, age)) => (i.progress(age), 1.),
            Some((i @ Impulse::Launch(charge), age)) => (i.progress(age), 0.68 + 0.32 * charge),
            _ => return 0.,
        };
        let t = time - 0.06 * u - 0.095 * v;
        let lift = smoothstep(0., 0.14, t);
        let drive = smoothstep(0.14, 0.44, t);
        let recovery = 1. - smoothstep(0.44, 0.84, t);
        weight * lift * (0.21 - 0.56 * drive) * recovery
    }

    // Blend waves with fixed clocks. Multiplying elapsed time by a changing
    // speed makes the fabric jump phase on every acceleration.
    fn wind(self, phase: f32) -> f32 {
        lerp(
            (self.time * 3.9 - phase).sin(),
            (self.time * 8.8 - phase).sin(),
            self.air_speed,
        )
    }
}

fn build_rig(p: &Pose, mot: &Motion) -> Rig {
    let yaw = Quat::from_rotation_y(finite(p.yaw));
    let yaw_frame = Frame::new(p.feet, yaw);
    let phase = mot.stride - mot.gait.midstance();
    let breath = (mot.time * 2.1).sin() * (1. - mot.gait.moving);
    let walk = mot.gait.walk() * mot.ground;
    let run = mot.gait.run * mot.ground;
    let load = mot.landing * (1. - mot.scatter_t);
    let ready = mot.windup;
    let split = 4. * mot.scatter * (1. - mot.scatter);
    // Vault over a nearly straight supporting leg when walking. At a
    // sprint the knee compresses over that foot before pushing off.
    let bob = (0.015 * walk - 0.036 * run) * (2. * phase).cos();
    let sway = (0.039 * walk + 0.034 * run) * phase.cos();
    let Response {
        turn,
        recoil,
        check,
        ..
    } = mot.response;
    // At rest the left foot already leads. Load it on the draw, then
    // unwind from the waist. At speed the active foot picks up the load.
    let brace = ready * (1. - 0.72 * mot.gait.moving);
    let plant = phase.cos() * (load + ready * mot.gait.moving);
    // Carry the outside hip into the exit while the heel is still down.
    // The mask looks ahead and the heavier mantle follows behind.
    let pivot = p.stance.pivot(mot.time) * mot.ground * (1. - mot.bow);
    let hip_turn =
        0.16 * (mot.stride + 0.68).cos() * run + 0.13 * mot.stride.cos() * walk + 0.135 * turn
            - 0.11 * brace
            + 0.39 * pivot;
    let lean = -0.145 * run - 0.038 * walk - 0.18 * load - 0.14 * ready
        + mot.pitch * mot.flight * 0.52
        - 0.065 * turn.abs()
        - 0.084 * check
        + 0.16 * recoil;
    // The hands and chin lead the waist. Counterbalance at the hips so
    // the mask travels forward without either foot sliding on the paving.
    let bow = mot.bow;
    let hinge = -0.70 * bow;
    let mut hip = yaw_frame.child(
        Vec3::new(
            sway - mot.bank * 0.038 + 0.035 * turn - 0.041 * brace + 0.032 * plant,
            0.94 - 0.054 * run - 0.032 * walk + bob + breath * 0.008 - 0.16 * load
                + 0.033 * mot.airborne
                - 0.043 * bow
                - 0.123 * ready
                - 0.02 * turn.abs()
                - 0.096 * check
                - 0.035 * recoil,
            -0.02 * run + load * 0.05 + 0.055 * bow + 0.024 * recoil + 0.044 * ready,
        ),
        quat_yxz(
            hip_turn,
            lean - 0.15 * bow,
            mot.bank * (0.36 + mot.airborne * 0.34) + 0.062 * walk * phase.cos() + 0.054 * plant,
        ),
    );
    // Keep the feet on the animation's contact points. In a fast bank the
    // outer hip lifts just enough to straighten the leg. Soften that last
    // centimetre at the hip before solving both knees from the same root.
    let ankles = [-1., 1.].map(|side| {
        let phase = mot.stride + if side < 0. { PI } else { 0. };
        let (mut ankle, mut pitch) = compute_foot_target(&yaw_frame, &hip, mot, side, phase);
        let yaw = p.stance.hold(p, mot, side, &mut ankle, &mut pitch);
        (ankle, pitch, yaw)
    });
    let thigh = |hip: Frame, side: f32| hip.point(Vec3::new(side * 0.105, -0.02, 0.));
    let mut yield_by = 0f32;
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let span = thigh(hip, side) - ankles[i].0;
        let height = (0.902 * 0.902 - span.with_y(0.).length_squared())
            .max(0.)
            .sqrt();
        yield_by = yield_by.max(soft_ramp(span.y - height, 0.016));
    }
    hip.origin.y -= yield_by;
    let torso = hip.child(
        Vec3::new(0., 0.44 + 0.325 * (hinge.cos() - 1.), 0.325 * hinge.sin()),
        quat_yxz(
            -0.31 * (mot.stride + 0.44).cos() * run
                - 0.25 * (mot.stride + 0.08).cos() * walk
                - 0.16 * mot.bank
                + 0.13 * turn
                + 0.32 * brace
                - 0.18 * pivot,
            -0.091 * run - 0.085 * load + 0.018 * breath + 0.17 * mot.climb - 0.19 * mot.dive
                + hinge,
            mot.bank * 0.26 - (0.041 * run + 0.091 * walk) * phase.cos() + 0.087 * brace
                - 0.13 * plant,
        ),
    );

    // The head leads. Counter-rotation through the hips and shoulders keeps
    // the porcelain poised while the running stride and cloth pass beneath it.
    // Let the chin lift relative to the diving wings. It keeps the nape
    // visible above the collar from the chase angle.
    let tilt = mot.pitch * (0.45 + 0.55 * mot.flight) + 0.37 * mot.dive
        - 0.16 * mot.climb
        - 0.036 * run
        - 0.085 * load
        + 0.094 * ready
        - bow * (1.14 - 0.13 * bow);
    let curious = (mot.time * 1.07).sin() * (1. - mot.gait.moving) * mot.ground * (1. - bow);
    // The eyes lead each transfer of weight. The heavier shoulder cloth
    // takes a fraction of a stride to catch up. Both motions fade into
    // flight without depending on the render frame rate.
    let poise = 1. - bow.max(load).max(ready);
    let glance = (0.035 * walk + 0.022 * run) * (phase + 0.46).sin() * poise;
    let nod = (0.009 * walk - 0.029 * run) * (2. * phase - 0.46).cos() * poise;
    let head = yaw
        * quat_yxz(
            (0.11 + 0.13 * mot.flight) * mot.bank + 0.095 * curious - 0.22 * turn
                + glance
                + 0.41 * pivot,
            tilt + 0.018 * breath + 0.04 * split + 0.18 * recoil + nod - 0.095 * check,
            mot.bank * (0.29 + 0.28 * mot.flight) + 0.055 * curious - 0.45 * glance,
        );
    let gathered = torso.point(Vec3::new(0., 0.065, -0.01)) + head * Vec3::new(0., 0.155, -0.02);
    let hover = (mot.time * 2.7).sin() * 0.019 * (1. - mot.air_speed * 0.65);
    let flying = p.feet
        + Vec3::Y * (1.02 + hover)
        + yaw_frame.dir(Vec3::new(0.065 * turn, -0.046 * recoil, 0.11 * recoil));
    let mask = Frame {
        origin: gathered.lerp(flying, mot.scatter_t),
        rot: head,
        scale: 1. + mot.scatter_t * 0.18,
    };

    // All shrinking bones, seams, boots and cuffs share one moving pivot.
    // Leaving the bones full length would drop detached limbs below the mask.
    let size = 1. - mot.scatter_t;
    let fold = |v: Vec3| mask.origin + (v - gathered) * size;
    let frame = |f: Frame| Frame {
        origin: fold(f.origin),
        rot: f.rot,
        scale: size,
    };
    let pelvis = frame(hip);
    let chest = frame(torso);
    let mantle = Frame::new(
        chest
            .point(Vec3::new(0., 0.04, 0.058))
            .lerp(mask.point(Vec3::new(0., -0.145, 0.048)), mot.scatter_t),
        yaw * quat_yxz(
            -0.09 * run * (phase + 0.3).cos()
                - 0.082 * walk * (mot.stride - 0.36).cos()
                - mot.bank * 0.24
                - 0.14 * turn
                + 0.13 * brace
                - 0.29 * pivot,
            lean * 0.33 + mot.pitch * mot.scatter_t * 0.67 - 0.57 * bow,
            mot.bank * (0.45 + 0.37 * mot.flight) + 0.076 * brace
                - 0.08 * plant
                - (0.046 * walk + 0.068 * run) * (phase - 0.49).sin() * poise,
        ),
    );

    let legs = std::array::from_fn(|i| {
        let side = [-1., 1.][i];
        let (ankle, pitch, yaw) = ankles[i];
        let root = thigh(hip, side);
        let pole = hip.dir(Vec3::new(side * 0.14, -0.1, -1.)) + yaw_frame.dir(Vec3::NEG_Z) * 0.55;
        let knee = solve_two_bone_ik(root, ankle, 0.458, 0.452, pole);
        let push = ((knee - root).dot(hip.dir(Vec3::NEG_Z)) / 0.38).clamp(-1., 1.);
        Leg {
            hip: fold(root),
            knee: fold(knee),
            ankle: fold(ankle),
            pitch,
            yaw,
            push,
        }
    });

    let arms = [-1., 1.].map(|side| {
        let shoulder = torso.point(Vec3::new(side * 0.215, -0.015, 0.01));
        let phase = mot.stride + if side > 0. { PI } else { 0. };
        let (elbow, wrist) = compute_arm_joints(&torso, shoulder, mot, side, phase);
        Arm {
            shoulder: fold(shoulder),
            elbow: fold(elbow),
            wrist: fold(wrist),
        }
    });

    Rig {
        yaw_frame,
        pelvis,
        chest,
        mantle,
        mask,
        legs,
        arms,
    }
}

fn compute_foot_target(
    yaw_frame: &Frame,
    pelvis: &Frame,
    mot: &Motion,
    side: f32,
    phase: f32,
) -> (Vec3, f32) {
    let phase = phase.rem_euclid(TAU);
    let (local, boot) = mot.gait.foot(side, phase);

    // The same leg that was about to strike leads the leap and reaches for
    // the first landing step. A dive pulls both ankles into the train.
    let lead = 0.5 + 0.5 * phase.cos();
    let tuck = pelvis.point(Vec3::new(
        side * (0.115 + 0.018 * lead),
        -0.73 + 0.18 * lead - 0.08 * mot.dive,
        0.34 - 0.54 * lead * (1. - mot.dive),
    ));
    let weight = smoothstep(0.24, 1., mot.airborne) * (1. - mot.landing);
    let ankle = yaw_frame.point(local).lerp(tuck, weight);
    (ankle, lerp(boot, -0.65, weight))
}

fn compute_arm_joints(
    chest: &Frame,
    shoulder: Vec3,
    mot: &Motion,
    side: f32,
    phase: f32,
) -> (Vec3, Vec3) {
    let run = mot.gait.run;
    let swing = (phase + 0.40).cos();
    let breath = (mot.time * 2.1 + side * 0.4).sin();

    // Upper arm + forearm lengths: 0.29m + 0.27m.
    // Grounded idle: poised ceremonial stance, slightly lifted elbows.
    let idle_elbow = Vec3::new(side * 0.11, -0.24, 0.05 + breath * 0.01);
    let idle_wrist = Vec3::new(side * 0.18, -0.45, -0.05 + breath * 0.015);

    // Let the hand lag the elbow at walking pace. Its lowest point
    // coincides with weight transfer over the opposite leg.
    let walk = (phase - 0.12).cos();
    let walk_elbow = Vec3::new(side * 0.092, -0.252, 0.069 - 0.084 * walk);
    let walk_wrist = Vec3::new(
        side * (0.135 - 0.028 * walk),
        -0.486 + 0.046 * walk * walk,
        -0.037 - 0.168 * (phase - 0.36).cos(),
    );

    // Grounded sprint: athletic bent-arm pumping cycle.
    let run_elbow = Vec3::new(
        side * (0.12 - swing * 0.02),
        -0.23 + swing.abs() * 0.04,
        -swing * 0.19 + 0.06,
    );
    let run_wrist = Vec3::new(
        side * (0.09 - swing * 0.04),
        -0.19 + swing * 0.11,
        -swing * 0.26 - 0.16,
    );

    let mut elbow_local = idle_elbow
        .lerp(walk_elbow, mot.gait.moving)
        .lerp(run_elbow, run);
    let mut wrist_local = idle_wrist
        .lerp(walk_wrist, mot.gait.moving)
        .lerp(run_wrist, run);

    // Hands open low to balance the first step, sweep out for the
    // climb and fold along the wrist of the wing on a dive.
    let low = mot.landing * (1. - mot.airborne);
    let step = (phase - mot.gait.midstance()).cos() * mot.gait.moving;
    elbow_local = elbow_local.lerp(
        Vec3::new(side * 0.22, -0.15 + 0.05 * step, 0.06 - 0.08 * step),
        low,
    );
    wrist_local = wrist_local.lerp(
        Vec3::new(side * 0.40, -0.27 + 0.125 * step, -0.05 - 0.17 * step),
        low,
    );
    // Open the elbows first, as if making room for the folded wings.
    // The wrist follows, drawn back into the same sweep as the quills.
    elbow_local = elbow_local.lerp(
        Vec3::new(side * 0.24, -0.11 + 0.06 * side, 0.055 - 0.081 * side),
        smoothstep(0., 0.88, mot.windup),
    );
    wrist_local = wrist_local.lerp(
        Vec3::new(side * 0.46, -0.155 + 0.103 * side, 0.128 - 0.14 * side),
        smoothstep(0.06, 1., mot.windup),
    );

    let dive = smoothstep(0., 0.65, mot.dive);
    let elbow = Vec3::new(side * 0.26, -0.06, 0.14).lerp(Vec3::new(side * 0.17, -0.14, 0.22), dive);
    let wrist = Vec3::new(side * 0.48, -0.09, 0.30).lerp(Vec3::new(side * 0.24, -0.28, 0.44), dive);
    if mot.cut.revised {
        // Counterbalance the forward knee and catch the weight out wide.
        // The second beat at the cuff follows the shoulder into the fold.
        let catch = mot.landing * (1. - mot.windup);
        let drive = mot.gait.run * swing;
        elbow_local += Vec3::new(
            side * (0.066 * catch + 0.023 * drive.abs()),
            0.057 * catch,
            -0.035 * drive,
        );
        wrist_local += Vec3::new(
            side * (0.113 * catch + 0.035 * mot.hem),
            0.077 * catch + 0.041 * drive,
            0.090 * catch - 0.057 * drive,
        );
    }
    // Release the folded pose while the arm is still short. Waiting for
    // full reach makes the wrist whip forward on the last landing tick.
    let close = mot.scatter_t.powi(2);
    elbow_local = elbow_local
        .lerp(elbow, mot.airborne)
        .lerp(Vec3::new(side * 0.20, -0.04, 0.22), close);
    wrist_local = wrist_local
        .lerp(wrist, mot.airborne)
        .lerp(Vec3::new(side * 0.34, -0.06, 0.42), close);

    // Clear the elbow on the way from a pumping wrist to a spread wing.
    wrist_local.x += side * 0.36 * mot.airborne * (1. - mot.airborne);
    mot.response.arm(side, &mut elbow_local, &mut wrist_local);
    let elbow_dir = safe_norm(chest.dir(elbow_local), Vec3::new(side, -1.0, 0.0));
    let elbow = shoulder + elbow_dir * 0.29;
    let forearm_dir = safe_norm(
        chest.dir(wrist_local - elbow_local),
        Vec3::new(side * 0.3, -0.8, -0.5),
    );
    let wrist = elbow + forearm_dir * 0.27;
    if mot.palms == 0. {
        return (elbow, wrist);
    }

    // The palms meet at the heart before the bow reaches its lowest point.
    // Solve from the moving target so the wrists stay together on the rise.
    let salute = chest.point(Vec3::new(side * 0.032, -0.12, -0.29));
    let wrist = wrist.lerp(salute, mot.palms);
    let outward = chest.dir(Vec3::new(side * 0.62, -0.83, 0.04));
    let pole = elbow_dir.lerp(outward, mot.palms);
    let elbow = solve_two_bone_ik(shoulder, wrist, 0.29, 0.27, pole);
    (elbow, wrist)
}

fn solve_two_bone_ik(root: Vec3, target: Vec3, len_a: f32, len_b: f32, pole_dir: Vec3) -> Vec3 {
    let to_target = target - root;
    let dist_raw = to_target.length();
    let max_reach = (len_a + len_b) * 0.996;
    let min_reach = (len_a - len_b).abs() + 0.02;
    let dist = dist_raw.clamp(min_reach, max_reach);

    let axis = if dist_raw > 1e-5 {
        to_target / dist_raw
    } else {
        Vec3::new(0.0, -1.0, 0.0)
    };

    let cos_angle =
        ((len_a * len_a + dist * dist - len_b * len_b) / (2.0 * len_a * dist)).clamp(-1.0, 1.0);
    let sin_angle = (1.0 - cos_angle * cos_angle).max(0.0).sqrt();

    let bend_raw = pole_dir - axis * pole_dir.dot(axis);
    let bend = safe_norm(bend_raw, Vec3::NEG_Z);

    root + axis * (len_a * cos_angle) + bend * (len_a * sin_angle)
}

fn draw_torso_and_obi(m: &mut Mesh, rig: &Rig, mot: &Motion) {
    let p = rig.pelvis;
    let c = rig.chest;
    let dye = mot.dye();

    // Sculpted hourglass torso loft: pelvis -> narrow waist -> ribcage -> broad shoulders -> neck base.
    let rings: [[Vec3; 8]; 5] = [
        ring_8(&p, Vec3::new(0.0, -0.02, 0.0), 0.150, 0.105, 0.0),
        ring_8(&p, Vec3::new(0.0, 0.16, 0.0), 0.118, 0.088, 0.0),
        ring_8(&c, Vec3::new(0.0, -0.14, 0.0), 0.158, 0.112, 0.0),
        ring_8(&c, Vec3::new(0.0, 0.0, 0.0), 0.212, 0.118, 0.0),
        ring_8(&c, Vec3::new(0.0, 0.08, 0.0), 0.082, 0.075, 0.0),
    ];

    emit_ring_strip(m, &rings[0], &rings[1], INK_DEEP, 0.0);
    emit_ring_strip(m, &rings[1], &rings[2], dye.shade, 0.0);
    emit_ring_strip(m, &rings[2], &rings[3], dye.main, 0.02);
    emit_ring_strip(m, &rings[3], &rings[4], dye.shade, 0.0);
    emit_ring_cap_top(
        m,
        &rings[4],
        c.point(Vec3::new(0.0, 0.09, 0.0)),
        INK_DEEP,
        0.0,
    );
    emit_ring_cap_bottom(
        m,
        &rings[0],
        p.point(Vec3::new(0.0, -0.05, 0.0)),
        INK_DEEP,
        0.0,
    );

    // Crossed ceremonial gold lapel trim (front V) and embroidered spine stripe (back).
    for side in [-1.0_f32, 1.0_f32] {
        // Front crossed lapel gold piping.
        let top_a = c.point(Vec3::new(side * 0.085, 0.055, -0.082));
        let top_b = c.point(Vec3::new(side * 0.108, 0.048, -0.090));
        let mid_a = c.point(Vec3::new(side * 0.020, -0.13, -0.116));
        let mid_b = c.point(Vec3::new(side * 0.044, -0.13, -0.120));
        let bot_a = p.point(Vec3::new(-side * 0.025, 0.17, -0.094));
        let bot_b = p.point(Vec3::new(-side * 0.002, 0.17, -0.097));
        if side > 0.0 {
            m.quad(top_a, mid_a, mid_b, top_b, GOLD_BRIGHT, 0.38);
            m.quad(mid_a, bot_a, bot_b, mid_b, GOLD_RICH, 0.30);
        } else {
            m.quad(top_b, mid_b, mid_a, top_a, GOLD_BRIGHT, 0.38);
            m.quad(mid_b, bot_b, bot_a, mid_a, GOLD_RICH, 0.30);
        }
    }

    // Back embroidered golden spine strip (prominent focal seam from behind).
    let sp0_l = c.point(Vec3::new(-0.018, 0.04, 0.098));
    let sp0_r = c.point(Vec3::new(0.018, 0.04, 0.098));
    let sp1_l = c.point(Vec3::new(-0.016, -0.13, 0.118));
    let sp1_r = c.point(Vec3::new(0.016, -0.13, 0.118));
    let sp2_l = p.point(Vec3::new(-0.015, 0.17, 0.095));
    let sp2_r = p.point(Vec3::new(0.015, 0.17, 0.095));
    m.quad(sp0_r, sp1_r, sp1_l, sp0_l, GOLD_BRIGHT, 0.42);
    m.quad(sp1_r, sp2_r, sp2_l, sp1_l, GOLD_RICH, 0.32);

    // Rich vermilion silk Obi sash with upper & lower gold trim bands around the waist.
    let obi_bot = ring_8(&p, Vec3::new(0.0, 0.09, 0.0), 0.138, 0.104, 0.0);
    let obi_mid = ring_8(&p, Vec3::new(0.0, 0.16, 0.0), 0.132, 0.100, 0.0);
    let obi_top = ring_8(&p, Vec3::new(0.0, 0.22, 0.0), 0.136, 0.103, 0.0);
    emit_ring_strip(m, &obi_bot, &obi_mid, VERMILION_DEEP, 0.12);
    emit_ring_strip(m, &obi_mid, &obi_top, VERMILION, 0.24);

    let trim_b0 = ring_8(&p, Vec3::new(0.0, 0.082, 0.0), 0.143, 0.108, 0.0);
    let trim_b1 = ring_8(&p, Vec3::new(0.0, 0.098, 0.0), 0.142, 0.107, 0.0);
    let trim_t0 = ring_8(&p, Vec3::new(0.0, 0.214, 0.0), 0.141, 0.107, 0.0);
    let trim_t1 = ring_8(&p, Vec3::new(0.0, 0.230, 0.0), 0.142, 0.108, 0.0);
    emit_ring_strip(m, &trim_b0, &trim_b1, GOLD_RICH, 0.32);
    emit_ring_strip(m, &trim_t0, &trim_t1, GOLD_BRIGHT, 0.40);
    sash::knot(m, p, mot);

    // Sculpted ceremonial back obi knot & butterfly wings (crisp detail from behind).
    let knot_pos = p.point(Vec3::new(0.0, 0.16, 0.118));
    let flutter = mot.wind(0.5) * 0.012;
    for side in [-1.0_f32, 1.0_f32] {
        let root_u = p.point(Vec3::new(side * 0.015, 0.195, 0.112));
        let root_d = p.point(Vec3::new(side * 0.015, 0.125, 0.112));
        let wing_u = p.point(Vec3::new(
            side * 0.135,
            0.225 + flutter,
            0.165 + mot.gait.run * 0.025,
        ));
        let wing_d = p.point(Vec3::new(
            side * 0.125,
            0.110 - flutter,
            0.158 + mot.gait.run * 0.025,
        ));
        let ridge = p.point(Vec3::new(side * 0.075, 0.168, 0.175));
        if side > 0.0 {
            m.tri(root_u, ridge, wing_u, VERMILION_BRIGHT, 0.30);
            m.tri(root_u, root_d, ridge, VERMILION, 0.22);
            m.tri(root_d, wing_d, ridge, VERMILION_DEEP, 0.14);
            m.tri(ridge, wing_d, wing_u, VERMILION, 0.24);
        } else {
            m.tri(root_u, wing_u, ridge, VERMILION_BRIGHT, 0.30);
            m.tri(root_u, ridge, root_d, VERMILION, 0.22);
            m.tri(root_d, ridge, wing_d, VERMILION_DEEP, 0.14);
            m.tri(ridge, wing_u, wing_d, VERMILION, 0.24);
        }
    }

    // Gold central obi clasp jewel.
    let cl_t = knot_pos + p.scale * p.dir(Vec3::new(0.0, 0.042, 0.022));
    let cl_b = knot_pos + p.scale * p.dir(Vec3::new(0.0, -0.042, 0.022));
    let cl_l = knot_pos + p.scale * p.dir(Vec3::new(-0.036, 0.0, 0.022));
    let cl_r = knot_pos + p.scale * p.dir(Vec3::new(0.036, 0.0, 0.022));
    let cl_tip = knot_pos + p.scale * p.dir(Vec3::new(0.0, 0.0, 0.048));
    m.tri(cl_t, cl_l, cl_tip, GOLD_BRIGHT, 0.55);
    m.tri(cl_l, cl_b, cl_tip, GOLD_RICH, 0.40);
    m.tri(cl_b, cl_r, cl_tip, GOLD_RICH, 0.40);
    m.tri(cl_r, cl_t, cl_tip, GOLD_BRIGHT, 0.55);
}

fn draw_layered_skirt(m: &mut Mesh, rig: &Rig, mot: &Motion) {
    let p = rig.pelvis;
    let dye = mot.dye();

    // Subtle inner dark indigo under-skirt with gold hem for clean 360 volume.
    let inner_top = ring_8(&p, Vec3::new(0.0, 0.08, 0.0), 0.136, 0.104, 0.0);
    let inner_trail_z = 0.14 * mot.gait.run + 0.26 * mot.airborne;
    let inner_flare = 1.0 + mot.landing * 0.28 + mot.scatter * 0.25;
    let inner_mid = ring_8(
        &p,
        Vec3::new(-mot.bank * 0.05, -0.18, inner_trail_z * 0.45),
        0.215 * inner_flare,
        0.175 * inner_flare,
        0.0,
    );
    let inner_bot = ring_8(
        &p,
        Vec3::new(
            -mot.bank * 0.12,
            -0.40 + 0.126 * mot.gait.run,
            inner_trail_z,
        ),
        0.265 * inner_flare,
        0.220 * inner_flare,
        0.0,
    );
    emit_ring_strip(m, &inner_bot, &inner_mid, INK_DEEP, 0.0);
    emit_ring_strip(m, &inner_mid, &inner_top, dye.shade, 0.0);

    // The longest two tails overlap at rest. A walking knee parts the
    // pair so both ankles stay visible from the chase camera.
    // Angles: 0 = front (-Z), PI = back (+Z), positive = right (+X).
    // (angle_rad, length, base_half_w, mid_half_w, color_main, color_edge)
    let panels: [(f32, f32, f32, f32, u32, u32); 9] = [
        (0.0, 0.56, 0.080, 0.095, dye.shade, dye.main),
        (-0.82, 0.62, 0.072, 0.095, dye.shade, INK_DEEP),
        (0.82, 0.62, 0.072, 0.095, dye.shade, INK_DEEP),
        (-1.62, 0.68, 0.075, 0.105, dye.main, dye.shade),
        (1.62, 0.68, 0.075, 0.105, dye.main, dye.shade),
        (-2.45, 0.84, 0.088, 0.128, dye.main, dye.sheen),
        (2.45, 0.84, 0.088, 0.128, dye.main, dye.sheen),
        (-2.93, 0.90, 0.073, 0.108, dye.shade, dye.sheen),
        (2.93, 0.90, 0.073, 0.108, dye.shade, dye.sheen),
    ];

    let slip = (mot.speed / 12.0).clamp(0.0, 1.35);
    let peel = smoothstep(0.06, 0.80, mot.scatter);
    let striding = mot.gait.moving * mot.ground;

    for (idx, &(ang, base_len, base_hw, mid_hw, col_main, col_sheen)) in panels.iter().enumerate() {
        let sin_a = ang.sin();
        let cos_a = ang.cos();
        // Outward radial vector in pelvis local frame (0 => -Z front, PI => +Z back).
        let rad = Vec3::new(sin_a, 0.0, -cos_a);
        let tan = Vec3::new(cos_a, 0.0, sin_a);

        // Dynamic thigh push so striding knees part the front/side panels cleanly.
        let leg_push = if sin_a < -0.15 {
            (rig.legs[0].push * cos_a.max(0.0) * 0.22).max(0.0)
                + (-rig.legs[0].push * (-cos_a).max(0.0) * 0.18).max(0.0)
        } else if sin_a > 0.15 {
            (rig.legs[1].push * cos_a.max(0.0) * 0.22).max(0.0)
                + (-rig.legs[1].push * (-cos_a).max(0.0) * 0.18).max(0.0)
        } else {
            (rig.legs[0].push.max(rig.legs[1].push).max(0.0)) * 0.20
        };

        let rear = (-cos_a).max(0.);
        let is_rear = rear > 0.15;
        let len = base_len * (1.0 + rear * slip * 0.06);
        let anchor_local = Vec3::new(sin_a * 0.135, 0.09, -cos_a * 0.102);
        let phase_off = idx as f32 * 0.85;

        const SEGS: usize = 5;
        let mut left_pts = [Vec3::ZERO; SEGS + 1];
        let mut mid_pts = [Vec3::ZERO; SEGS + 1];
        let mut right_pts = [Vec3::ZERO; SEGS + 1];

        for i in 0..=SEGS {
            let t = i as f32 / SEGS as f32;
            let t2 = t * t;

            // Radial flare + landing bloom + scatter peel outward.
            let flare = 0.08 * t
                + 0.18 * t2
                + leg_push * t
                + mot.landing * 0.19 * t2
                + peel * (0.24 * t + 0.26 * t2);

            // Backward trail from speed & airborne motion.
            let back_sweep =
                t2 * (0.28 * slip + 0.42 * mot.airborne + 0.16 * mot.dive) * (0.55 + 0.45 * rear);
            // The top follows the sash. A delayed wave reaches the ankle
            // as the trailing foot comes forward under the hem.
            let sweep = (mot.stride - t * 1.4).cos() * sin_a.signum();
            // At speed the fabric pulls taut from the sash, clearing the
            // heel even at the top of its arc.
            let part = lerp(t2, t, mot.gait.run) * striding * rear;
            // The approaching ankle parts the matching rear panel a little
            // before the cuff crosses the supporting leg in the chase view.
            let rising = (0.5 - 0.5 * sweep) * mot.gait.walk();
            let fan = sin_a.signum()
                * part
                * (0.24 + 0.12 * mot.gait.run + 0.038 * sweep + 0.089 * rising);
            // Upward lift during dive or high-speed rear stream.
            let lift = t2
                * (0.28 * mot.dive
                    + 0.18 * slip * rear
                    + 0.22 * peel
                    + 0.16 * mot.landing
                    + 0.21 * mot.windup)
                + part * (0.18 + 0.115 * mot.gait.run + 0.045 * sweep + 0.09 * rising);
            // Lateral arc from turning bank + cloth flutter.
            let bank_arc = mot.bank * t2 * 0.36;
            let wave = mot.wind(t * 4.2 - phase_off) * (0.015 + 0.042 * slip) * t2;

            let mut local_pos = anchor_local
                + rad * flare
                + Vec3::new(
                    bank_arc + tan.x * wave + fan,
                    -len * t + lift,
                    back_sweep + tan.z * wave,
                );

            if mot.cut.revised {
                // The silk lining lags the weighted outer panels by half a step.
                let bias = sin_a * sin_a;
                let drag = (mot.stride - 2.3 * t).sin() * sin_a * striding;
                let spring = mot.hem - 0.45 * mot.landing;
                local_pos += t2
                    * (rad * (0.052 * bias + mot.cut.robe * (0.065 * spring + 0.046 * drag))
                        + Vec3::new(
                            0.,
                            0.04 * bias + mot.cut.robe * (0.065 * spring - 0.027 * drag),
                            0.069 * rear + mot.cut.robe * (0.085 * slip + 0.055 * drag),
                        ));
            }

            // Feather-tail width profile: widens gracefully then tapers to a sharp plume point.
            let width_profile = if t < 0.72 {
                lerp(base_hw, mid_hw, smoothstep(0.0, 0.72, t))
            } else {
                lerp(mid_hw, 0.012, smoothstep(0.72, 1.0, t))
            };

            let camber = 0.020 * (1.0 - 0.5 * t);
            let spine_world = p.point(local_pos + rad * camber);
            let tan_world = p.dir(tan) * p.scale;

            mid_pts[i] = spine_world;
            left_pts[i] = p.point(local_pos) - tan_world * width_profile;
            right_pts[i] = p.point(local_pos) + tan_world * width_profile;
        }

        if mot.cut.revised {
            mantle::lap(
                m,
                &mid_pts,
                &left_pts,
                &right_pts,
                p.dir(rad) * p.scale,
                mot,
                idx,
            );
        }
        for i in 0..SEGS {
            let (col_l, col_r, glow) = if i == SEGS - 2 {
                (col_sheen, col_main, 0.06)
            } else {
                (col_main, col_sheen, 0.02)
            };

            // Outward normal faces along +rad (away from body center):
            // tan = (cos_a, 0, sin_a), down = -Y => (+tan) x (down) = +rad.
            m.quad(
                left_pts[i],
                mid_pts[i],
                mid_pts[i + 1],
                left_pts[i + 1],
                col_l,
                glow,
            );
            m.quad(
                mid_pts[i],
                right_pts[i],
                right_pts[i + 1],
                mid_pts[i + 1],
                col_r,
                glow,
            );

            // Taper the gilt down each seam, leaving blue silk between the
            // tips. Broad gold panels would hide the ankle trim.
            if i == SEGS - 1 {
                let offset = p.dir(rad) * (0.004 * p.scale);
                let mut mark = |a: Vec3, b: Vec3| {
                    let outside = a.lerp(b, 0.21) + offset;
                    let inner = mid_pts[i].lerp(mid_pts[i + 1], 0.62) + offset;
                    let edge = b + offset;
                    m.tri(outside, inner, edge, GOLD_RICH, 0.32);
                    m.tri(inner, mid_pts[i + 1] + offset, edge, GOLD_BRIGHT, 0.51);
                };
                mark(left_pts[i], left_pts[i + 1]);
                mark(right_pts[i], right_pts[i + 1]);
            }
            if is_rear && (i == 1 || i == 3) {
                let off = p.dir(rad) * (0.005 * p.scale);
                let g_top = mid_pts[i] + off;
                let g_bot = mid_pts[i + 1] + off;
                let g_l = mid_pts[i].lerp(left_pts[i], 0.34) + off;
                let g_r = mid_pts[i].lerp(right_pts[i], 0.34) + off;
                m.tri(g_l, g_top, g_bot, GOLD_BRIGHT, 0.44);
                m.tri(g_top, g_r, g_bot, GOLD_RICH, 0.36);
            }
        }
    }
}

fn draw_leg(m: &mut Mesh, rig: &Rig, mot: &Motion, leg: Leg) {
    let Leg {
        hip,
        knee,
        ankle,
        pitch: foot_pitch,
        ..
    } = leg;
    let sc = rig.pelvis.scale;
    let lateral = rig.yaw_frame.dir(Vec3::X);

    // Sculpted thigh (6-sided tapered anatomical loft).
    emit_limb_segment(
        m,
        hip,
        knee,
        0.078 * sc,
        0.056 * sc,
        0.082 * sc,
        0.058 * sc,
        lateral,
        INK_DEEP,
        0.0,
    );

    // Sculpted calf / shin-wrap.
    emit_limb_segment(
        m,
        knee,
        ankle,
        0.055 * sc,
        0.036 * sc,
        0.058 * sc,
        0.040 * sc,
        lateral,
        INK_MID,
        0.0,
    );

    // Gold embroidered ankle cuff ring.
    let shin_dir = safe_norm(ankle - knee, Vec3::new(0.0, -1.0, 0.0));
    let cuff_a = ankle - shin_dir * (0.055 * sc);
    let cuff_b = ankle - shin_dir * (0.012 * sc);
    emit_limb_segment(
        m,
        ankle - shin_dir * (0.166 * sc),
        cuff_a,
        0.049 * sc,
        0.043 * sc,
        0.052 * sc,
        0.046 * sc,
        lateral,
        VERMILION_DEEP,
        0.26,
    );
    emit_limb_segment(
        m,
        cuff_a,
        cuff_b,
        0.044 * sc,
        0.042 * sc,
        0.046 * sc,
        0.044 * sc,
        lateral,
        GOLD_RICH,
        0.30,
    );

    // A flat sole leaves three millimetres of clearance above the paving.
    let boot_rot =
        rig.yaw_frame.rot * quat_yxz(leg.yaw, foot_pitch, mot.bank * 0.25 * mot.airborne);
    let bf = Frame {
        origin: ankle,
        rot: boot_rot,
        scale: sc,
    };

    // Keep a real heel under the planted boot. From behind the gilt edge
    // stays wide enough to read on the way up and back down to the stone.
    let [heel_l, heel_r] = [-0.027, 0.027].map(|x| bf.point(Vec3::new(x, -0.082, 0.062)));
    let [welt_l, welt_r] = [-0.028, 0.028].map(|x| bf.point(Vec3::new(x, -0.063, 0.062)));
    let [back_l, back_r] = [-0.026, 0.026].map(|x| bf.point(Vec3::new(x, 0.015, 0.047)));
    let [ball_l, ball_r] = [-0.044, 0.044].map(|x| bf.point(gait::BALL.with_x(x)));
    let [lip_l, lip_r] = [-0.044, 0.044].map(|x| bf.point(Vec3::new(x, -0.063, gait::BALL.z)));
    let vamp_l = bf.point(Vec3::new(-0.038, -0.020, -0.075));
    let vamp_r = bf.point(Vec3::new(0.038, -0.020, -0.075));
    let toe_tip = bf.point(Vec3::new(0.0, -0.052, -0.175));
    let ank_l = bf.point(Vec3::new(-0.036, 0.015, -0.015));
    let ank_r = bf.point(Vec3::new(0.036, 0.015, -0.015));

    // Upper boot & sides.
    m.quad(ank_l, vamp_l, vamp_r, ank_r, INK_DEEP, 0.0);
    m.tri(vamp_l, toe_tip, vamp_r, INK_INDIGO, 0.04);
    m.quad(back_l, back_r, welt_r, welt_l, INK_INDIGO, 0.09);
    m.quad(welt_l, welt_r, heel_r, heel_l, GOLD_RICH, 0.37);
    m.quad(heel_l, heel_r, ball_r, ball_l, INK_DEEP, 0.0);
    m.tri(ball_l, ball_r, toe_tip, GOLD_DARK, 0.15);
    for (ank, vamp, lip, ball, heel, welt, back) in [
        (ank_l, vamp_l, lip_l, ball_l, heel_l, welt_l, back_l),
        (ank_r, vamp_r, lip_r, ball_r, heel_r, welt_r, back_r),
    ] {
        m.quad(ank, back, welt, lip, INK_DEEP, 0.0);
        m.tri(ank, lip, vamp, INK_DEEP, 0.0);
        m.tri(vamp, lip, toe_tip, INK_MID, 0.0);
        m.quad(welt, lip, ball, heel, GOLD_RICH, 0.37);
        m.tri(lip, ball, toe_tip, GOLD_BRIGHT, 0.45);
    }
}

fn draw_arm_and_sleeve(m: &mut Mesh, rig: &Rig, mot: &Motion, arm: Arm, side: f32) {
    let dye = mot.dye();
    let Arm {
        shoulder,
        elbow,
        wrist,
    } = arm;
    let sc = rig.chest.scale;
    let hint_up = rig.chest.dir(Vec3::Y);

    // Upper arm.
    emit_limb_segment(
        m,
        shoulder,
        elbow,
        0.054 * sc,
        0.045 * sc,
        0.056 * sc,
        0.046 * sc,
        hint_up,
        INK_MID,
        0.0,
    );

    // Forearm.
    emit_limb_segment(
        m,
        elbow,
        wrist,
        0.044 * sc,
        0.030 * sc,
        0.045 * sc,
        0.032 * sc,
        hint_up,
        INK_DEEP,
        0.0,
    );

    // Sculpted ceramic-pale dancer hand extending along forearm.
    let fore_dir = safe_norm(wrist - elbow, rig.chest.dir(Vec3::NEG_Z));
    let hand_dir = if mot.palms > 0. {
        let palm = rig.chest.dir(Vec3::new(-side * 0.208, 0.96, -0.19));
        safe_norm(fore_dir.lerp(palm, mot.palms), palm)
    } else {
        fore_dir
    };
    finery::hand(m, rig.chest, wrist, hand_dir, side, mot);
    for (start, end, radius, color, glow) in [
        (0.084, 0.025, 0.047, VERMILION, 0.28),
        (0.025, 0.005, 0.041, GOLD_BRIGHT, 0.40),
    ] {
        emit_limb_segment(
            m,
            wrist - fore_dir * (sc * start),
            wrist - fore_dir * (sc * end),
            radius * sc,
            (radius - 0.005) * sc,
            radius * sc,
            (radius - 0.005) * sc,
            hint_up,
            color,
            glow,
        );
    }

    // The flared sleeve hangs from the elbow and catches the slipstream.
    let slip = (mot.speed / 11.0).clamp(0.0, 1.3);
    let wave = mot.wind(-side * 1.3) * (0.02 + 0.03 * slip);
    let back_dir = safe_norm(
        rig.chest.dir(Vec3::new(
            side * 0.24 + mot.bank * 0.30,
            -0.88 + slip * 0.55 + mot.dive * 0.45,
            0.42 + slip * 0.85,
        )),
        Vec3::new(0.0, -1.0, 0.5),
    );
    let back_dir = if mot.bow > 0. {
        let down = rig.yaw_frame.dir(Vec3::new(side * 0.36, -1., 0.095));
        safe_norm(back_dir.lerp(down, mot.bow), Vec3::NEG_Y)
    } else {
        back_dir
    };
    let out_dir = safe_norm(rig.chest.dir(Vec3::new(side, 0.08, 0.15)), Vec3::X * side);

    let s0 = shoulder.lerp(elbow, 0.55);
    let s1 = elbow;
    let s2 = elbow.lerp(wrist, 0.55);
    let s3 = wrist;

    let d0 = s0 + back_dir * (0.12 * sc) + out_dir * (0.04 * sc);
    let d1 = s1 + back_dir * (0.28 * sc) + out_dir * ((0.08 + wave) * sc);
    let flare = mot.response.cast(side);
    let open = flare * mot.response.check;
    let d2 = s2 + back_dir * (0.35 * sc) + out_dir * ((0.10 + wave * 1.4 + 0.05 * open) * sc);
    let d3 = s3
        + back_dir * ((0.22 + flare * 0.09) * sc)
        + out_dir * ((0.06 + wave + flare * 0.095) * sc)
        - Vec3::Y * (0.16 * open * sc);

    // Indigo silk with a gilt hem and a vermilion inner cuff.
    let h1 = s1.lerp(d1, 0.72) + out_dir * (0.025 * sc);
    let h2 = s2.lerp(d2, 0.74) + out_dir * (0.028 * sc);
    let h3 = s3.lerp(d3, 0.74) + out_dir * (0.020 * sc);
    // When the low cuff fans out, turn back the lining from the wrist
    // to the elbow. This piece unfolds along the seam without an overlay.
    let lining = h3.lerp(s3, 0.78 * open);

    if side > 0.0 {
        m.quad(s0, s1, h1, d0, dye.main, 0.02);
        m.quad(s1, s2, h2, h1, dye.main, 0.02);
        m.quad(s2, s3, lining, h2, dye.shade, 0.02);
        if open > 0. {
            m.tri(lining, h3, h2, VERMILION_BRIGHT, 0.55);
        }
        // Gold embroidered lower sleeve border.
        m.tri(d0, h1, d1, GOLD_RICH, 0.34);
        m.quad(h1, h2, d2, d1, GOLD_BRIGHT, 0.40);
        m.quad(h2, h3, d3, d2, GOLD_BRIGHT, 0.42);
        // Vermilion inner flash near wrist.
        m.tri(s3, d3, h3, VERMILION, 0.25);
    } else {
        m.quad(s1, s0, d0, h1, dye.main, 0.02);
        m.quad(s2, s1, h1, h2, dye.main, 0.02);
        m.quad(s3, s2, h2, lining, dye.shade, 0.02);
        if open > 0. {
            m.tri(lining, h2, h3, VERMILION_BRIGHT, 0.55);
        }
        m.tri(h1, d0, d1, GOLD_RICH, 0.34);
        m.quad(h2, h1, d1, d2, GOLD_BRIGHT, 0.40);
        m.quad(h3, h2, d2, d3, GOLD_BRIGHT, 0.42);
        m.tri(d3, s3, h3, VERMILION, 0.25);
    }
}

// Curl tips over the paving in a low bank. Match height and slope
// where each free arc enters its final stretch above the street.
fn over_street(p: Vec3, clearance: f32, bend: f32) -> Vec3 {
    let h = (p.y - clearance) / bend;
    if h >= 1. {
        p
    } else {
        p.with_y(clearance + bend / (2. - h))
    }
}

// One surface per shoulder. u follows the leading edge to the wrist, v
// follows a feather to its tip. The lining, contour feathers and folded
// starlings use the same points so nothing slides off a turning shoulder.
struct Wing<'a> {
    frame: Frame,
    side: f32,
    mot: &'a Motion,
}

impl Wing<'_> {
    fn clasp(&self) -> Vec3 {
        // Thread the long silk outside the fitted columns. Keep this
        // anchor when beetles detach so a late return can't jerk the hem.
        let anchor = if self.mot.groups[2] != Species::Starling {
            0.84
        } else if self.mot.groups[1] != Species::Starling {
            0.61
        } else {
            0.42
        };
        self.point(lerp(anchor, 0.245, self.mot.scatter_t), 0.06, 0.053)
    }

    fn point(&self, u: f32, v: f32, loft: f32) -> Vec3 {
        let m = self.mot;
        let side = self.side;
        let bend = 4. * v * (1. - v);
        let arch = 4. * u * (1. - u);
        let run = m.gait.run * m.ground;
        let walk = m.gait.walk() * m.ground;
        let sweep = 0.46 * run + 0.18 * walk + 0.29 * m.flight + 0.52 * m.windup;
        let stride = (m.stride - 1.55 * v).cos() * (run + 0.65 * walk) * side;
        let ripple = m.wind(3.4 * v + 0.95 * u + side * 0.32);
        let load = lerp(m.landing, m.hem, v * v);
        let raised = smoothstep(0.2, 0.94, m.windup) * smoothstep(0.21, 0.93, u);
        let folded = Vec3::new(
            side * (0.024 + 0.31 * u + v * (0.045 + 0.16 * u + 0.085 * arch + 0.19 * load))
                + v * v * (m.bank * 0.15 + side * (walk * 0.11 + run * 0.12) * (1. - u))
                + side * u * (0.29 + 0.08 * v) * m.windup,
            0.026 * arch - 0.073 * u * u - v * (1.01 - 0.63 * u + 0.085 * arch)
                + v * v * (0.52 * sweep + 0.2 * load + 0.028 * ripple + 0.064 * stride)
                + raised * (0.094 + 0.125 * v),
            0.073 - 0.065 * u
                + 0.11 * bend
                + loft
                + v * (0.29 + sweep + 0.065 * stride + 0.04 * ripple + 0.085 * v * m.hem),
        );

        // Bank folds the inside wrist. In a dive the wrist sweeps back,
        // while in a climb the pinions spread and the elbow carries the lift.
        let inside = (-side * m.bank).max(0.);
        let tuck = 0.49 * m.dive + 0.31 * inside;
        let beat = m.time * 7.6 - 1.7 * u - 1.85 * v;
        let flap = (beat.sin() + 0.15 * (2. * beat).sin())
            * (0.26 - 0.17 * m.air_speed)
            * (1. - 0.76 * m.dive);
        let stroke = m.downstroke(u, v);
        let wrist =
            u * (0.15 + m.climb * 0.25 - m.dive * 0.23 + side * m.bank * 0.14 + flap + stroke);
        // Bow the wrist out from under the nape. The first few centimetres
        // leave a clear space behind the three lamps, even on the upstroke.
        let throat = 1. - smoothstep(0.15, 0.57, u);
        let extended = Vec3::new(
            side * (0.078 + u * (0.88 - tuck * 0.68) + v * (0.05 + 0.29 * u - tuck * 0.33 * u))
                + m.bank * 0.14 * v * v,
            -0.04 + wrist + 0.116 * arch + 0.063 * bend + loft
                - 0.061 * throat
                - v * (0.24 - 0.08 * u + 0.09 * arch)
                + v * m.dive * (0.30 + 0.16 * arch)
                + 0.035 * ripple * v,
            0.02 + (0.28 + 0.48 * stroke) * u * u
                + u * (0.76 * tuck + 0.18 * m.air_speed)
                + v * (0.61 - 0.22 * u + 0.065 * arch),
        );
        // Opening travels from the nape over the wrist and down each quill.
        let open = m.opening(0.16 - 0.15 * u - 0.17 * v);
        // Clear the striking cuff on foot. When the body is fully split,
        // the leading edge carries the same gesture in place of the arm.
        let cast = m.response.cast(side);
        let accent = Vec3::new(
            side * (cast * (0.31 * open - 0.075) - 0.09 * m.response.recoil),
            cast * (0.04 + 0.18 * open) - 0.14 * m.response.recoil,
            -0.32 * cast * open + 0.10 * m.response.recoil,
        ) * u;
        over_street(
            self.frame.point(folded.lerp(extended, open) + accent),
            0.025 + loft,
            0.35,
        )
    }

    fn draw(&self, mesh: &mut Mesh) {
        let dye = self.mot.dye();
        // The dark lining connects the rows but leaves air between tips.
        for i in 0..10 {
            let u = i as f32 * 0.1;
            for j in 0..3 {
                let v = j as f32 * 0.22;
                mesh.quad(
                    self.point(u, v, -0.01),
                    self.point(u + 0.1, v, -0.01),
                    self.point(u + 0.1, v + 0.22, -0.01),
                    self.point(u, v + 0.22, -0.01),
                    match (j, i % 2) {
                        (0, _) => dye.shade,
                        (2, 0) => dye.main,
                        _ => INK_DEEP,
                    },
                    0.025,
                );
            }
        }
        self.plumage(mesh);
        let birds = self
            .mot
            .groups
            .iter()
            .enumerate()
            .filter(|&(i, &b)| b == Species::Starling && !self.mot.bats[i])
            .count();
        match birds {
            0 => {}
            1 => self.starling(mesh, 0.5),
            _ => {
                self.starling(mesh, 0.);
                self.starling(mesh, 1.);
            }
        }
        for group in 0..3 {
            if self.mot.settled[group] {
                #[cfg(feature = "dev-viewer")]
                if self.mot.bats[group] {
                    // Sleeping upside down, hooked by both feet to the same
                    // moving shoulder surface as the embroidered feathers.
                    let u = 0.18 + group as f32 * 0.315;
                    let at = |x: f32, v: f32, z: f32| self.point(u + x * 0.15, v + u * 0.09, z);
                    let head = at(0., 0.45, 0.112);
                    let tip = at(0., 0.02, 0.075);
                    mesh.oval(head, Vec3::splat(0.042), 6, 4, 0x43203f, 0.35);
                    for side in [-1., 1.] {
                        let wrist = at(side, 0.34, 0.093);
                        let fold = at(side * 0.12, 0.28, 0.142);
                        mesh.tri(tip, wrist, head, 0x381330, 0.31);
                        mesh.tri(tip, wrist, fold, 0x832f6d, 0.5);
                        mesh.tri(fold, wrist, head, 0x51164f, 0.46);
                        mesh.tri(tip, wrist, at(side * 0.86, 0.32, 0.112), 0xff9fb9, 0.84);
                        mesh.tri(
                            head,
                            at(side * 0.72, 0.44, 0.123),
                            at(side * 0.85, 0.59, 0.145),
                            0xc55a95,
                            0.63,
                        );
                        mesh.oval(
                            at(side * 0.32, 0.47, 0.153),
                            Vec3::splat(0.01),
                            4,
                            3,
                            0xffbf71,
                            1.36,
                        );
                    }
                    continue;
                }
                match self.mot.groups[group] {
                    Species::Starling => {}
                    Species::Beetle => self.enamel(mesh, group),
                    Species::Spider => self.lace(mesh, group),
                }
            }
        }
    }

    // The two halves of a pearl reel meet along the moving feather seam.
    fn lace(&self, mesh: &mut Mesh, group: usize) {
        let u = 0.17 + group as f32 * 0.313;
        for j in 0..3 {
            let v = 0.12 + j as f32 * 0.196;
            let p = |x: f32, y: f32| self.point(u + x * 0.11 + y * 0.024, v + y * 0.21, 0.05);
            for sign in [-1., 1.] {
                let rim = p(sign, 0.5);
                mesh.tri(p(0., 0.), rim, p(0., 1.), 0x95233e, 0.28);
                for end in [0., 1.] {
                    mesh.tri(p(0., end), rim, p(0., 0.12 + end * 0.76), 0xffcd97, 0.78);
                }
                mesh.tri(
                    p(0., 0.23),
                    p(sign * 0.44, 0.5),
                    p(0., 0.77),
                    0xfff4d9,
                    1.16,
                );
            }
        }
    }

    // One column of paired wing cases per group on each shoulder. The
    // plates use the feather field itself, including its bend and floor
    // clearance, so a gathered group never floats off the moving cloth.
    fn enamel(&self, mesh: &mut Mesh, group: usize) {
        let material = mesh.material;
        mesh.material = Material::Porcelain;
        let u = 0.17 + group as f32 * 0.313;
        for row in [1., 0.] {
            let start = 0.112 + row * 0.263 + u * 0.043;
            let length = 0.29 + u * 0.047;
            let width = 0.135 - row * 0.015;
            let beat = (1. - self.mot.swapped) - 0.31 * u - row * 0.16;
            let click = 1. - smoothstep(0., 0.34, beat.abs());
            let p = |x: f32, y: f32, depth: f32| {
                let relief = 0.063 - row * 0.022 + depth + 0.022 * y * click;
                self.point(u + x * width + y * 0.044, start + y * length, relief)
            };
            let crown = p(0., 0., 0.014);
            let neck = p(0., 0.21, 0.039);
            let keel = p(0., 0.49, 0.043);
            let end = p(0., 1., 0.006);
            let eye = p(0., 0.125, 0.052);
            for s in [-1., 1.] {
                let cheek = p(s * 0.53, 0.105, 0.014);
                let hinge = p(s * 0.72, 0.24, 0.01);
                let shoulder = p(s, 0.49, 0.);
                let toe = p(s * 0.75, 0.782, 0.007);
                let ridge = p(s * 0.49, 0.477, 0.047);
                let seam = p(s * 0.098, 0.49, 0.048);
                let shine = 0.33 + 0.72 * click;
                mesh.tri(crown, cheek, eye, INK_INDIGO, 0.11);
                mesh.tri(eye, cheek, neck, GOLD_BRIGHT, shine + 0.15);
                mesh.tri(neck, cheek, hinge, INK_MID, 0.11);
                mesh.tri(neck, hinge, ridge, 0xe1fffc, shine);
                mesh.tri(neck, seam, ridge, IVORY_BRIGHT, shine);
                mesh.tri(hinge, shoulder, ridge, 0xa7eada, shine);
                mesh.tri(shoulder, toe, ridge, 0x5ebdb6, shine);
                mesh.tri(toe, end, ridge, 0x2d858e, shine);
                mesh.tri(end, seam, ridge, 0x9be1cf, shine);
                mesh.tri(neck, seam, keel, GOLD_BRIGHT, shine + 0.11);
                mesh.tri(end, seam, keel, INK_MID, 0.12);
                // Dark lozenges pick up the spots on the garden beetle.
                let mark = p(s * 0.53, 0.52, 0.054);
                let short = p(s * 0.71, 0.52, 0.054) - mark;
                let long = p(s * 0.53, 0.618, 0.054) - mark;
                mesh.quad(
                    mark - short,
                    mark - long,
                    mark + short,
                    mark + long,
                    INK_INDIGO,
                    0.16,
                );
            }
        }
        mesh.material = material;
    }

    // The long, folded plumes on the robe are the birds that carry the
    // mask. They peel in pairs, then keep station close to its wings. The
    // three travelling groups and their return timing belong to gameplay.
    fn starling(&self, mesh: &mut Mesh, outer: f32) {
        let m = self.mot;
        let side = self.side;
        let delay = 0.13 * outer + 0.025 * (side + 1.);
        let open = m.opening(0.09 - delay);
        let peel = (PI * open).sin().max(0.);
        let flank = lerp(0.19, 0.86, outer);
        let folded = self.point(flank, 0.65, 0.029);
        let wing = self.point(flank, 0.72, 0.);
        let phase = m.time * (19. + outer * 2.) + 0.6 * side + outer * 2.1;
        let free = wing
            + self.frame.dir(Vec3::new(
                side * (0.155 - 0.065 * outer),
                -0.035 + 0.028 * (phase - 1.2).sin(),
                0.17 + 0.10 * (1. - outer),
            ));
        let lift = self.frame.dir(Vec3::new(
            side * (0.395 + 0.17 * outer),
            0.18 + 0.21 * outer,
            0.31 + 0.11 * side,
        ));
        let bird = Frame::new(
            over_street(folded.lerp(free, open) + lift * peel, 0.25, 0.35),
            self.frame.rot
                * quat_yxz(
                    -side * (0.38 * peel + 0.08 * outer),
                    (1. - open) * (1.22 - 0.4 * m.gait.run) + open * 0.11 * phase.sin(),
                    0.22 * side * peel,
                ),
        );
        let point = |x, y, z| bird.point(Vec3::new(x, y, z));
        let breast = point(0., -0.034, -0.013);
        let nape = point(0., 0.036, -0.035);
        let crown = point(0., 0.038, -0.105);
        let bill = point(0., 0.007, -0.16);
        let rump = point(0., 0., 0.098);
        let spread = smoothstep(0., 0.7, open);
        let beat = phase.sin() * spread;
        for s in [-1., 1.] {
            let side = point(s * 0.034, 0., -0.022);
            let cheek = point(s * 0.028, 0.003, -0.105);
            mesh.tri(side, nape, rump, INK_INDIGO, 0.08);
            mesh.tri(side, breast, rump, INK_DEEP, 0.02);
            mesh.tri(side, cheek, breast, INK_MID, 0.04);
            mesh.quad(side, nape, crown, cheek, INK_SHEEN, 0.11);
            mesh.tri(crown, cheek, bill, GOLD_BRIGHT, 0.45);
            mesh.tri(cheek, breast, bill, VERMILION, 0.18);
            let tail = point(0.049 * s, 0.026, 0.218 - 0.043 * open);
            let edges = [side.lerp(tail, 0.74), rump.lerp(tail, 0.74)];
            mesh.quad(side, edges[0], edges[1], rump, INK_INDIGO, 0.11);
            mesh.tri(edges[0], tail, edges[1], GOLD_RICH, 0.42);

            let elbow = point(
                s * (0.045 + 0.072 * spread),
                0.022 + 0.074 * beat,
                0.038 - 0.074 * spread,
            );
            let wrist = point(
                s * (0.055 + 0.128 * spread),
                0.018 + 0.092 * beat,
                0.098 - 0.106 * spread,
            );
            let joint = point(
                s * (0.045 + 0.086 * spread),
                0.026 + 0.061 * beat,
                0.125 - 0.06 * spread,
            );
            let edge = elbow.lerp(joint, 0.23);
            mesh.quad(nape, edge, joint, rump, INK_INDIGO, 0.09);
            mesh.tri(elbow, wrist, joint, INK_SHEEN, 0.13);
            mesh.tri(nape, elbow, edge, GOLD_RICH, 0.34);
            for k in 0..3 {
                let f = k as f32 / 3.;
                let tip = point(
                    s * (0.032 + (0.24 - f * 0.17) * spread),
                    0.03 + 0.115 * (phase - 0.58).sin() * spread,
                    0.195 + spread * (0.12 * f - 0.128),
                );
                let root = wrist.lerp(joint, f);
                let end = wrist.lerp(joint, f + 1. / 3.);
                mesh.tri(root, end, tip, INK_MID, 0.09);
                mesh.tri(
                    root,
                    tip,
                    root.lerp(end, 0.19) + bird.dir(Vec3::Y) * 0.006,
                    if k == 0 { GOLD_BRIGHT } else { INK_SHEEN },
                    0.27,
                );
            }
        }
    }
}

fn draw_cloak(mesh: &mut Mesh, rig: &Rig, mot: &Motion) {
    plumage::train(mesh, rig, mot);
    for side in [-1., 1.] {
        let wing = Wing {
            frame: rig.mantle,
            mot,
            side,
        };
        wing.draw(mesh);
        if mot.cut.revised {
            wing.epaulette(mesh);
        }

        // A braided clasp joins each shoulder to the collar. Its outer end
        // rides the upper feather as the wing opens.
        let root = wing.clasp();
        let neck = rig.mask.point(Vec3::new(side * 0.078, -0.132, 0.092));
        let roll = rig.mantle.dir(Vec3::new(0., 0.026, 0.021));
        let peak = root + roll;
        let joint = neck.lerp(root, 0.48) + rig.mantle.dir(Vec3::Z) * 0.025;
        mesh.quad(neck, joint, joint + roll, neck + roll, VERMILION_DEEP, 0.19);
        mesh.quad(joint, root, peak, joint + roll, VERMILION, 0.22);
        let ext = rig.mantle.dir(Vec3::X) * 0.034;
        mesh.quad(root - ext, peak, root + ext, root - roll, GOLD_BRIGHT, 0.48);
        silk(mesh, rig, mot, root, side, true);
        if rig.pelvis.scale > 0.001 {
            let knot = rig.pelvis.point(Vec3::new(side * 0.053, 0.15, 0.155));
            silk(mesh, rig, mot, knot, side, false);
        }
    }
}

const LAMP_ANGLES: [f32; 3] = [-0.575, 0., 0.575];

// A mend starts on the same petal that just filled. Use the complete
// shoulder and mask pose, including the draw and the landing compression.
pub(super) fn mend_seam(
    p: &Pose,
    wind: f32,
    stroke: Option<(Impulse, f32)>,
    slot: usize,
    side: f32,
) -> impl Fn(f32) -> (Vec3, Vec3) {
    let motion = Motion::prepared(p, wind, stroke);
    let mask = build_rig(p, &motion).mask;
    let lamp = lamp_center(mask, &motion, LAMP_ANGLES[slot]);
    let temple = porcelain(mask, side, 0.39, true, 0.014);
    // The ribbon curls around the nape, never across the eyes. Anchor
    // both ends and the bend in the mask's own frame even in front view.
    move |f| {
        let bend = (PI * f).sin();
        let arc = mask.dir(Vec3::new(side * 0.09, 0., 0.065));
        let at = lamp.lerp(temple, f) + arc * (mask.scale * bend);
        let width = mask.dir(Vec3::new(side, f - 0.5, 0.45 * f)) * (0.008 + 0.008 * bend);
        (at, width)
    }
}

#[cfg(test)]
pub(super) fn collar_lamp(
    p: &Pose,
    wind: f32,
    stroke: Option<(Impulse, f32)>,
    slot: usize,
) -> Vec3 {
    let motion = Motion::prepared(p, wind, stroke);
    lamp_center(build_rig(p, &motion).mask, &motion, LAMP_ANGLES[slot])
}

fn lamp_center(mask: Frame, mot: &Motion, angle: f32) -> Vec3 {
    // Raise the outer pair above the pinions as the cloak spreads.
    let r = 0.188;
    mask.point(Vec3::new(
        angle.sin() * r,
        -0.133 + (0.023 + 0.108 * mot.scatter_t) * angle.sin().abs() + 0.016 * mot.scatter_t,
        angle.cos() * r,
    ))
}

fn draw_collar(m: &mut Mesh, rig: &Rig, mot: &Motion) {
    let frame = rig.mask;
    // When the shoulders unfold, tuck the ruff back against the nape.
    // A full round collar hides the chin from beneath a low bridge.
    let sweep = mot.scatter_t;
    let ruff = |a: f32, radius: f32, y: f32| {
        let z = a.cos() * radius;
        frame.point(Vec3::new(
            a.sin() * radius * (1. - 0.11 * sweep),
            y + 0.016 * sweep,
            z * (1. - 0.58 * sweep) + 0.086 * sweep,
        ))
    };
    // The lamps sit just below the swallow's tail. The band brightens
    // only when all three groups are home.
    for i in 0..16 {
        let a = i as f32 * TAU / 16.;
        let b = (i + 1) as f32 * TAU / 16.;
        let edge = |a| ruff(a, 0.146 + 0.032 * mot.scatter_t - 0.06 * mot.dive, -0.118);
        m.quad(
            ruff(a, 0.072, -0.088),
            ruff(b, 0.072, -0.088),
            edge(b),
            edge(a),
            INK_MID,
            0.04,
        );
        let lower = |a| edge(a) - frame.dir(Vec3::Y) * 0.014;
        let gold = if mot.home == 3 { GOLD_RICH } else { GOLD_DARK };
        m.quad(edge(a), edge(b), lower(b), lower(a), gold, 0.42);
        m.quad(
            lower(a),
            lower(b),
            ruff(b, 0.093, -0.202),
            ruff(a, 0.093, -0.202),
            VERMILION_DEEP,
            0.17,
        );
        m.tri(
            ruff(a, 0.093, -0.202),
            ruff(b, 0.093, -0.202),
            ruff(0., 0., -0.227),
            INK_MID,
            0.045,
        );
    }
    for (i, a) in LAMP_ANGLES.into_iter().enumerate() {
        // A group can arrive out of order, even in a pure flock.
        let home = mot.settled[i];
        let (color, glow) = if home && mot.groups[i] == Species::Spider {
            (0xff8879, 1.34 + 0.85 * mot.swapped)
        } else if home && mot.groups[i] == Species::Beetle {
            (0x9fffe9, 1.24 + 0.94 * mot.swapped)
        } else if home {
            (GOLD_GLOW, 1.24)
        } else {
            (COLLAR_DIM, 0.03)
        };
        let center = lamp_center(frame, mot, a);
        let normal = frame.dir(Vec3::new(a.sin(), 0., a.cos())) * frame.scale;
        let rim = center - normal * 0.016;
        let open = mot.petals[i];
        let vertical = frame.dir(Vec3::Y) * frame.scale;
        let up = vertical * (0.053 + 0.008 * open);
        let down = -vertical * (0.053 + 0.021 * open);
        let east =
            frame.dir(Vec3::new(a.cos(), 0., -a.sin())) * ((0.048 - 0.007 * open) * frame.scale);
        let seat = ruff(a, 0.125, -0.12);
        // The dark bezel separates one lamp from the next. An empty
        // socket catches a steel edge. A homecoming fills it with enamel.
        let jewel = if home { center } else { rim - normal * 0.006 };
        let edge = if home { GOLD_RICH } else { INK_SHEEN };
        let lip = |v| rim + v + normal * (0.032 * open);
        let bezel = |v| rim + v * (0.81 - 0.12 * open) + normal * 0.004;
        let core = |v| rim + v * (0.62 - 0.19 * open) + normal * 0.007;
        for (u, v) in [(up, -east), (-east, down), (down, east), (east, up)] {
            m.tri(seat, lip(v), lip(u), INK_DEEP, 0.05);
            m.quad(
                lip(u),
                lip(v),
                bezel(v),
                bezel(u),
                if home { INK_DEEP } else { INK_SHEEN },
                0.1 * open,
            );
            m.quad(bezel(u), bezel(v), core(v), core(u), edge, 0.26);
            m.tri(core(u), core(v), jewel, color, glow);
        }
    }
}

// A shared curved shell for the face and nape. u measures the angle from
// the centreline to a temple, v runs from the pointed chin to the crown.
fn porcelain(mask: Frame, u: f32, v: f32, front: bool, relief: f32) -> Vec3 {
    let angle = u * PI * 0.5;
    let r = (1. - 0.97 * v * v).max(0.).sqrt();
    let width = (0.119 + 0.021 * v) * r;
    let bridge = 0.021
        * (1. - smoothstep(0., 0.24, u.abs()))
        * (1. - smoothstep(0.05, 0.51, (v + 0.12).abs()));
    let depth = if front {
        -0.128 * r - bridge - relief
    } else {
        0.116 * r + relief
    };
    mask.point(Vec3::new(
        (width + relief) * angle.sin(),
        0.147 * v,
        depth * angle.cos().max(0.),
    ))
}

fn draw_mask_and_headdress(m: &mut Mesh, rig: &Rig, mot: &Motion) {
    let mask = rig.mask;
    let face = |u, v, relief| porcelain(mask, u, v, true, relief);
    let nape = |u, v, relief| porcelain(mask, u, v, false, relief);

    for side in [-1., 1.] {
        // Tapered eye openings share the exact vertices of the surrounding
        // porcelain. The sockets and glints sit behind the cut edge.
        let angles = [0., 0.095, 0.18, 0.30, 0.43, 0.56, 0.68, 0.79, 0.90, 1.];
        let column = |u: f32| {
            let t = ((u - 0.095) / 0.585).clamp(0., 1.);
            let center = 0.045 + 0.216 * t;
            let height = 4. * t * (1. - t) * (0.18 - 0.07 * t);
            [
                -1.,
                -0.89,
                -0.68,
                -0.42,
                -0.21,
                center - height,
                center + height,
                0.48,
                0.68,
                0.85,
                0.96,
                1.,
            ]
        };
        for (i, pair) in angles.windows(2).enumerate() {
            let [a, b] = [pair[0] * side, pair[1] * side];
            let left = column(pair[0]);
            let right = column(pair[1]);
            for j in 0..left.len() - 1 {
                for front in [true, false] {
                    let socket = j == 5 && front && (1..6).contains(&i);
                    let (color, glow) = if socket {
                        (EYE_VOID, 0.)
                    } else if i >= 7 || j == 0 || j + 2 == left.len() || (!front && j < 2) {
                        (INK_DEEP, 0.02)
                    } else if i == 6 || j == 1 {
                        (IVORY_SHADE, 0.19)
                    } else if j >= 6 {
                        (IVORY_BRIGHT, 0.39)
                    } else {
                        (IVORY_MAIN, 0.27)
                    };
                    let panel = |depth| {
                        [
                            porcelain(mask, a, left[j], front, depth),
                            porcelain(mask, a, left[j + 1], front, depth),
                            porcelain(mask, b, right[j + 1], front, depth),
                            porcelain(mask, b, right[j], front, depth),
                        ]
                    };
                    let [p, q, r, s] = panel(if socket { -0.015 } else { 0. });
                    m.quad(p, q, r, s, color, glow);
                    if socket {
                        let [aa, bb, cc, dd] = panel(0.);
                        m.quad(aa, dd, s, p, INK_MID, 0.02);
                        m.quad(bb, cc, r, q, INK_DEEP, 0.);
                    }
                }
            }
            // The top and bottom use the same seam as both halves.
            for v in [-1., 1.] {
                m.quad(
                    face(a, v, 0.),
                    face(b, v, 0.),
                    nape(b, v, 0.),
                    nape(a, v, 0.),
                    INK_MID,
                    0.,
                );
            }
        }

        // The mask stays fired shut. Only the glimmer behind the cutout
        // tracks the turn and narrows when the dancer gathers for Launch.
        let iris = 0.31 * side - mot.bank * 0.054;
        let gaze = 0.125 + mot.pitch * 0.022 - mot.bank * side * 0.015;
        let w = 0.049 - 0.018 * mot.windup;
        let h = 0.077 + 0.013 * mot.windup;
        let eye = |x, y| face(iris + x * w, gaze + y * h, -0.008);
        let shine = 1.31 + 0.21 * mot.wind(1.3) + 0.62 * mot.windup;
        m.tri(eye(-1., 0.), eye(0., 1.), eye(1., 0.), GOLD_GLOW, shine);
        m.tri(
            eye(-1., 0.),
            eye(1., 0.),
            eye(0., -1.),
            GOLD_BRIGHT,
            shine * 0.78,
        );
        // Swept ink lashes, lacquered brows and a divided red tear.
        let f = |u, v| face(u * side, v, 0.005);
        m.quad(
            f(0.11, 0.104),
            f(0.32, 0.34),
            f(0.40, 0.332),
            f(0.29, 0.242),
            INK_DEEP,
            0.,
        );
        m.quad(
            f(0.30, 0.285),
            f(0.34, 0.345),
            f(0.82, 0.37),
            f(0.59, 0.251),
            INK_DEEP,
            0.,
        );
        // A single chord between the temples and bridge sinks through
        // the curved shell. Follow the arch with a shared lacquer seam.
        let brow = |t: f32| {
            let u = 0.16 + 0.47 * t;
            let arch = 1. - (2. * t - 1.).abs();
            [0.14, 0.067, 0.].map(|h| f(u, 0.308 + 0.147 * t + h * arch))
        };
        let mut strip = brow(0.);
        for i in 1..=4 {
            let [a, b, c] = strip;
            strip = brow(i as f32 * 0.25);
            let [d, e, g] = strip;
            m.quad(a, d, e, b, VERMILION, 0.22);
            m.quad(b, e, g, c, GOLD_BRIGHT, 0.4);
        }
        m.quad(
            f(0.38, -0.107),
            f(0.65, 0.043),
            f(0.57, -0.148),
            f(0.31, -0.29),
            VERMILION,
            0.21,
        );
        m.tri(
            f(0.31, -0.283),
            f(0.46, -0.217),
            f(0.29, -0.51),
            VERMILION_BRIGHT,
            0.23,
        );
        m.tri(
            f(0.71, -0.116),
            f(0.67, -0.26),
            f(0.48, -0.38),
            GOLD_RICH,
            0.25,
        );
        m.tri(
            f(0., -0.46),
            f(0.14, -0.43),
            f(0., -0.54),
            VERMILION_DEEP,
            0.08,
        );

        // Offset the two wings to distinguish the swallow on the nape
        // from the pair of eye openings on the other side.
        let b = |u, v| nape(side * u, v, 0.006);
        let sweep = -side * 0.19;
        let a = b(0.048, -0.04);
        let mid = b(0.26, 0.28 + sweep);
        let low = b(0.24, 0.026 + sweep);
        m.quad(a, b(0.06, 0.125), mid, low, VERMILION, 0.26);
        m.tri(mid, b(0.66, 0.42 + sweep), low, VERMILION_BRIGHT, 0.23);
        m.tri(
            low,
            b(0.45, 0.19 + sweep),
            b(0.28, -0.01 + sweep),
            VERMILION,
            0.2,
        );
        m.tri(
            b(0., -0.07),
            b(0.115, -0.125),
            b(0.29, -0.40),
            VERMILION_DEEP,
            0.21,
        );
        wardrobe::crown(m, mask, side, mot);
    }

    let f = |u, v| face(u, v, 0.008);
    m.tri(
        f(0., 0.78),
        f(-0.093, 0.47),
        f(0.093, 0.47),
        VERMILION,
        0.35,
    );
    m.tri(
        f(0., 0.25),
        f(0.093, 0.47),
        f(-0.093, 0.47),
        VERMILION_DEEP,
        0.26,
    );
    let b = |u, v| nape(u, v, 0.009);
    m.quad(
        b(-0.1, 0.02),
        b(0.04, 0.29),
        b(0.12, 0.03),
        b(0., -0.24),
        VERMILION,
        0.22,
    );
    m.tri(
        b(0.04, 0.28),
        b(0.205, 0.20),
        b(0.09, 0.13),
        GOLD_RICH,
        0.47,
    );
}

fn draw_crest(m: &mut Mesh, mask: Frame, side: f32) {
    let p = |x, y, z| mask.point(Vec3::new(x * side, y, z));
    // The double porcelain comb is cut away above each temple. A narrow
    // gilt underside keeps the lifted points readable edge on.
    for (base, lower, upper, tip) in [
        (
            p(0.045, 0.08, 0.055),
            p(0.124, 0.11, 0.066),
            p(0.102, 0.168, 0.064),
            p(0.161, 0.273, 0.113),
        ),
        (
            p(0.092, 0.031, 0.036),
            p(0.153, 0.068, 0.074),
            p(0.129, 0.105, 0.068),
            p(0.221, 0.182, 0.133),
        ),
    ] {
        // One shared ink binding outside both facets of the comb. Keep
        // the ivory and gilt legible against the brightest lanterns.
        let axis = safe_norm(tip - base, mask.dir(Vec3::Y));
        let across =
            safe_norm(mask.dir(Vec3::Z).cross(axis), mask.dir(Vec3::X)) * side * mask.scale;
        let end = tip + axis * (0.006 * mask.scale);
        for (edge, border) in [
            (upper, upper + across * 0.008),
            (lower, lower - across * 0.006),
        ] {
            m.tri(base, edge, border, INK_DEEP, 0.);
            m.quad(edge, tip, end, border, INK_DEEP, 0.);
        }
        let mid = lower.lerp(upper, 0.48);
        let rear = mid + mask.dir(Vec3::Z) * 0.024;
        let front = mid - mask.dir(Vec3::Z) * 0.033;
        for ridge in [rear, front] {
            m.tri(base, ridge, upper, IVORY_MAIN, 0.37);
            m.tri(ridge, upper, tip, IVORY_BRIGHT, 0.53);
            let edge = lower.lerp(ridge, 0.35);
            m.tri(ridge, edge, tip, IVORY_SHADE, 0.23);
            m.tri(lower, edge, tip, GOLD_BRIGHT, 0.45);
            m.tri(base, lower, ridge, GOLD_RICH, 0.39);
        }
    }
}

// Integrate a fixed length of cloth along the wind. The first fold follows
// the knot, the last carries the previous heading and falls under gravity.
// Transporting the width axis avoids flipping the print on vertical folds.
fn silk(mesh: &mut Mesh, rig: &Rig, m: &Motion, root: Vec3, side: f32, long: bool) {
    let flight = m.scatter_t;
    let taut = lerp(
        m.stream,
        1.,
        smoothstep(0., 13., 2.8 * flight + 10. * m.windup),
    );
    let scale = if long { 1. } else { rig.pelvis.scale };
    let length = scale
        * if long {
            1.39 + 0.72 * taut + 0.21 * flight
        } else {
            0.81 + 0.25 * taut
        };
    let count = if long { 16 } else { 8 };
    let phase = side * 0.97 + if long { 0. } else { 2.4 };
    let width = scale * if long { 0.078 } else { 0.038 };
    let mut point = root;
    let mut axis = rig.mantle.dir(Vec3::X);
    let mut last = [point; 3];
    let mut strand: Option<sash::Braid> = None;
    let floor = 0.105 + rig.yaw_frame.origin.y * m.ground;
    for i in 0..=count {
        let t = i as f32 / count as f32;
        let wave = m.wind(6.9 * t + phase);
        let ripple = (m.time * 10.4 - t * 11.4 + 1.7 * phase).sin();
        let curl = smoothstep(0., 0.52, t);
        // The outside braid catches more air in a bank. Let the inside
        // trail take the tight curl while the outer one clears the lamps.
        let tension = flight * smoothstep(0., 0.48, side * m.bank);
        let wind = rig.yaw_frame.rot
            * quat_yxz(
                -m.bank * (0.12 + 0.76 * t) * (1. - 0.72 * tension),
                m.pitch * m.flight * (0.89 - 0.36 * t),
                m.bank * (0.72 - 0.52 * t),
            );
        let step = m.gait.moving * m.ground;
        let trailing = side * (m.stride - 1.93 * t).cos() * step;
        let outward = if long { 0.73 } else { 0.32 + 0.41 * step };
        let cross = side
            * (outward * (1. - t).powi(3) + 0.22 * (t * 5.).cos() + 0.39 * m.dive * (1. - 0.5 * t))
            + wave * (0.12 + 0.21 * taut)
            + 0.13 * ripple * curl
            + side
                * step
                * if long {
                    0.061 * trailing
                } else {
                    0.24 + 0.036 * trailing
                };
        let weight = if long && m.outfit.sash == 1 {
            0.11 * t * t
        } else {
            0.
        };
        let fall = (1. - taut) * (0.64 + 0.92 * t) + 0.14 * taut + weight;
        let flutter = 0.078 * wave
            + (0.09 + 0.18 * taut) * ripple * curl
            + step * curl * (0.085 + 0.111 * trailing)
            + 0.36 * flight * curl * m.downstroke(0.82, t);
        let local = Vec3::new(
            cross,
            flutter + 0.19 * (1. - t) - 0.17 * flight + (0.13 - t * 0.3) * m.landing,
            0.51 + taut * 0.63,
        );
        let mut tangent = wind * local - Vec3::Y * fall;
        if tangent.y < 0. {
            tangent.y *= smoothstep(floor, floor + 0.36, point.y);
        }
        tangent = safe_norm(tangent, rig.yaw_frame.dir(Vec3::Z));
        if i > 0 {
            point += tangent * (length / count as f32);
        }
        axis = safe_norm(axis - tangent * axis.dot(tangent), wind * Vec3::X);
        let roll = side * 0.24 + t * (wave * 0.66 + m.bank * 0.31) + 0.16 * ripple;
        let right = Quat::from_axis_angle(tangent, roll) * axis;
        let normal = right.cross(tangent);
        let w = width * (0.62 + 0.38 * (t * PI).sin() - 0.15 * t);
        let next = [
            point - right * w,
            point + normal * (0.23 * w),
            point + right * w,
        ];
        if long && i == count && matches!(m.outfit.sash, 1 | 2) {
            let pull = if m.outfit.sash == 1 { 0.43 } else { 0.17 };
            let lean = side * m.bank * 0.19 + wave * 0.094;
            sash::pendant(
                mesh,
                m.outfit.sash,
                point,
                tangent - Vec3::Y * pull + right * lean,
                right,
                1.16,
                floor - 0.105,
            );
        }
        if long && m.outfit.sash == 2 {
            let link = sash::Braid::new(point, right * w, normal * w, side * (t * TAU * 3. + 0.21));
            if let Some(previous) = strand {
                previous.join(mesh, &link);
            }
            strand = Some(link);
            continue;
        }
        if long && m.outfit.sash == 1 {
            if i > 0 {
                sash::brocade(mesh, last, next, i);
            }
            last = next;
            continue;
        }
        if i > 0 {
            let glyph = b"v.V*V.v^"[(i - 1) % 8];
            for face in 0..2 {
                let corners = [last[face], last[face + 1], next[face + 1], next[face]];
                let color = if face == 0 {
                    VERMILION_BRIGHT
                } else {
                    VERMILION
                };
                if long {
                    let span = if face == 0 { [0, 128] } else { [128, 255] };
                    mesh.letter(corners, color, 0.28, glyph, span);
                } else {
                    let [a, b, c, d] = corners;
                    mesh.quad(
                        a,
                        b,
                        c,
                        d,
                        if face == 0 { VERMILION } else { VERMILION_DEEP },
                        0.19,
                    );
                }
            }
        }
        last = next;
        if i == count {
            for face in 0..2 {
                let [a, b] = [next[face], next[face + 1]];
                let sign = if face == 0 { -1. } else { 1. };
                let tip =
                    point + tangent * (length * (0.115 + sign * 0.023)) + right * (w * sign * 1.62);
                // The wider braid can dip a tail under the stone as an
                // outer plate settles. Turn just its last few cm upward.
                let tip = if long
                    && (m.groups[1] != Species::Starling || m.groups[2] != Species::Starling)
                {
                    over_street(tip, 0.012, 0.085)
                } else {
                    tip
                };
                let c = b.lerp(tip, 0.73);
                let d = a.lerp(tip, 0.73);
                mesh.quad(a, b, c, d, VERMILION, 0.27);
                mesh.tri(d, c, tip, GOLD_RICH, 0.47);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_limb_segment(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    rx_a: f32,
    rx_b: f32,
    rz_a: f32,
    rz_b: f32,
    hint: Vec3,
    color: u32,
    glow: f32,
) {
    let dir = b - a;
    if dir.length_squared() < 1e-6 {
        return;
    }
    let (right, up, fwd) = basis_from_dir(dir, hint);

    // Six-sided tapered segment with caps to close the bent joints.
    let mut ra = [Vec3::ZERO; 6];
    let mut rb = [Vec3::ZERO; 6];
    for i in 0..6 {
        let ang = i as f32 * (TAU / 6.0);
        let ca = ang.cos();
        let sa = ang.sin();
        ra[i] = a + right * (ca * rx_a) + up * (sa * rz_a);
        rb[i] = b + right * (ca * rx_b) + up * (sa * rz_b);
    }

    for i in 0..6 {
        let j = (i + 1) % 6;
        // Right-handed basis has right x up = -fwd, so (+fwd) x (+up) = +right (outward).
        m.quad(ra[i], rb[i], rb[j], ra[j], color, glow);
    }
    // Small end caps so bent joints stay solid from every angle.
    let cap_a = a - fwd * (rx_a * 0.35);
    let cap_b = b + fwd * (rx_b * 0.35);
    for i in 0..6 {
        let j = (i + 1) % 6;
        m.tri(cap_a, ra[i], ra[j], color, glow);
        m.tri(cap_b, rb[j], rb[i], color, glow);
    }
}

fn ring_8(frame: &Frame, offset: Vec3, rx: f32, rz: f32, twist: f32) -> [Vec3; 8] {
    let mut out = [Vec3::ZERO; 8];
    for (i, slot) in out.iter_mut().enumerate() {
        let a = i as f32 * (TAU / 8.0) + twist;
        // CCW around +Y: (cos a, 0, -sin a).
        let local = offset + Vec3::new(a.cos() * rx, 0.0, -a.sin() * rz);
        *slot = frame.point(local);
    }
    out
}

fn emit_ring_strip(m: &mut Mesh, r0: &[Vec3; 8], r1: &[Vec3; 8], color: u32, glow: f32) {
    for i in 0..8 {
        let j = (i + 1) % 8;
        m.quad(r0[i], r0[j], r1[j], r1[i], color, glow);
    }
}

fn emit_ring_cap_top(m: &mut Mesh, r: &[Vec3; 8], apex: Vec3, color: u32, glow: f32) {
    for i in 0..8 {
        let j = (i + 1) % 8;
        m.tri(apex, r[i], r[j], color, glow);
    }
}

fn emit_ring_cap_bottom(m: &mut Mesh, r: &[Vec3; 8], apex: Vec3, color: u32, glow: f32) {
    for i in 0..8 {
        let j = (i + 1) % 8;
        m.tri(apex, r[j], r[i], color, glow);
    }
}

fn basis_from_dir(dir: Vec3, hint_up: Vec3) -> (Vec3, Vec3, Vec3) {
    let fwd = safe_norm(dir, Vec3::NEG_Z);
    // Crossing a fixed dot-product threshold must never rotate a cuff.
    let right = safe_norm(fwd.cross(hint_up), fwd.any_orthonormal_vector());
    let up = safe_norm(right.cross(fwd), Vec3::Y);
    (right, up, fwd)
}

fn quat_yxz(yaw: f32, pitch: f32, bank: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(bank)
}

fn safe_norm(v: Vec3, fallback: Vec3) -> Vec3 {
    let len_sq = v.length_squared();
    if len_sq > 1e-10 && len_sq.is_finite() {
        v / len_sq.sqrt()
    } else {
        fallback
    }
}

fn finite(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// Smooth max(x, 0) within a narrow band while leaving the rest linear.
fn soft_ramp(x: f32, band: f32) -> f32 {
    if x.abs() >= band {
        x.max(0.)
    } else {
        (x + band).powi(2) / (4. * band)
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn sample() -> Pose {
        Pose {
            stance: Stance::default(),
            feet: Vec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            bank: 0.,
            stride: 0.,
            speed: 8.9,
            airborne: 0.,
            scatter: 0.,
            landing: 0.,
            time: 53.21,
            home: 3,
            bow: 0.,
            response: Response::default(),
            groups: [Species::Starling; 3],
            bats: [false; 3],
            settled: [true; 3],
            swapped: 0.,
        }
    }

    #[test]
    fn stance_holds_the_same_stone_through_each_step() {
        for (leg, start) in [(1, 0.), (0, PI)] {
            for travel in [0., 0.1, 0.25, 0.45, 0.65] {
                let pose = Pose {
                    stride: start + travel * TAU / 4.,
                    feet: Vec3::NEG_Z * travel,
                    ..sample()
                };
                let rig = build_rig(&pose, &Motion::from_pose(&pose));
                let Leg { ankle, pitch, .. } = rig.legs[leg];
                assert!(
                    (ankle.z + 0.34).abs() < 0.001,
                    "ankle at {travel} m: {ankle}"
                );
                assert!((ankle.y - 0.085).abs() < 0.001);
                assert!(pitch.abs() < 0.001);
            }
        }
    }

    #[test]
    fn legs_stay_articulated_through_toe_off_and_knee_lift() {
        let mut last = Mesh::default();
        let mut next = Mesh::default();
        for i in 0..=180 {
            let pose = Pose {
                stride: i as f32 * TAU / 180.,
                ..sample()
            };
            let motion = Motion::from_pose(&pose);
            let rig = build_rig(&pose, &motion);
            next.vertices.clear();
            for leg in rig.legs {
                draw_leg(&mut next, &rig, &motion, leg);
                let length = leg.knee.distance(leg.ankle);
                assert!(
                    (length - 0.452).abs() < 0.002,
                    "calf length {length} at {i}"
                );
            }
            for (a, b) in last.vertices.iter().zip(&next.vertices) {
                let step = Vec3::from(a.position).distance(Vec3::from(b.position));
                assert!(step < 0.048, "knee or foot popped by {step} at {i}");
            }
            std::mem::swap(&mut last, &mut next);
        }
    }

    #[test]
    fn recalling_at_the_bottom_of_a_dive_keeps_the_cloth_with_the_mask() {
        use cf_gameplay::flight::{Flight, Input};

        let mut game = Flight::default();
        let forward = Input {
            movement: glam::Vec2::Y,
            ..Input::default()
        };
        // Get up to speed, climb and dive until skimming the stones.
        for tick in -28..60 {
            game.step(Input {
                launch: tick == 0,
                held: tick >= 0,
                lift: match tick {
                    0..=27 => 1.,
                    30.. => -1.,
                    _ => 0.,
                },
                ..forward
            });
        }
        assert!(game.slipping() && game.pose.pitch < -0.3);
        let costume = |p: cf_gameplay::flight::Pose| {
            // Measure the change of pose without counting forward travel.
            let pose = Pose {
                feet: Vec3::Y * p.feet.y,
                yaw: p.yaw,
                pitch: p.pitch,
                bank: p.bank,
                speed: p.gait_speed,
                stride: p.stride,
                airborne: p.airborne,
                landing: p.landing,
                scatter: p.scatter,
                time: p.time,
                ..sample()
            };
            let mot = Motion::from_pose(&pose);
            let rig = build_rig(&pose, &mot);
            let mut ribbons = Mesh::default();
            let mut feathers = Mesh::default();
            for side in [-1., 1.] {
                let wing = Wing {
                    frame: rig.mantle,
                    side,
                    mot: &mot,
                };
                silk(&mut ribbons, &rig, &mot, wing.clasp(), side, true);
                wing.draw(&mut feathers);
            }
            (rig, ribbons, feathers)
        };
        let travel = |a: &Mesh, b: &Mesh| {
            assert!(!a.vertices.is_empty());
            assert_eq!(a.vertices.len(), b.vertices.len());
            a.vertices
                .iter()
                .zip(&b.vertices)
                .map(|(a, b)| Vec3::from(a.position).distance(Vec3::from(b.position)))
                .fold(0., f32::max)
        };
        let (mut rig, mut ribbons, mut feathers) = costume(game.pose);
        let mut planted = false;
        for tick in 0..8 {
            let event = game.step(forward);
            if tick == 0 {
                assert!(event.recall && event.impact > 0.);
            }
            let (new_rig, new_ribbons, new_feathers) = costume(game.pose);
            let silk = travel(&ribbons, &new_ribbons);
            let wing = travel(&feathers, &new_feathers);
            let mask = rig.mask.origin.distance(new_rig.mask.origin);
            assert!(silk < 0.20, "silk jumped {silk} m on tick {tick}");
            assert!(wing < 0.55, "plume jumped {wing} m on tick {tick}");
            assert!(mask < 0.145, "mask jumped {mask} m on tick {tick}");
            for (a, b) in rig.legs.into_iter().zip(new_rig.legs) {
                let step = a.ankle.distance(b.ankle);
                assert!(step < 0.30, "boot jumped {step} m on tick {tick}");
                planted |= (b.ankle.y - 0.085).abs() < 0.001;
            }
            (rig, ribbons, feathers) = (new_rig, new_ribbons, new_feathers);
        }
        assert!(planted, "the leading foot missed its first running step");
    }

    #[test]
    fn a_small_speed_change_cannot_reset_the_silk_or_wing_phase() {
        let pose = Pose {
            time: 225.,
            speed: 5.,
            ..sample()
        };
        let mut before = Mesh::default();
        let mut after = Mesh::default();
        draw(&mut before, &pose);
        draw(
            &mut after,
            &Pose {
                speed: pose.speed + 0.001,
                ..pose
            },
        );
        assert_eq!(before.vertices.len(), after.vertices.len());
        let displacement = before
            .vertices
            .iter()
            .zip(&after.vertices)
            .map(|(a, b)| Vec3::from(a.position).distance(Vec3::from(b.position)))
            .fold(0., f32::max);
        assert!(displacement < 0.003, "worst vertex moved {displacement} m");
    }

    #[test]
    fn a_turning_split_keeps_the_sleeves_attached_and_boots_above_the_street() {
        let mut previous = Mesh::default();
        let mut sleeve = Mesh::default();
        let mut body = Mesh::default();
        for i in 0..=160 {
            let t = i as f32 / 160.;
            let pose = Pose {
                airborne: t,
                scatter: t,
                stride: t * PI,
                bank: 0.85 * t,
                ..sample()
            };
            let motion = Motion::from_pose(&pose);
            let rig = build_rig(&pose, &motion);
            sleeve.vertices.clear();
            draw_arm_and_sleeve(&mut sleeve, &rig, &motion, rig.arms[0], -1.);
            if rig.chest.scale > 0.1 {
                for (a, b) in previous.vertices.iter().zip(&sleeve.vertices) {
                    let step = Vec3::from(a.position).distance(Vec3::from(b.position));
                    assert!(step < 0.036, "sleeve jumped {step} m at {t}");
                }
            }
            std::mem::swap(&mut previous, &mut sleeve);
            body.vertices.clear();
            draw(&mut body, &pose);
            assert!(
                body.vertices.iter().all(|v| v.position[1] >= 0.),
                "under the street at {t}"
            );
        }
    }

    #[test]
    fn the_inside_wing_clears_the_street_on_a_banked_climb() {
        for side in [-1., 1.] {
            let mut m = Mesh::default();
            draw(
                &mut m,
                &Pose {
                    scatter: 1.,
                    airborne: 1.,
                    time: 12.,
                    pitch: 0.91,
                    bank: side * 0.96,
                    speed: 19.5,
                    ..sample()
                },
            );
            let low = m
                .vertices
                .iter()
                .map(|v| v.position[1])
                .fold(f32::INFINITY, f32::min);
            assert!(low >= 0., "lowest flight vertex {low}");
        }
    }

    #[test]
    fn split_bank_and_recall_fit_the_moving_mesh_budget() {
        let mut m = Mesh::default();
        for i in 0..=120 {
            let phase = i as f32 / 120.;
            let scatter = (phase * PI).sin().max(0.);
            let pose = Pose {
                time: phase * 2.,
                yaw: phase * TAU,
                speed: 8.9 + 14. * scatter,
                pitch: (phase * TAU).sin() * 1.05,
                bank: (phase * TAU * 2.).cos() * 0.96,
                stride: phase * TAU,
                airborne: scatter,
                landing: (1. - scatter).powi(5),
                scatter,
                ..sample()
            };
            m.vertices.clear();
            draw(&mut m, &pose);
            assert!((600..5_000).contains(&(m.vertices.len() / 3)));
            for v in &m.vertices {
                let point = Vec3::from(v.position);
                assert!(
                    point.is_finite() && point.length() < 4.5,
                    "stray vertex at {phase}: {point}"
                );
            }
        }
    }

    #[test]
    fn the_bow_keeps_both_feet_planted_and_brings_the_hands_together() {
        let p = Pose {
            speed: 0.,
            feet: Vec3::new(0.1, 0., 1.6),
            yaw: 0.74,
            ..sample()
        };
        let upright = build_rig(&p, &Motion::from_pose(&p));
        let mut prior = upright;
        for i in 1..=120 {
            let pose = Pose {
                bow: i as f32 / 120.,
                ..p
            };
            let rig = build_rig(&pose, &Motion::from_pose(&pose));
            for side in 0..2 {
                assert!(rig.legs[side].ankle.distance(upright.legs[side].ankle) < 1e-5);
                let arm = rig.arms[side];
                assert!(arm.elbow.distance(prior.arms[side].elbow) < 0.024);
                assert!(arm.wrist.distance(prior.arms[side].wrist) < 0.026);
                assert!((arm.shoulder.distance(arm.elbow) - 0.29).abs() < 0.001);
                assert!((arm.elbow.distance(arm.wrist) - 0.27).abs() < 0.001);
            }
            assert!(rig.mask.origin.distance(prior.mask.origin) < 0.012);
            prior = rig;
        }
        let reach = prior.mask.origin - upright.mask.origin;
        assert!(reach.dot(upright.yaw_frame.dir(Vec3::NEG_Z)) > 0.34);
        assert!(reach.y < -0.22 && prior.mask.dir(Vec3::NEG_Z).y < -0.72);
        assert!(prior.arms[0].wrist.distance(prior.arms[1].wrist) < 0.07);
    }

    #[test]
    fn each_settled_beetle_group_adds_a_pair_of_enamel_rows() {
        let mut prior = 0;
        for n in 0..=3 {
            let mut mesh = Mesh::default();
            let p = Pose {
                groups: [Species::Beetle; 3],
                settled: std::array::from_fn(|i| i < n),
                home: n,
                ..sample()
            };
            draw(&mut mesh, &p);
            assert!(mesh.vertices.len() > prior);
            assert!(mesh.vertices.len() / 3 < 5_000);
            prior = mesh.vertices.len();
        }
    }

    #[test]
    fn a_wider_silk_clasp_clears_the_ground_as_the_plate_settles() {
        let mut m = Mesh::default();
        draw(
            &mut m,
            &Pose {
                speed: 1.49,
                time: 407.,
                pitch: -0.534,
                bank: 0.163,
                scatter: 0.485,
                landing: 0.605,
                groups: [Species::Beetle, Species::Beetle, Species::Starling],
                ..sample()
            },
        );
        assert!(m.vertices.iter().all(|v| v.position[1] >= 0.));
    }

    #[test]
    fn the_last_group_can_settle_first_and_the_enamel_catches_the_light() {
        let coat = |settled, swapped| {
            let p = Pose {
                groups: [Species::Starling, Species::Starling, Species::Beetle],
                settled,
                swapped,
                home: 1,
                ..sample()
            };
            let motion = Motion::from_pose(&p);
            let mut mesh = Mesh::default();
            mesh.material = Material::Feather;
            draw_cloak(&mut mesh, &build_rig(&p, &motion), &motion);
            assert!(mesh.material == Material::Feather);
            mesh.vertices
        };
        let starling = coat([true, false, false], 0.);
        let beetle = coat([false, false, true], 0.);
        let glint = coat([false, false, true], 0.74);
        assert!(beetle.len() > starling.len());
        assert_eq!(beetle.len(), glint.len());
        assert!(
            beetle
                .iter()
                .zip(glint)
                .any(|(a, b)| a.position != b.position)
        );
    }
}

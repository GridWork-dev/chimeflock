//! Horizon-stable chase camera. Aim is immediate, translation and lens are damped.
//! The boom shortens on contact, then recovers more slowly than the player.
use cf_gameplay::flight::{Court, Kind, Pose, RADIUS, wrap};
use glam::{Mat4, Quat, Vec2, Vec3, vec3};
use std::f32::consts::PI;
pub(super) use tune::Tuning;

mod tune;

#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub eye: Vec3,
    pub aim: Vec3,
    pub fov: f32,
    pub aspect: f32,
}
impl View {
    pub fn matrix(self) -> Mat4 {
        glam::camera::rh::proj::directx::perspective(self.fov, self.aspect, 0.055, 560.)
            * glam::camera::rh::view::look_at_mat4(self.eye, self.aim, Vec3::Y)
    }
    pub fn reflected(self) -> Self {
        let flip = vec3(1., -1., 1.);
        Self {
            eye: self.eye * flip,
            aim: self.aim * flip,
            ..self
        }
    }
    pub fn project(self, point: Vec3) -> Option<Vec2> {
        let clip = self.matrix() * point.extend(1.);
        if clip.w < 0.05 {
            return None;
        }
        Some(Vec2::splat(0.5) + clip.truncate().truncate() / clip.w * Vec2::new(0.5, -0.5))
    }
}

// Sweep the near plane, then check a narrower line from the mask itself.
const EYE_RADIUS: f32 = 0.195;
pub(super) const MASK_RADIUS: f32 = 0.15;
// world.wgsl fades the Saint inside 1.57 m of this height above the feet.
const FADE_HEIGHT: f32 = 1.17;
const MIN_GAP: f32 = 1.61;
const FACE_NORMALS: [Vec3; 6] = [
    Vec3::Y,
    Vec3::NEG_Y,
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Z,
    Vec3::NEG_Z,
];

// The fade anchor, camera pivot and actual mask have different heights.
// All three follow the same support, including the top of a roof or bridge.
#[derive(Clone, Copy)]
struct Chase {
    anchor: Vec3,
    mask: Vec3,
    pivot: Vec3,
    clearance: f32,
}

// On a low arm, put the launch line through the middle of the lens at
// roughly one gate's distance. Keep the yaw and any collision correction.
// Nothing here follows a target or changes the player's flight command.
fn look_up(eye: Vec3, gaze: Vec3, center: Vec3, mask: Vec3, up: f32, relief: f32) -> Vec3 {
    if relief <= 0. {
        return gaze;
    }
    let forward = gaze.with_y(0.).normalize_or(Vec3::NEG_Z);
    let from_eye = |point: Vec3| (point.y - eye.y).atan2((point - eye).dot(forward));
    let sight = center + 15. * (forward * up.cos() + Vec3::Y * up.sin());
    let pitch = gaze.y.clamp(-1., 1.).asin();
    // At the steep end leave the mask within the lower third of a 55°
    // frame. Limit the extra tilt to what the short arm took away.
    let room = (from_eye(mask) + 0.32 - pitch).clamp(0., 0.27);
    let lift = (from_eye(sight) - pitch).clamp(0., room.min(relief));
    if lift <= 0. {
        return gaze;
    }
    let (sin, cos) = (pitch + lift).sin_cos();
    forward * cos + Vec3::Y * sin
}

// In the open we can always raise the eye above the Saint. Under the span,
// track one side of the pier while climbing from the paving to the ceiling.
// Keeping this path until the view clears avoids flipping on a change of height.
#[derive(Clone, Copy, Debug)]
struct Underpass {
    side: Vec3,
    low: f32,
    high: f32,
}
impl Underpass {
    fn probe(court: &Court, anchor: Vec3, hit: Vec3, back: Vec3, dir: Vec3) -> Option<Self> {
        let clearance = |offset| court.camera_limit(hit, hit + offset, EYE_RADIUS);
        let lip = hit + back * MIN_GAP * clearance(back * MIN_GAP) * 0.9;
        let roof = court.camera_limit(lip, lip + Vec3::Y * 3.2, EYE_RADIUS);
        if roof >= 1. {
            return None;
        }
        let ceiling = hit.y + roof * 3.2;
        let floor = hit.y - 4. * clearance(Vec3::NEG_Y * 4.);
        // Start on the nearer clear pitch. Estimate the travel left, allowing
        // headroom for the body above the fade anchor, and footroom below it.
        let (low, high) =
            if ceiling - anchor.y > MIN_GAP && (dir.y <= 0. || anchor.y - floor < MIN_GAP) {
                (anchor.y, ceiling - 0.48)
            } else {
                (floor + FADE_HEIGHT - EYE_RADIUS, anchor.y)
            };
        let tangent = if clearance(Vec3::X * back.x * MIN_GAP) < 1. {
            Vec3::Z
        } else {
            Vec3::X
        };
        let side = if tangent.dot(hit - anchor) > 0. {
            -tangent
        } else {
            tangent
        };
        Some(Self { side, low, high })
    }
    fn at(self, height: f32) -> Vec3 {
        let angle = PI * ((height - self.low) / (self.high - self.low).max(0.3)).clamp(0., 1.);
        Vec3::Y * angle.cos() + self.side * angle.sin()
    }
}

#[derive(Clone, Copy)]
struct PreviousArm {
    anchor: Vec3,
    input: Vec3,
    ray: Vec3,
    eye: Vec3,
    gaze: Vec3,
}

// Drop the smaller horizontal component to test a slide along a wall.
fn wall_tangent(ray: Vec3) -> Vec3 {
    if ray.x.abs() < ray.z.abs() {
        ray.with_x(0.)
    } else {
        ray.with_z(0.)
    }
}

// The two sides of a ledge can each be clear with solid stone between
// them. Bisect from the clear side to find the last usable angle.
fn clear_edge(mut clear: Vec3, mut blocked: Vec3, free: impl Fn(Vec3) -> bool) -> Vec3 {
    for _ in 0..10 {
        let mid = (clear + blocked).normalize_or(clear);
        if free(mid) {
            clear = mid;
        } else {
            blocked = mid;
        }
    }
    clear
}

impl PreviousArm {
    // A sudden orbit can put a whole deck edge between the current and
    // requested eye. Keep the full player and orbit motion, then ease the
    // extra translation. If the shortcut hits the lip, retract on the old ray.
    fn ease_cut(
        self,
        anchor: Vec3,
        dir: Vec3,
        eye: Vec3,
        dt: f32,
        clear: impl Fn(Vec3) -> bool,
    ) -> Option<Vec3> {
        let offset = self.eye - self.anchor;
        let radius = offset.length();
        // A falling mask can have a clear line above the lip one tick
        // before the lower shoulder loses it. Reserve room for that tilt.
        let travel = self.anchor.distance(anchor)
            + self.input.angle_between(dir) * radius
            + (self.anchor.y - anchor.y).abs()
            + 19. * dt;
        let start = anchor + offset;
        let change = eye - start;
        if change.length_squared() <= travel * travel {
            return None;
        }
        let along = start + change.normalize() * travel;
        let inward = start - offset.normalize_or_zero() * travel.min(radius);
        // Keep some orbit while shortening a long arm. Spending the whole
        // step on the zoom leaves a sudden pitch change at minimum length.
        let path = eye - anchor;
        let curved = if path.length() + travel < radius {
            let swing =
                (path.normalize_or_zero() * radius - offset).clamp_length_max(travel * 0.55);
            start + (swing + inward - start).normalize_or_zero() * travel
        } else {
            along
        };
        // If translating with the mask would bury the eye in a corner,
        // retract from the actual previous eye instead.
        let previous = self.eye - anchor;
        let retract = self.eye - previous.normalize_or_zero() * travel.min(previous.length());
        let safe = |next: &Vec3| next.distance_squared(anchor) >= MIN_GAP * MIN_GAP && clear(*next);
        [curved, along, inward, retract]
            .into_iter()
            .find(safe)
            .or_else(|| {
                // A corner slipping behind the mask can block every
                // straight retreat while there is room beside the post.
                // Step diagonally around its face within this frame's
                // allowance, choosing the clear move nearest the goal.
                let ray = offset.normalize_or_zero();
                FACE_NORMALS
                    .into_iter()
                    .map(|axis| start + (axis - ray).normalize_or(-ray) * travel)
                    .filter(safe)
                    .min_by(|a, b| a.distance_squared(eye).total_cmp(&b.distance_squared(eye)))
            })
    }

    // Near vertical, a few degrees of arm motion can spin the ground by
    // half a turn. Preserve the player's yaw and limit only the extra roll
    // across the image. If a rail blocks that heading, tilt over the lip.
    fn limit_horizon(self, dir: Vec3, ray: Vec3, dt: f32, free: impl Fn(Vec3) -> bool) -> Vec3 {
        if self.ray.y.abs().max(ray.y.abs()) < 0.8 {
            return ray;
        }
        let yaw = self.ray.cross(ray).y.atan2(self.ray.with_y(0.).dot(ray));
        let manual = self.input.with_y(0.).angle_between(dir.with_y(0.));
        let allowed = manual + 16. * dt;
        if yaw.abs() <= allowed {
            return ray;
        }
        let capped = Quat::from_rotation_y(yaw.clamp(-allowed, allowed) - yaw) * ray;
        if free(capped) {
            return capped;
        }
        let pole = (Vec3::Y * ray.y.signum() + capped.with_y(0.) * 0.01).normalize();
        if free(pole) {
            return clear_edge(pole, capped, free);
        }
        // Between floor and span the only exit may be around the post.
        let step = Quat::from_rotation_y(yaw.clamp(-allowed, allowed));
        [step * self.ray, step.conjugate() * self.ray]
            .into_iter()
            .find(|&v| free(v))
            .unwrap_or(ray)
    }

    // Apply the full input angle immediately. Only ease the extra correction
    // from collision, sliding vertically first if a corner blocks the arc.
    fn limit_turn(self, dir: Vec3, ray: Vec3, dt: f32, free: impl Fn(Vec3) -> bool) -> Vec3 {
        let allowed = self.input.angle_between(dir) + 9. * dt;
        let turn = self.ray.angle_between(ray);
        if turn <= allowed {
            return ray;
        }
        let arc = Quat::from_rotation_arc(self.ray, ray);
        let step = Quat::IDENTITY.slerp(arc, allowed / turn) * self.ray;
        if free(step) {
            return step;
        }
        // Turn by angle. Blending just the Y coordinate stalls near vertical.
        let side = self.ray.cross(Vec3::Y);
        let sign = self.ray.cross(ray).dot(side).signum();
        let pitch = (self.ray.y.clamp(-1., 1.).asin() + sign * allowed).clamp(-1.52, 1.52);
        let vertical =
            self.ray.with_y(0.).normalize_or(Vec3::Z) * pitch.cos() + Vec3::Y * pitch.sin();
        if free(vertical) && vertical.dot(ray) > self.ray.dot(ray) + 0.0001 {
            return vertical;
        }
        if free(self.ray) {
            // Move along a blocking face while the direct arc is closed.
            // Rotating around its normal preserves clearance on that axis.
            let turn = self.ray.cross(ray);
            // Near the water or ceiling the shorter yaw arc can cross a
            // pier. Go around it at constant pitch until that arc opens.
            if self.ray.y.abs() > 0.8 {
                let yaw = turn.y.atan2(self.ray.with_y(0.).dot(ray));
                let middle = Quat::from_rotation_y(yaw * 0.5) * self.ray;
                let around = Quat::from_rotation_y(-allowed * yaw.signum()) * self.ray;
                if !free(middle) && free(around) {
                    return around;
                }
            }
            let mut best = clear_edge(self.ray, step, &free);
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                let angle = turn.dot(axis).signum() * allowed;
                let slide = Quat::from_axis_angle(axis, angle) * self.ray;
                if slide.dot(ray) > best.dot(ray) && free(slide) {
                    best = slide;
                }
            }
            // At a lip every move closer to the requested pitch may be
            // blocked. Allow one sideways step away if it opens the middle
            // of the arc. The next frame still checks the whole eye sweep.
            if best.dot(ray) - self.ray.dot(ray) < 0.0001
                && let Some(slide) = FACE_NORMALS
                    .into_iter()
                    .map(|axis| Quat::from_axis_angle(axis, allowed) * self.ray)
                    .filter(|&v| free(v) && free((v + ray).normalize_or(v)))
                    .max_by(|a, b| a.dot(ray).total_cmp(&b.dot(ray)))
            {
                return slide;
            }
            return best;
        }
        // The mask moved far enough to close even the previous view.
        // Find the nearest clear direction from the old side of the lip.
        let inset = self.ray.with_y(0.).normalize_or(Vec3::Z) * 0.025;
        FACE_NORMALS
            .into_iter()
            .map(|axis| (axis + inset).normalize())
            .filter(|&v| free(v))
            .map(|v| clear_edge(v, self.ray, &free))
            .max_by(|a, b| a.dot(self.ray).total_cmp(&b.dot(self.ray)))
            .unwrap_or(ray)
    }
}

#[derive(Clone, Copy)]
struct Alignment {
    yaw: f32,
    elevation: f32,
    motion: Vec2,
    age: f32,
    marker: Option<Vec3>,
}

pub(super) const LEVEL: f32 = 0.127;

// A single sightline sampled on Focus. It can outlast a short yaw pan
// while standing or hovering, but never tracks a moving goal or the next one.
#[derive(Clone, Copy, Default)]
struct Framing {
    from: Vec3,
    goal: f32,
    tilt: f32,
    manual: f32,
}
impl Framing {
    fn release(&mut self, input: f32) {
        self.goal = 0.;
        // As the player aims into the suggested climb or dive, let the
        // command replace most of the offset. An unconditional spring back
        // here could turn the picture against a small mouse movement.
        if self.tilt * input > 0. {
            self.tilt -= self.tilt.signum() * self.tilt.abs().min(0.8 * input.abs());
        }
        if input != 0. {
            // One redraw may run several ticks after its last mouse
            // packet. Keep a short gap in the gesture visually still.
            self.manual = 0.34;
        }
    }

    fn step(&mut self, feet: Vec3, ease: f32, limit: f32) {
        let settle = (1. - self.manual / 0.18).clamp(0., 1.);
        self.manual = (self.manual - cf_gameplay::flight::DT).max(0.);
        // Carry the view through the first few metres after takeoff or
        // leaving a hover, then ease back to the commanded pitch.
        if self.goal != 0. && feet.distance_squared(self.from) >= 8. * 8. {
            self.goal = 0.;
        }
        self.tilt += ((self.goal - self.tilt) * ease).clamp(-limit, limit) * settle;
    }
}

#[derive(Clone)]
pub(super) struct Camera {
    pub yaw: f32,
    pub elevation: f32,
    pub distance: f32,
    offset: f32,
    low_arm: f32,
    boom: f32,
    boom_speed: f32,
    underpass: Option<Underpass>,
    bend: f32,
    pitch_weight: f32,
    fov: f32,
    look_ahead: Vec3,
    rise: f32,
    last_height: f32,
    drift_y: f32,
    align: Option<Alignment>,
    framing: Framing,
    // Only a requested objective pan can start an over-the-shoulder view.
    shoulder_yaw: Option<f32>,
    previous_arm: Option<PreviousArm>,
    /// Values from the camera tuning file. A reload may replace them at any frame.
    pub tune: Tuning,
}
impl Default for Camera {
    fn default() -> Self {
        Self::with(Tuning::default())
    }
}
impl Camera {
    /// A new chase that starts from these tuning values.
    pub fn with(tune: Tuning) -> Self {
        Self {
            yaw: 0.,
            elevation: LEVEL,
            distance: tune.distance.initial,
            offset: 0.,
            low_arm: 0.,
            boom: tune.distance.initial,
            boom_speed: 0.,
            underpass: None,
            bend: 0.,
            pitch_weight: 1.,
            fov: tune.lens.fov,
            look_ahead: Vec3::ZERO,
            rise: 0.,
            last_height: 0.,
            drift_y: 0.,
            align: None,
            framing: Framing::default(),
            shoulder_yaw: None,
            previous_arm: None,
            tune,
        }
    }
    // Pressing the middle button can move a mouse by a count or two.
    // Accumulate the *net* change only while an explicit pan is live.
    // Deliberate motion gets the complete unfiltered movement back.
    pub fn manual_motion(&mut self, raw: Vec2) -> Vec2 {
        if let Some(pan) = &mut self.align {
            pan.motion += raw;
            if pan.motion.length_squared() <= 0.008_f32.powi(2) {
                return Vec2::ZERO;
            }
            return pan.motion;
        }
        raw
    }

    // A partial redraw can preview aim without consuming the same mouse
    // packet again, cancelling a turn, or rewinding the follow spring.
    pub fn preview(
        &mut self,
        raw: Vec2,
        scale: Vec2,
        draw: impl FnOnce(&mut Self) -> View,
    ) -> View {
        let saved = (self.yaw, self.elevation, self.align, self.framing);
        let look = self.manual_motion(raw) * scale;
        self.turn(look);
        let view = draw(self);
        (self.yaw, self.elevation, self.align, self.framing) = saved;
        view
    }
    pub fn turn(&mut self, input: Vec2) {
        if input.length_squared() < 1e-10 {
            return;
        }
        self.align = None;
        self.framing.release(input.y);
        self.yaw = wrap(self.yaw - input.x);
        let pitch = self.tune.pitch;
        self.elevation = (self.elevation + input.y).clamp(pitch.min, pitch.max);
    }
    /// Releasing a stick above 120 Hz can leave a fraction of a turn
    /// visible before the next tick samples neutral. Let the Focus offset
    /// keep that fraction, so it never becomes a flight command.
    pub fn finish_pitch_preview(&mut self, seen: f32) {
        if self.framing.manual > 0. && self.framing.tilt != 0. {
            let delta = seen - self.elevation;
            self.framing.release(delta);
            self.framing.tilt += delta;
        }
    }
    pub fn center(&mut self, p: Pose, marker: Option<Vec3>, keep_pitch: bool) {
        self.framing.goal = 0.;
        self.framing.manual = 0.;
        let yaw = marker
            .map(|point| (point - p.feet).with_y(0.))
            .filter(|d| d.length() > 0.3)
            .map_or(p.yaw, |d| (-d.x).atan2(-d.z));
        if marker.is_some() {
            self.shoulder_yaw.get_or_insert(0.);
        }
        self.align = Some(Alignment {
            yaw,
            elevation: if keep_pitch { self.elevation } else { LEVEL },
            motion: Vec2::ZERO,
            age: 0.,
            marker,
        });
    }
    pub fn end_framing(&mut self) {
        // Let the existing spring take the view back to the actual
        // pitch, even if the player landed within eight metres of Focus.
        self.framing.goal = 0.;
    }
    pub fn frame_opening(&mut self, p: Pose, marker: Vec3) {
        self.center(p, Some(marker), true);
        // Rotate the usual chase composition about the mask. The normal
        // low-arm relief, eye sweeps and look-up limits still apply.
        let line = marker - p.center();
        let rise = line.y.atan2(line.with_y(0.).length().max(0.5));
        self.framing.from = p.feet;
        let pitch = self.tune.pitch;
        self.framing.goal = (LEVEL - rise).clamp(pitch.min, pitch.max) - self.elevation;
    }
    pub fn scroll(&mut self, lines: f32) {
        let d = self.tune.distance;
        self.distance = (self.distance - lines * d.scroll_step).clamp(d.min, d.max);
    }
    // Yaw also steers the simulation. Advance automatic centering at the
    // input rate so a lower presentation rate never widens a player's turn.
    pub fn following(&self) -> bool {
        self.align.as_ref().is_some_and(|a| a.marker.is_some())
    }

    pub fn recenter_step(&mut self, feet: Vec3, current: Option<Vec3>, keep_pitch: bool) {
        let dt = cf_gameplay::flight::DT;
        let t = self.tune.recenter;
        let ease = 1. - (-t.rate * dt).exp();
        self.framing.step(feet, ease, t.framing_tilt * dt);
        if let Some(turn) = &mut self.align {
            // A draw or tap can begin during a grounded pan, including
            // on its first tick. From that instant pitch belongs to flight.
            if keep_pitch {
                turn.elevation = self.elevation;
            }
            // The mask can travel several metres during a requested turn.
            // Compensate only during the pan. Leave the heading alone once
            // close, so flying through a marker never turns us back around.
            if let Some(previous) = turn.marker {
                // Follow a moving belfry or cart through one pan. An objective
                // change is a cut, never permission to swivel to its successor.
                let point = current.filter(|p| p.distance(previous) < 0.38);
                turn.marker = point;
                let d = (point.unwrap_or(previous) - feet).with_y(0.);
                if turn.age < t.track_time && d.length() > t.track_distance {
                    turn.yaw = (-d.x).atan2(-d.z);
                } else {
                    turn.marker = None;
                }
            }
            let yaw = turn.yaw;
            // Applied at once, a large heading error would turn the view by
            // nearly sixteen degrees in the first tick. Ramp into a bounded
            // pan and coast to rest on the far shoulder. This only affects a requested recenter.
            turn.age += dt;
            let ramp = dt * (1. - (-t.ramp * turn.age).exp());
            let pan = t.pan * ramp;
            let tilt = t.tilt * ramp;
            self.yaw = wrap(self.yaw + (wrap(yaw - self.yaw) * ease).clamp(-pan, pan));
            self.elevation += ((turn.elevation - self.elevation) * ease).clamp(-tilt, tilt);
            if wrap(yaw - self.yaw).abs() < 0.002 && (self.elevation - turn.elevation).abs() < 0.002
            {
                self.align = None;
            }
        }
    }
    // A ray alone jumps from full length to the front of a pillar as soon as
    // its side crosses the ray. Look a fraction of a second into a continuous
    // strafe or orbit. Reserve enough distance to retract before that crossing.
    // The current sweep always wins if a sudden input invalidates prediction.
    fn follow_arm(&mut self, court: &Court, chase: Chase, dir: Vec3, length: f32, dt: f32) {
        let Chase {
            anchor,
            pivot,
            clearance,
            ..
        } = chase;
        let tune = self.tune.boom;
        let sweep = length.max(self.boom);
        let probe = |start: Vec3, axis: Vec3| {
            sweep * court.camera_limit(start, start - axis * sweep, EYE_RADIUS)
        };
        // The boom can only shorten so far before the character disappears.
        // Estimate the extra angle needed to fit a full arm along the wall.
        let mut pressure = 0.;
        let mut contact = None;
        let mut anticipate = |point: Vec3, axis: Vec3, t: f32| {
            let back = -axis.with_y(0.).normalize_or(Vec3::Z);
            let room = court.camera_limit(point, point + back * MIN_GAP, EYE_RADIUS);
            if room >= 1. || court.camera_limit(point, point - axis * MIN_GAP, EYE_RADIUS) >= 1. {
                return;
            }
            let turn = room.acos() * (1. - t / tune.prediction);
            if turn > pressure {
                pressure = turn;
                contact = Some((point, back));
            }
        };
        anticipate(anchor, dir, 0.);
        let clear = probe(pivot, dir);
        let mut target = length.min(clear);
        if dt > 0.0001
            && let Some(last) = self.previous_arm
        {
            let drift = ((anchor - last.anchor) / dt).clamp_length_max(32.);
            // Follow the arc of a bank. A straight extrapolation of the
            // direction vector cannot see a pillar more than 90 degrees away.
            let spin = (last.input.cross(dir) / dt).clamp_length_max(18.);
            // Estimate downward acceleration from the rendered path. Limit
            // the effect of steps and collisions to an ordinary recall.
            let gravity = if drift.y < -0.01 {
                ((self.drift_y - drift.y) / dt).clamp(0., 39.)
            } else {
                0.
            };
            self.drift_y = drift.y;
            if drift.length_squared() + spin.length_squared() >= 0.001 {
                for i in 1..=56 {
                    let t = i as f32 / 144.;
                    let allowance = (t - 0.05).max(0.) * 18.;
                    if allowance >= target && t > tune.prediction {
                        break;
                    }
                    // A diving recall stops at the surface under the boots,
                    // even when the mouse keeps turning through the landing.
                    let mut offset = drift * t - Vec3::Y * (0.5 * t * t * gravity);
                    offset.y = offset.y.max(-clearance);
                    let future = pivot + offset * court.camera_limit(pivot, pivot + offset, 0.225);
                    let axis = Quat::from_scaled_axis((spin * t).clamp_length_max(2.0)) * dir;
                    if t <= tune.prediction {
                        let look =
                            anchor + offset * court.camera_limit(anchor, anchor + offset, 0.235);
                        anticipate(look, axis, t);
                        // A low post can be clear at the higher camera pivot
                        // while already hiding the body below.
                        target = target.min(probe(look, axis) + allowance);
                    }
                    target = target.min(probe(future, axis) + allowance);
                }
            }
        }
        if self.bend < 0.01
            && let Some((hit, back)) = contact
        {
            self.underpass = Underpass::probe(court, anchor, hit, back, dir);
        }
        self.bend = pressure.clamp(
            (self.bend - tune.bend_out * dt).max(0.),
            self.bend + tune.bend_in * dt,
        );
        // Keep the requested pitch if a short arm at that angle fits.
        // Levelling out can itself trap the camera against a low beam.
        let level = if target >= 2.45
            || court.camera_limit(anchor, anchor - dir * MIN_GAP, EYE_RADIUS) >= 1.
        {
            1.
        } else {
            ((target - 0.35) / 2.1).clamp(0., 1.)
        };
        self.pitch_weight = level.clamp(
            self.pitch_weight - tune.level_out * dt,
            self.pitch_weight + tune.level_in * dt,
        );

        // A critically damped spring rounds both ends of a predicted retraction.
        // Its response lags a moving target by about 2 / rate (50 ms inward).
        let rate = if target < length && target < self.boom {
            tune.retract_rate
        } else {
            tune.extend_rate
        };
        let error = self.boom - target;
        let decay = (-rate * dt).exp();
        let delta = (self.boom_speed + rate * error) * dt;
        self.boom = target + (error + delta) * decay;
        self.boom_speed = (self.boom_speed - rate * delta) * decay;
        if self.boom >= clear && clear < sweep {
            self.boom = clear;
            self.boom_speed = 0.;
        }
    }

    // A small, eased yaw offset keeps the goal in view while the boom
    // slides. It never feeds back into the heading used for steering.
    fn shoulder_aim(&mut self, gaze: Vec3, dir: Vec3, sliding: bool, dt: f32) -> Vec3 {
        let Some(previous) = self.shoulder_yaw else {
            return gaze;
        };
        let t = self.tune.recenter;
        let turn = if sliding {
            // Cap the offset so the mask stays inside the frame too.
            gaze.cross(dir)
                .y
                .atan2(gaze.with_y(0.).dot(dir))
                .clamp(-t.shoulder_limit, t.shoulder_limit)
        } else {
            0.
        };
        let yaw = turn.clamp(
            previous - t.shoulder_rate * dt,
            previous + t.shoulder_rate * dt,
        );
        if dt > 0.0001 {
            self.shoulder_yaw =
                (self.align.is_some() || sliding || yaw.abs() > 1e-5).then_some(yaw);
        }
        Quat::from_rotation_y(yaw) * gaze
    }

    // While the body is pinned to the outside of a pier, a moving boom
    // can see an open face until the very tick the boots round the corner.
    // Predict when the hull clears the inner face and ease onto that side.
    fn pier_slide(&self, court: &Court, chase: Chase, back: Vec3, dt: f32) -> Option<Vec3> {
        let last = self.previous_arm?;
        if dt <= 0.0001 || self.boom > 2. * MIN_GAP || back.x.abs().max(back.z.abs()) < 0.9 {
            return None;
        }
        let Chase {
            anchor, clearance, ..
        } = chase;
        let drift = (anchor - last.anchor) / dt;
        let prediction = self.tune.boom.prediction;
        if clearance > -drift.y * prediction {
            return None;
        }
        let (normal, along) = if back.x.abs() > back.z.abs() {
            (Vec3::X * back.x.signum(), Vec3::Z)
        } else {
            (Vec3::Z * back.z.signum(), Vec3::X)
        };
        let landing = anchor.y - clearance;
        let release = -drift.dot(normal);
        let margin = RADIUS - EYE_RADIUS;
        let reach = RADIUS + EYE_RADIUS;
        for post in &court.solids {
            if post.kind != Kind::Pier || post.min.y > landing || post.max.y < landing + MIN_GAP {
                continue;
            }
            // Signed distances to the two faces taken by the swept eye.
            let away = anchor - post.center();
            let half = post.size() * 0.5 + Vec3::splat(EYE_RADIUS);
            let side = along * away.dot(along).signum();
            let inner = -away.dot(normal) - half.dot(normal.abs());
            let outer = away.dot(side) - half.dot(along);
            let sideways = drift.dot(side);
            if !(-margin..reach).contains(&outer)
                || !(-RADIUS..reach).contains(&inner)
                || sideways > 0.
                || (release <= 0. && sideways >= 0.)
                || inner + release * prediction < margin
            {
                continue;
            }
            // Keep a little room beside the lip until the eye can fit
            // beneath the deck. The current sweeps have the final say.
            let fall = clearance / (-drift.y).max(0.1);
            let width = (inner + release * fall).clamp(margin, MIN_GAP);
            let high = (Vec3::Y * MIN_GAP + side * MASK_RADIUS + back * width).normalize();
            let remain = fall.max((margin - inner) / release.max(0.1));
            let progress = dt / (remain - 0.04).max(dt);
            return Some(last.ray.lerp(high, progress).normalize_or(high));
        }
        None
    }

    fn frame(&mut self, court: &Court, chase: Chase, dir: Vec3, dt: f32) -> (Vec3, Vec3) {
        let Chase {
            anchor,
            mask,
            pivot,
            ..
        } = chase;
        // Repainting a paused turn must not spend another frame of recovery.
        if dt == 0.
            && let Some(last) = self.previous_arm
            && last.anchor == anchor
            && last.input == dir
        {
            return (last.eye, last.gaze);
        }
        let back = -dir.with_y(0.).normalize();
        // Start bringing the low arm out of a fast dive before the tip
        // touches the paving. A normal step still follows the actual height.
        let drop = ((-self.drift_y - 4.).max(0.) * 0.05).min(chase.clearance);
        let shoulder = self
            .underpass
            .map_or(Vec3::Y, |path| path.at(anchor.y - drop));
        let clear_eye = |tip: Vec3| {
            court.camera_limit(anchor, tip, EYE_RADIUS) >= 1.
                && court.camera_limit(mask, tip, MASK_RADIUS) >= 1.
        };
        let free = |ray: Vec3| clear_eye(anchor + ray * MIN_GAP);
        // Keep a small horizontal component even straight above the mask.
        let arm = |s: Vec3| (back * 0.051 + s).normalize();
        let room = self.pitch_weight;
        let mut ray = back.lerp(-dir, room * room * (3. - 2. * room)).normalize();
        // A requested pan that just grazes a post can fit beside it.
        // Lifting the eye overhead here would point past the objective.
        let side = if self.shoulder_yaw.is_some() && self.bend > 0. {
            let along = wall_tangent(-dir).normalize_or_zero();
            (along.dot(back) > 0.87 && free(along)).then_some(along)
        } else {
            None
        };
        if let Some(along) = side {
            ray = if free(-dir) {
                -dir
            } else {
                clear_edge(along, -dir, free)
            };
            self.bend = 0.;
        } else if self.bend > 0. {
            let goal = arm(shoulder);
            let turn = Quat::from_rotation_arc(ray, goal);
            ray = Quat::IDENTITY.slerp(turn, (self.bend / self.tune.boom.bend_max).min(1.)) * ray;
        }
        if side.is_none()
            && let Some(slide) = self.pier_slide(court, chase, back, dt)
            && free(slide)
        {
            ray = slide;
        }
        // A hard cut can outrun prediction. Find the closest clear angle
        // between the blocked ray and a tested view along the wall.
        if !free(ray) {
            let slide = wall_tangent(ray);
            let tangent = if slide.length_squared() > 0.90 {
                slide.normalize()
            } else {
                back
            };
            let clear = [back, tangent, arm(shoulder), arm(Vec3::Y), arm(Vec3::NEG_Y)]
                .into_iter()
                .filter(|&v| free(v))
                .max_by(|a, b| a.dot(ray).total_cmp(&b.dot(ray)))
                .or_else(|| {
                    // Halfway up a low arch, neither vertical arm may fit.
                    // Try both sides of the pier and keep the previous side
                    // when the requested view is square to the wall.
                    let from = self.previous_arm.map_or(ray, |last| last.ray);
                    FACE_NORMALS
                        .into_iter()
                        .filter(|&v| free(v))
                        .max_by(|a, b| a.dot(from).total_cmp(&b.dot(from)))
                });
            if let Some(clear) = clear {
                ray = clear_edge(clear, ray, free);
            }
            // Once the requested view is clear, a collision along the
            // old bend must not renew it and pin the eye to the water.
            if self.bend > 0. && ray.dot(arm(shoulder)) > 0. && !free(-dir) {
                self.bend = self
                    .bend
                    .max(back.angle_between(ray).min(self.tune.boom.bend_max));
            }
        }
        if dt > 0.0001
            && let Some(last) = self.previous_arm
        {
            ray = last.limit_turn(dir, ray, dt, free);
            ray = last.limit_horizon(dir, ray, dt, free);
        }
        // Tuck in the look-ahead as the eye approaches the mask. A side
        // view can still be retracting after the straight boom has closed.
        let length = if side.is_some()
            && let Some(last) = self.previous_arm
        {
            self.boom.max(last.eye.distance(last.anchor))
        } else {
            self.boom
        };
        let open = ((length - MIN_GAP) / 1.7).clamp(0., 1.);
        let focus = anchor.lerp(pivot, open * open * (3. - 2. * open));
        // The offset pivot can see around a lip even when the actual mask
        // cannot. Respect both sweeps and drop the offset if it risks fading.
        let desired = focus + ray * self.boom.max(MIN_GAP);
        let clipped = anchor.lerp(desired, court.camera_limit(anchor, desired, EYE_RADIUS));
        let mut eye = mask.lerp(clipped, court.camera_limit(mask, clipped, MASK_RADIUS));
        if eye.distance_squared(anchor) < MIN_GAP * MIN_GAP && free(ray) {
            eye = anchor + ray * MIN_GAP;
        }
        if dt > 0.0001
            && let Some(last) = self.previous_arm
            && let Some(next) = last.ease_cut(anchor, dir, eye, dt, clear_eye)
        {
            eye = next;
            ray = (eye - focus).normalize_or(ray);
        }
        let visible = (eye - focus).dot(ray).max(MIN_GAP);
        if visible + 0.001 < self.boom {
            self.boom = visible;
            self.boom_speed = self.boom_speed.min(0.);
        }
        // Frame the actual correction. The predicted bend can reverse
        // while the eye is still clearing a ledge.
        let bend = (-dir).angle_between(ray).min(self.tune.boom.bend_max);
        // A correction larger than the horizontal part of a nearly
        // vertical arm can flip the horizon as the player turns past it.
        let correction = 0.15 * bend.min(ray.with_y(0.).length());
        let gaze = (-ray + Vec3::Y * 0.055 - back * correction).normalize();
        let gaze = self.shoulder_aim(gaze, dir, side.is_some(), dt);
        if dt > 0.0001 {
            self.previous_arm = Some(PreviousArm {
                anchor,
                input: dir,
                ray,
                eye,
                gaze,
            });
        }
        (eye, gaze)
    }

    pub fn update(&mut self, p: Pose, court: &Court, aspect: f32, dt: f32, steady: bool) -> View {
        let Tuning {
            lens: l,
            distance: d,
            pitch: a,
            follow: f,
            ..
        } = self.tune;
        let fade = |k: f32| 1. - (-k * dt).exp();
        let speed = (p.velocity.length() / l.full_speed).min(1.);
        let flight = p.scatter;
        let lens = if steady {
            l.fov
        } else {
            l.fov + speed * l.speed_widen + flight * l.flight_widen
        };
        self.fov += (lens - self.fov) * fade(l.rate);
        let tilt = if steady {
            0.
        } else {
            (p.velocity.y * a.climb_tilt).clamp(a.tilt_min, a.tilt_max) * flight
        };
        self.offset += (tilt - self.offset) * fade(a.tilt_rate);
        // Looking up before takeoff would drive the eye into the paving
        // and bring the cloak in front of a high gate. Keep room behind
        // the standing mask, then let the arm tilt as the cloak opens.
        let clearance = (p.feet.y - court.floor(p.feet, RADIUS, 0.)).max(0.);
        let low = (1. - clearance / a.low_arm_height).clamp(0., 1.) * (1. - flight);
        if self.previous_arm.is_none() {
            self.low_arm = low;
        } else {
            self.low_arm += (low - self.low_arm) * fade(a.low_arm_rate);
        }
        let pitch =
            (self.elevation + self.framing.tilt + self.offset).clamp(a.view_min, a.view_max);
        let up = (-pitch).max(0.);
        // A soft knee keeps small looks near the horizon one-to-one.
        let relief = self.low_arm * a.low_arm_relief * (up - 0.08 * (up / 0.08).tanh());
        let rot = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-pitch - relief);
        let dir = rot * Vec3::NEG_Z;
        let center = p.center();
        let peek = if steady {
            Vec3::ZERO
        } else {
            p.velocity.with_y(0.) * f.look_ahead
        };
        self.look_ahead = self.look_ahead.lerp(peek, fade(f.look_ahead_rate));
        // Smooth individual steps, with negligible lag on continuous vertical travel.
        self.rise = (self.rise + self.last_height - p.feet.y).clamp(-f.step_limit, f.step_limit)
            * (1. - fade(f.step_rate));
        self.last_height = p.feet.y;
        let follow = f.height + flight * f.flight_height + self.rise;
        let offset = Vec3::Y * follow + self.look_ahead;
        // The pivot probe must be wider than the near-plane probe. Otherwise
        // looking into a pier can place the boom's starting point inside it.
        let pivot = center + offset * court.camera_limit(center, center + offset, 0.24);
        let length = self.distance
            + if steady {
                0.
            } else {
                flight * d.flight + speed * d.speed
            };
        let chase = Chase {
            anchor: p.feet + Vec3::Y * FADE_HEIGHT,
            mask: center + Vec3::Y * (1. - p.scatter) * 0.44,
            pivot,
            clearance,
        };
        self.follow_arm(court, chase, dir, length, dt);
        let (eye, gaze) = self.frame(court, chase, dir, dt);
        let gaze = look_up(eye, gaze, center, chase.mask, up, relief);
        View {
            eye,
            aim: eye + gaze,
            aspect,
            fov: self.fov * PI / 180.,
        }
    }
}

#[cfg(test)]
mod continuity;
#[cfg(test)]
pub(super) use tests::assert_framed;

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::{Flight, Input};
    #[test]
    fn camera_remains_in_front_of_walls_and_below_the_span() {
        let mut g = Flight::default();
        let mut cam = Camera::default();
        g.pose.feet = vec3(0., 0., -1.);
        cam.elevation = 1.2;
        let v = cam.update(g.pose, &g.court, 1.6, 0.016, false);
        assert!(v.eye.y < 4.31 && v.eye.y > 0.);
        g.pose.feet = vec3(0., 0., 30.65);
        cam.elevation = 0.;
        let v = cam.update(g.pose, &g.court, 1.6, 0.016, false);
        assert!(v.eye.z <= 30.81);
        let old = cam.boom;
        g.pose.feet.z = 20.;
        cam.update(g.pose, &g.court, 1.6, 0.016, false);
        assert!(cam.boom > old && cam.boom < 1.);
    }

    pub(in crate::flight) fn assert_framed(view: View, p: Pose, court: &Court) {
        // Match the dancer fade in world.wgsl and the mask anchors at rest and in flight.
        let gap = view.eye.distance(p.feet + Vec3::Y * 1.17);
        let mask = p.feet + Vec3::Y * (1.60 - 0.58 * p.scatter);
        let uv = view.project(mask);
        assert!(
            uv.is_some_and(|u| u.min_element() > 0.15 && u.max_element() < 0.85),
            "mask at {mask:?}, eye {:?}, projection {uv:?}",
            view.eye
        );
        assert!(
            gap >= 1.57,
            "eye {:?} fades the mask at {mask:?}, gap {gap}",
            view.eye
        );
        assert!(
            court.camera_limit(mask, view.eye, 0.13) > 0.999,
            "obstruction between mask {mask:?} and eye {:?}",
            view.eye
        );
    }

    #[test]
    fn tight_shoulders_keep_the_mask_opaque_and_the_heading_level() {
        let court = Court::default();
        for (feet, yaw) in [
            (vec3(0., 0., 30.68), 0.),
            (vec3(7.1, 0., -3.495), 0.),
            (vec3(7.1, 2.46, -3.495), 0.),
            (vec3(5.955, 1.2, -2.), PI * 0.5),
            (vec3(0., 2.46, -2.), 0.),
            (vec3(23.68, 0., 30.68), PI * 0.25),
            (vec3(0., 0., 0.), 0.),
        ] {
            for elevation in [0., -1.11, 1.31] {
                for scatter in [1., 0.] {
                    let mut cam = Camera {
                        yaw,
                        elevation,
                        ..Camera::default()
                    };
                    let mut p = Pose {
                        feet,
                        scatter,
                        ..Pose::default()
                    };
                    for steady in [true, false] {
                        let view = cam.update(p, &court, 1.6, 1. / 60., steady);
                        assert_framed(view, p, &court);
                        let heading = (view.aim - view.eye).with_y(0.).normalize();
                        if feet.z > 20. {
                            assert!(heading.dot(Quat::from_rotation_y(yaw) * Vec3::NEG_Z) > 0.999);
                        }
                        assert_eq!((cam.yaw, cam.elevation), (yaw, elevation));
                        p.velocity = Vec3::X * 19.5;
                    }
                }
            }
        }
    }

    #[test]
    fn strafe_the_rear_pier_then_climb_without_flipping_the_view() {
        let court = Court::default();
        for steady in [false, true] {
            let mut cam = Camera::default();
            let mut p = Pose {
                feet: vec3(1., 0., -3.495),
                scatter: 1.,
                ..Pose::default()
            };
            let mut last = cam.update(p, &court, 1.6, 1. / 120., steady);
            for i in 0..120 {
                let feet = vec3(
                    (1. + i as f32 * 0.16).min(7.1),
                    ((i as f32 - 45.) * 0.114).clamp(0., 2.46),
                    -3.495,
                );
                p.velocity = (feet - p.feet) * 120.;
                p.feet = feet;
                let view = cam.update(p, &court, 1.6, 1. / 120., steady);
                assert_framed(view, p, &court);
                let turn = (view.aim - view.eye).angle_between(last.aim - last.eye);
                assert!(turn < 0.20, "turn {turn} at {i}");
                assert_eq!(cam.yaw, 0.);
                last = view;
            }
        }
    }

    #[test]
    fn orbiting_the_edge_of_the_span_does_not_snap_across_the_horizon() {
        let court = Court::default();
        let p = Pose {
            feet: vec3(7.1, 2.46, -4.5),
            scatter: 1.,
            ..Pose::default()
        };
        for elevation in [-0.5, 1.31] {
            let mut cam = Camera {
                elevation,
                ..Camera::default()
            };
            let mut last = cam.update(p, &court, 1.6, 1. / 60., true);
            for i in 0..96 {
                cam.turn(Vec2::new(PI / 48., 0.));
                let view = cam.update(p, &court, 1.6, 1. / 60., true);
                assert_framed(view, p, &court);
                let turn = (view.aim - view.eye).angle_between(last.aim - last.eye);
                let paused = cam.update(p, &court, 1.6, 0., true);
                assert_eq!(paused.matrix(), view.matrix());
                assert!(turn < 0.26, "turn {turn} at {i}, pitch {elevation}");
                last = view;
            }
        }
    }

    #[test]
    fn an_oblique_orbit_retracts_across_several_frames() {
        let court = Court::default();
        let dt = 1. / 60.;
        // Start with the boom grazing the deck lip, then cross a pier corner
        // at maximum zoom. Keep the lateral look-ahead loaded during both cuts.
        for (feet, elevation, distance, limit) in [
            (vec3(5.955, 1.2, -2.), 0.7, 5.18, 0.8),
            (vec3(8.245, 1., -3.495), 0., 9.5, 1.05),
        ] {
            let p = Pose {
                feet,
                scatter: 1.,
                velocity: Vec3::X * 19.,
                ..Pose::default()
            };
            let mut cam = Camera {
                elevation,
                distance,
                ..Camera::default()
            };
            for _ in 0..34 {
                cam.update(p, &court, 1.6, dt, false);
            }
            let mut last = cam.update(p, &court, 1.6, dt, false);
            let mut jump = 0f32;
            let mut turn = 0f32;
            let mut close = false;
            for _ in 0..96 {
                cam.turn(Vec2::new(PI / 48., 0.));
                let view = cam.update(p, &court, 1.6, dt, false);
                assert_framed(view, p, &court);
                jump = jump.max(view.eye.distance(last.eye));
                turn = turn.max((view.aim - view.eye).angle_between(last.aim - last.eye));
                close |= cam.boom < 3.;
                last = view;
            }
            assert!(
                close && jump < limit && turn < 0.26,
                "at {feet:?}, close {close}, step {jump} m, turn {turn} rad"
            );
        }
    }

    #[test]
    fn turning_away_from_a_wall_returns_to_the_selected_distance() {
        let court = Court::default();
        let p = Pose {
            feet: vec3(0., 0., 30.68),
            scatter: 1.,
            ..Pose::default()
        };
        for lines in [-15., 15.] {
            let mut cam = Camera {
                elevation: 0.,
                ..Camera::default()
            };
            cam.scroll(lines);
            cam.update(p, &court, 1.6, 1. / 60., true);
            cam.turn(Vec2::new(PI, 0.));
            let mut last = cam.boom;
            for i in 0..90 {
                let view = cam.update(p, &court, 1.6, 1. / 60., true);
                assert_framed(view, p, &court);
                let gaze = (view.aim - view.eye).with_y(0.).normalize();
                assert!(gaze.z > 0.999);
                assert!((view.fov.to_degrees() - 55.).abs() < 1e-4);
                assert!(cam.boom >= last - 1e-4 && cam.boom <= cam.distance + 1e-4);
                if i == 0 {
                    assert!(cam.boom < 0.5, "first step {}", cam.boom);
                }
                last = cam.boom;
            }
            assert!((last - cam.distance).abs() < 1e-3);
        }
    }

    #[test]
    fn reversing_lift_does_not_take_over_aim_or_zoom() {
        let court = Court::default();
        let mut cam = Camera::default();
        let mut p = Pose {
            feet: vec3(0., 8., 10.),
            scatter: 1.,
            ..Pose::default()
        };
        let mut tilt = [0.; 2];
        for (i, lift) in [13.8, -19.5].into_iter().enumerate() {
            p.velocity = vec3(0., lift, -18.);
            for _ in 0..90 {
                let view = cam.update(p, &court, 1.6, 1. / 120., false);
                assert!(view.fov.to_degrees() <= 60.);
                assert_framed(view, p, &court);
                tilt[i] = (view.aim - view.eye).normalize().y.asin();
            }
        }
        assert!((tilt[0] - tilt[1]).abs() < 0.16);
        cam.turn(Vec2::new(PI, 0.4));
        let v = cam.update(p, &court, 1.6, 0., false);
        assert!((v.aim - v.eye).z > 0.79 && (v.aim - v.eye).y < -0.38);
        assert_eq!(cam.distance, Camera::default().distance);
    }

    #[test]
    fn orbit_in_flight_is_finite_with_a_stable_horizon() {
        let mut g = Flight::default();
        let mut cam = Camera::default();
        for i in 0..900 {
            cam.turn(Vec2::new(0.031, 0.04 * (i as f32 * 0.05).sin()));
            g.step(Input {
                yaw: cam.yaw,
                held: true,
                launch: i == 0,
                movement: Vec2::Y,
                lift: (i as f32 * 0.018).cos(),
                ..Input::default()
            });
            let v = cam.update(g.pose, &g.court, 1.5, 1. / 120., false);
            assert!(v.matrix().is_finite() && v.eye.y >= 0.13);
            assert!(
                g.court
                    .solids
                    .iter()
                    .all(|&s| !s.over(v.eye, 0.) || v.eye.y >= s.max.y || v.eye.y <= s.min.y)
            );
        }
    }

    #[test]
    fn bank_reversal_clears_the_old_camera_lead_within_sixty_ms() {
        let mut g = Flight::default();
        g.pose.feet.y = 5.;
        g.pose.scatter = 1.;
        for hz in [60, 120] {
            let mut camera = Camera::default();
            let dt = 1. / hz as f32;
            g.pose.velocity = Vec3::X * 18.;
            for _ in 0..hz {
                camera.update(g.pose, &g.court, 1.6, dt, false);
            }
            assert!(camera.look_ahead.x > 0.3);
            g.pose.velocity = -g.pose.velocity;
            for _ in 0..(hz * 60 / 1000) {
                camera.update(g.pose, &g.court, 1.6, dt, false);
            }
            assert!(camera.look_ahead.x < 0., "{hz} Hz: {:?}", camera.look_ahead);
        }
    }

    #[test]
    fn flying_forward_keeps_all_three_group_centers_in_frame() {
        for steady in [false, true] {
            let mut g = Flight::default();
            let mut cam = Camera::default();
            for i in 0..234 {
                g.step(Input {
                    launch: i == 0,
                    held: true,
                    movement: Vec2::Y,
                    ..Input::default()
                });
                let v = cam.update(g.pose, &g.court, 16. / 10., 1. / 120., steady);
                for (group, point) in g.pose.flock.into_iter().enumerate() {
                    let uv = v.project(point);
                    assert!(
                        uv.is_some_and(|u| u.min_element() > 0.04 && u.max_element() < 0.96),
                        "group {group}, step {i}, steady {steady}, projection {uv:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn leaning_into_a_pier_keeps_the_view_open_behind() {
        let mut g = Flight::default();
        let mut cam = Camera::default();
        // Lean toward a pier while looking at it, with open space behind.
        g.pose.feet = vec3(7.1, 0., -0.49);
        g.pose.velocity = Vec3::NEG_Z * 16.;
        for _ in 0..25 {
            cam.update(g.pose, &g.court, 16. / 10., 1. / 120., false);
        }
        assert!(cam.boom > 4., "open boom {}", cam.boom);
    }

    #[test]
    fn the_rear_group_is_visible_through_a_climb_and_dive() {
        let mut g = Flight::default();
        let mut cam = Camera::default();
        // Room for a dive on the far side of the bridge.
        let mut count = [0; 3];
        for i in 0..224 {
            g.step(Input {
                launch: i == 0,
                held: i < 196,
                movement: Vec2::Y,
                lift: if i < 70 {
                    1.
                } else if (155..196).contains(&i) {
                    -1.
                } else {
                    0.
                },
                ..Input::default()
            });
            let view = cam.update(g.pose, &g.court, 16. / 10., 1. / 120., false);
            let uv = view.project(g.pose.flock[2]);
            if uv.is_some_and(|u| u.min_element() > 0.02 && u.max_element() < 0.98) {
                count[if i < 70 {
                    0
                } else if i < 196 {
                    1
                } else {
                    2
                }] += 1;
            }
        }
        assert!(
            count[0] >= 62 && count[1] >= 112 && count[2] >= 22,
            "visible {count:?}"
        );
    }

    #[test]
    fn passing_a_pier_does_not_teleport_the_lens() {
        for orbit in [false, true] {
            let mut g = Flight::default();
            let mut cam = Camera::default();
            g.pose.feet = if orbit {
                vec3(4.6, 0., -5.)
            } else {
                vec3(0., 0., -5.)
            };
            let mut last = cam.update(g.pose, &g.court, 1.6, 1. / 120., false);
            let mut closest = f32::MAX;
            let mut worst = 0.0f32;
            for _ in 0..150 {
                if orbit {
                    cam.turn(Vec2::new(-0.013, 0.));
                } else {
                    g.step(Input {
                        movement: Vec2::X,
                        ..Input::default()
                    });
                }
                let view = cam.update(g.pose, &g.court, 1.6, 1. / 120., false);
                closest = closest.min(cam.boom);
                worst = worst.max(view.eye.distance(last.eye));
                assert!(g.court.solids.iter().all(|&s| !s.over(view.eye, 0.12)
                    || view.eye.y > s.max.y + 0.12
                    || view.eye.y < s.min.y - 0.12));
                last = view;
            }
            assert!(closest < 3.4, "no obstruction in this test {closest}");
            assert!(worst < 0.39, "orbit {orbit} cut {worst}m in a single step");
        }
    }
}

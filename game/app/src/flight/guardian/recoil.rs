//! The hanging shell, clapper and paper share a contact clock. Sample
//! their response analytically so pausing or replaying cannot add energy.
use super::{BELL_Z, Gesture, Ink, beat, ease, rot_xz};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Default)]
pub(super) struct Recoil {
    age: f32,
    side: f32,
    rescue: bool,
    strength: f32,
}

impl Recoil {
    // The hoof finishes the arrested step as the yoke starts to rise.
    // Keep the slower turn of the chest independent of this landing.
    pub(super) fn raised(age: f32) -> f32 {
        1. - ease(age / 0.12)
    }

    // A full interrupt lands on the last arrival, independently of the
    // first ring. The weight rolls onto the front feet before the head
    // rises and the pinned charge gives way to the turn.
    pub(super) fn stop(t: f32) -> f32 {
        // Catch the weight before pushing back up. Keep the chin high for
        // a moment so the change of direction reads between the two beats.
        -0.55 * beat(t, 0., 0.12) + ease((t - 0.12) / 0.14) * (1. - ease((t - 0.33) / 0.22))
            - 0.12 * beat(t, 0.55, 0.19)
    }

    pub(super) fn at(age: f32, side: f32, rescue: bool, quiet: bool) -> Self {
        if !(0.0..0.84).contains(&age) {
            return Self::default();
        }
        Self {
            age,
            side,
            rescue,
            strength: if quiet { 0.52 } else { 1. },
        }
    }

    pub(super) fn on(self, side: f32) -> Self {
        if self.side == side {
            self
        } else {
            Self::default()
        }
    }

    // Short, underdamped responses. End the tail at rest before the
    // ceremony brings the bells together for the shared bow.
    fn wave(self, rate: f32, damping: f32) -> f32 {
        let end = 1. - ease((self.age - 0.54) / 0.30);
        (rate * self.age).sin() * (-damping * self.age).exp() * self.strength * end
    }

    fn axis(self) -> Vec3 {
        // A sleeve cuts out across the bronze. The flock carries the
        // shoulder further back, leaving room for the mask to clear it.
        if self.rescue {
            Vec3::new(0.6, 0., self.side * 0.8)
        } else {
            Vec3::new(0.8, 0., self.side * 0.6)
        }
    }

    fn swing(self) -> f32 {
        if self.rescue {
            0.54 * self.wave(22., 6.8)
        } else {
            0.72 * self.wave(17., 4.8)
        }
    }

    pub(super) fn shell(self) -> Quat {
        if self.strength == 0. {
            return Quat::IDENTITY;
        }
        Quat::from_axis_angle(self.axis(), self.swing())
    }

    pub(super) fn tongue(self) -> Quat {
        if self.strength == 0. {
            return Quat::IDENTITY;
        }
        let trailing = -1.45 * self.swing() - 0.32 * self.wave(31., 4.1);
        Quat::from_axis_angle(self.axis(), trailing)
    }

    pub(super) fn silk(self, distance: f32) -> f32 {
        let t = self.age - 0.11 * distance;
        let flick = beat(t, 0., 0.145) - 0.45 * beat(t, 0.145, 0.22);
        self.strength * flick * if self.rescue { 0.30 } else { 0.48 }
    }

    // A line of reflected light runs from the lettered waist to the lip
    // and up to the crown. It only affects metal above the dark throat.
    pub(super) fn burnished(self, ink: Ink, depth: f32) -> Ink {
        if self.strength == 0. || self.age > 0.34 {
            return ink;
        }
        let time = self.age - (depth - 0.82).abs() * 0.17;
        let pulse = ease(1. + time / 0.04) * (1. - ease(time / 0.19));
        ink.glow(ink.g + self.strength * pulse * 0.91)
    }

    // Carry the reflection from the hinge into the shoulder in sequence.
    // It belongs to the struck side, including after the target changes.
    pub(super) fn yoke(self, ink: Ink, distance: f32) -> Ink {
        if self.strength == 0. {
            return ink;
        }
        let travel = if self.rescue { 0.085 } else { 0.16 };
        let pulse = beat(self.age, 0.03 + distance * travel, 0.16);
        ink.glow(ink.g + self.strength * pulse * 1.24)
    }

    // The yoke compresses a beat after the bell. Rotate around the ribs
    // above the planted hooves. Their ankle targets and the gait are kept.
    pub(super) fn transfer(self, pose: &mut Gesture) {
        if self.strength == 0. {
            return;
        }
        let t = self.age;
        let dip = self.strength
            * if self.rescue {
                0.42 * beat(t, 0.012, 0.18) - 0.12 * beat(t, 0.192, 0.19)
            } else {
                ease((t - 0.012) / 0.09) * (1. - ease((t - 0.14) / 0.14))
                    - 0.31 * beat(t, 0.28, 0.32)
            };
        let center = Vec3::new(0., 2.7, BELL_Z);
        pose.torso = pose
            .torso
            .pivot(center, rot_xz(0.033 * dip, 0.064 * self.side * dip));
        pose.torso.t += Vec3::new(-0.062 * self.side, -0.082, -0.057) * dip;
        // Track the passing sleeve with a short sideways glance. A full
        // return instead drives the muzzle down, away from the struck side.
        let head = self.strength * (beat(t, 0.034, 0.23) - 0.31 * beat(t, 0.264, 0.34));
        if self.rescue {
            pose.yaw += self.side * 0.19 * head;
            pose.nod -= 0.068 * head;
        } else {
            // Reserve the deeper bow for a flock hit at full motion.
            let head = if self.strength < 1. {
                head
            } else {
                1.24 * head
            };
            pose.yaw -= self.side * 0.125 * head;
            pose.nod += 0.15 * head;
        }
        pose.flinch = pose.flinch.max(0.76 * dip);
        pose.cloth += 0.42 * self.silk(0.65);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Answer, BRONZE, Drill, GOLD_HI, Phase, WINDUP};
    use super::*;
    use cf_gameplay::flight::DT;

    #[test]
    fn the_flock_loads_the_shoulder_but_a_sleeve_turns_the_head() {
        for side in [-1., 1.] {
            for quiet in [false, true] {
                let at = |rescue| {
                    let mut pose = Gesture::default();
                    Recoil::at(0.132, side, rescue, quiet).transfer(&mut pose);
                    pose
                };
                let ring = at(false);
                let sleeve = at(true);
                assert!(ring.nod > 0.063 && ring.yaw * side < -0.04);
                assert!(sleeve.nod < 0. && sleeve.yaw * side > 0.037);
                assert!(ring.torso.t.y < sleeve.torso.t.y);
            }
        }
    }

    #[test]
    fn the_waist_answers_first_then_the_rim_and_the_shoulder() {
        let pulse = |t| Recoil::at(t, 1., false, false);
        let waist = pulse(0.);
        let rim = pulse(0.05);
        assert!(waist.burnished(BRONZE, 0.82).g > 0.7);
        assert!(rim.burnished(GOLD_HI, 1.07).g > waist.burnished(GOLD_HI, 1.07).g);
        assert_eq!(pulse(0.5).burnished(BRONZE, 0.82).g, BRONZE.g);
        let mut pose = Gesture::default();
        waist.transfer(&mut pose);
        assert_eq!(pose.torso.t, Vec3::ZERO);
        pulse(0.125).transfer(&mut pose);
        assert!(pose.nod > 0.05);
        for side in [-1., 1.] {
            for row in 0..3 {
                assert_eq!(pose.ankle(row, side), Gesture::default().ankle(row, side));
            }
        }
    }

    #[test]
    fn the_six_legs_take_the_load_before_an_interrupt_raises_the_head() {
        let mut d = Drill::default();
        d.phase = Phase::Recover;
        d.answer = Answer::Interrupt;
        d.interrupted_at = WINDUP;
        let start = Gesture::exchange(&d);
        d.time = 0.05;
        let low = Gesture::exchange(&d);
        d.time = 0.25;
        let high = Gesture::exchange(&d);
        assert!(low.nod > start.nod + 0.03 && high.nod < start.nod - 0.13);
        for side in [-1., 1.] {
            for row in 0..3 {
                assert_eq!(low.ankle(row, side), start.ankle(row, side));
                assert_eq!(high.ankle(row, side), start.ankle(row, side));
            }
        }
    }

    #[test]
    fn the_shell_rebounds_once_before_the_tongue_settles() {
        for side in [-1., 1.] {
            for rescue in [true, false] {
                let mut last = Vec3::NEG_Y;
                let mut forward = 0_f32;
                let mut reverse = 0_f32;
                for tick in 0..=106 {
                    let t = tick as f32 * DT;
                    let hit = Recoil::at(t, side, rescue, false);
                    let quiet = Recoil::at(t, side, rescue, true);
                    let hanging = hit.shell() * Vec3::NEG_Y;
                    let tongue = hit.shell() * hit.tongue() * Vec3::NEG_Y;
                    assert!(hanging.distance(last) < 0.11 && tongue.y < -0.78);
                    assert!(quiet.swing().abs() <= 0.53 * hit.swing().abs());
                    if tick == 6 {
                        assert!(hanging.x * side > 0.22 && tongue.x * side < -0.10);
                    }
                    forward = forward.max(hit.swing());
                    reverse = reverse.min(hit.swing());
                    last = hanging;
                }
                assert_eq!(last, Vec3::NEG_Y);
                let range = if rescue { 0.31..0.39 } else { 0.45..0.55 };
                assert!(range.contains(&forward) && reverse < -0.11);
            }
        }
    }
}

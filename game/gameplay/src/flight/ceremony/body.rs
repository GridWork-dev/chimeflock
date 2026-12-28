//! A rounded flank around the ribs and the three pairs of legs. Bells,
//! horns and cloth remain clear for the player to brush on the way past.
use super::CHARGE_HEIGHT;
use crate::flight::{BODY, DT, Flight, Form, RADIUS};
use glam::{Quat, Vec3};

impl Flight {
    /// Share this contact between the ceremony and the moving procession.
    /// Only the gathered body occupies the ground. A spirit can slip through
    /// and its trailing groups can finish their own paths.
    pub(in crate::flight) fn skirt_ox(&mut self, origin: Vec3, yaw: f32) {
        if !matches!(self.form, Form::Gathered) || self.pose.feet.y >= CHARGE_HEIGHT {
            return;
        }
        let p = &mut self.pose;
        // The spine runs towards the muzzle in local +Z. Keep the chest
        // just behind the front of the rush so a real charge can still hit.
        let axis = Quat::from_rotation_y(yaw) * Vec3::Z;
        let delta = (p.feet - origin).with_y(0.);
        let offset = delta - axis * delta.dot(axis).clamp(-1.1, 0.98);
        // The widest rib is 1.68 m from the spine.
        let distance = offset.length();
        let depth = 1.68 + RADIUS - distance;
        if depth <= 0. {
            return;
        }
        let normal = if distance < 0.001 {
            // A return on the spine can be exactly equidistant from
            // the two flanks. Carry it out on its current heading.
            let side = Vec3::Y.cross(axis);
            side * p.velocity.dot(side).signum()
        } else {
            offset / distance
        };
        // Limit each correction while gathering inside the body, and leave
        // room for harder obstacles such as the moving cart.
        let next = p.feet + normal * depth.min(14. * DT);
        if self.court.solids.iter().any(|s| s.blocks(next, BODY)) {
            return;
        }
        p.feet = next;
        p.flock = [p.center(); 3];
        let inward = -p.velocity.dot(normal);
        if inward > 0. {
            // Continue along the side already chosen by the approach. A
            // head-on run loses a little pace, a glancing pass keeps it.
            let tangent = Vec3::Y.cross(normal);
            let along = p.velocity.dot(tangent);
            let glide = along.hypot(0.72 * inward).copysign(along);
            p.velocity = (tangent * glide).with_y(p.velocity.y);
        }
    }
}

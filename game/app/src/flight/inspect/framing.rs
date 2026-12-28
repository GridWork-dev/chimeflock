//! Fit a follow shot around the controls without moving the eye through the
//! scenery or feeding the adjusted lens back to the replay pilot.
use super::{Inspection, Pose, Subject, Vec2, Vec3, View, story};
use crate::flight::{
    folio::extent,
    gallery::{Gallery, Layout},
};

pub(super) struct Framing {
    scale: f32,
    offset: Vec2,
    tilt: f32,
    aspect: f32,
    open: bool,
    tick: u16,
}

impl Framing {
    fn new(study: &Inspection, view: View, open: bool, feet: Vec3) -> Self {
        let size = extent(view.aspect);
        let area = Layout::new(size).stage(open);
        // Story shots and replays already expand vertically on narrow
        // displays. Fit their original 16:9 composition only once.
        let mut printed = size;
        if study.reel.is_some() || study.night.is_some() {
            printed.y = size.y.min(size.x / story::ASPECT);
        }
        let scale = (area.size / printed).min_element();
        let lens = (view.fov * 0.5).tan() / scale;
        let mut offset = (area.center() * 2. - size) * lens / size.y;
        // Turning toward the index stretches the opposite edge. Leave
        // room there for a caller on the right of a paired shot.
        offset.x *= 0.72;
        let mut fit = Self {
            scale,
            offset,
            tilt: 0.,
            aspect: view.aspect,
            open,
            tick: study.tick,
        };

        // Only the input replays follow a pilot. A close-up of the mask,
        // for instance, must never pull back to include the feet.
        if study.reel.is_none() {
            return fit;
        }
        // A landing can extend below the original composition. Measure
        // from the new sight line and leave a shoe's width above the rail.
        let sight = fit.direction(view);
        let right = sight.cross(Vec3::Y).normalize_or_zero();
        let foot = feet - view.eye;
        let angle = foot.dot(sight.cross(right)).atan2(foot.dot(sight));
        let margin = area.at.y + area.size.y - 24.;
        let edge = (lens * (2. * margin / size.y - 1.)).atan();
        fit.tilt = (angle - edge).max(0.);
        fit
    }

    fn direction(&self, view: View) -> Vec3 {
        let ray = (view.aim - view.eye).normalize_or_zero();
        let right = ray.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(ray);
        (ray + up * self.offset.y - right * self.offset.x).normalize_or_zero()
    }

    fn apply(&self, mut view: View) -> View {
        let sight = self.direction(view);
        let right = sight.cross(Vec3::Y).normalize_or_zero();
        let (sin, cos) = self.tilt.sin_cos();
        let ray = sight * cos + sight.cross(right) * sin;
        view.aim = view.eye + ray * view.aim.distance(view.eye);
        view.fov = 2. * ((view.fov * 0.5).tan() / self.scale).atan();
        view
    }
}

impl Inspection {
    pub fn frame(&mut self, aspect: f32, gallery: &Gallery, hidden: bool) -> (Pose, View) {
        let pose = self.pose();
        let view = self.view(aspect);
        // The first drag starts on the last displayed lens. Once detached,
        // neither folding the list nor exposing a clean frame steers it.
        if self.following() {
            self.framing = (!hidden && self.subject != Subject::Moment)
                .then(|| Framing::new(self, view, gallery.open, pose.feet));
        } else if let Some(mut fit) = self.framing.take() {
            // A resize changes the safe area. Keep the player's arm and
            // replace only the projection fitted to the old viewport.
            if fit.aspect != aspect {
                let resized = Framing::new(self, view, fit.open, pose.feet);
                fit.aspect = aspect;
                fit.scale = resized.scale;
                fit.offset = resized.offset;
            }
            // Ease off the landing correction as the take moves on. One
            // frame step makes one small adjustment, a long scrub clears
            // it, and a redraw at the same tick never drifts.
            let elapsed = f32::from(self.tick.abs_diff(fit.tick)) / super::HZ;
            fit.tilt = (fit.tilt - 0.12 * elapsed).max(0.);
            fit.tick = self.tick;
            self.framing = Some(fit);
        }
        (
            pose,
            self.framing.as_ref().map_or(view, |fit| fit.apply(view)),
        )
    }
}

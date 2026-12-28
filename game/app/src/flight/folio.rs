//! The adventure journal owns its drafts and camera. Opening it never builds
//! a second live journey or advances the host to get a moving illustration.
use cf_gameplay::flight::Species;
mod controls;
mod layout;
mod routes;
#[cfg(test)]
mod tests;
#[cfg(feature = "dev-viewer")]
use super::inspect::Subject;
use super::{camera::View, panel::Panel, session::Session};
use cf_gameplay::flight::{
    Pose,
    journey::{Chapter, Lead, Outfit, Place, Progress},
};
use glam::{Vec2, Vec3, vec3};
pub(super) use layout::{Layout, extent};
pub(super) use routes::{current_action, destination, passage};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Map,
    Quests,
    Wardrobe,
    Colony,
    Techniques,
}
impl Page {
    pub const ALL: [Self; 5] = [
        Self::Map,
        Self::Quests,
        Self::Wardrobe,
        Self::Colony,
        Self::Techniques,
    ];
    pub fn name(self) -> &'static str {
        ["Map", "Quests", "Wardrobe", "Colony", "Techniques"][self as usize]
    }
}
pub(super) const PLACES: [Place; 6] = [
    Place::Aviary,
    Place::Street,
    Place::Square,
    Place::Garden,
    Place::Canal,
    Place::Opera,
];

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(super) enum Hit {
    Tab(Page),
    Close,
    Row(usize),
    Node(Place),
    Change(usize, i32),
    Apply,
    Undo,
    #[cfg(feature = "dev-viewer")]
    Watch,
    Turn(i32),
    Preview,
    Pose,
}
#[derive(Default)]
pub(super) struct Folio {
    pub page: Page,
    pub row: usize,
    pub over: Option<Hit>,
    pub outfit: Outfit,
    pub groups: [Species; 3],
    pub tight: bool,
    pub flying: bool,
    pub note: Option<&'static str>,
    pub revision: u32,
    source: Option<usize>,
    drag: Option<Vec2>,
    inspection: Vec2,
    angle: f32,
    zoom: f32,
    time: f32,
}

pub(super) fn quests(p: Progress) -> impl Iterator<Item = Lead> {
    Lead::ALL.into_iter().filter(move |l| l.known(p))
}
/// The sisters are home and the square has yet to dance. Until it does,
/// the story still has somewhere to go.
pub(super) fn dance_due(p: Progress) -> bool {
    p.outing.chapter == Chapter::Home && !p.outing.danced
}
/// Everything the journal can call done. The rules complete the ferry
/// errand when the sisters land. The story itself ends with the dance.
pub(super) fn done(p: Progress, lead: Lead) -> bool {
    lead.complete(p) && !(lead == Lead::Story && dance_due(p))
}
// Story stays in the save as the default pin even after the last dance.
pub(super) fn tracked_quest(p: Progress) -> Option<Lead> {
    let pin = p.outing.pin;
    (!done(p, pin)).then_some(pin)
}
pub(super) fn title(p: Progress, lead: Lead) -> &'static str {
    match lead {
        Lead::Story if !p.finished => "The first night",
        Lead::Story => "A promise at the ferry",
        Lead::Carp => "The wind carp",
        Lead::Song => "The river's refrain",
        Lead::Fish => "A fish of paper",
        Lead::Roof => "Above the awnings",
        Lead::Weaver => "The awning weaver",
        Lead::Score => "The missing score",
        Lead::Secret => "Behind the glass",
        Lead::Ox => "A second bow",
        Lead::Race => "The rain gallery",
        Lead::Silk => "A stitch in the air",
        Lead::Encore => "The sisters trade places",
    }
}

impl Folio {
    pub fn rows(&self, p: Progress) -> usize {
        match self.page {
            Page::Map => PLACES.len(),
            Page::Quests => quests(p).count(),
            Page::Wardrobe => 4,
            Page::Colony => 3,
            Page::Techniques => 6,
        }
    }
    pub fn lead(&self, p: Progress) -> Lead {
        quests(p).nth(self.row).unwrap_or_default()
    }
    pub fn district(&self) -> Place {
        PLACES.get(self.row).copied().unwrap_or_default()
    }
    pub fn garment(&self, row: usize) -> u8 {
        let o = self.outfit;
        [o.mask, o.mantle, o.sash, o.dye]
            .get(row)
            .copied()
            .unwrap_or_default()
    }
    pub fn changed(&self, p: Progress) -> bool {
        self.changed_on(self.page, p)
    }
    // A different view can be reset, but it never counts as an outfit
    // draft or a reason to warn about closing the journal.
    pub fn can_undo(&self, p: Progress) -> bool {
        self.changed(p)
            || self.page == Page::Wardrobe && (self.flying || self.angle != 0. || self.zoom != 0.)
    }
    pub fn changed_on(&self, page: Page, p: Progress) -> bool {
        match page {
            Page::Wardrobe => self.outfit != p.outing.outfit,
            Page::Colony => self.groups != p.groups,
            Page::Techniques => self.tight != p.outing.tight,
            _ => false,
        }
    }
    pub fn editable(&self, row: usize, p: Progress, can_fit: bool) -> bool {
        match self.page {
            Page::Wardrobe => (1..=2).any(|v| Outfit::available(p, row, v)),
            Page::Colony => can_fit,
            Page::Techniques => row == 4 && p.outing.curve && p.place == Place::Aviary,
            _ => false,
        }
    }
    pub fn preparing(&self, p: Progress) -> bool {
        self.page == Page::Techniques
            && (self.row == 4 || self.changed(p))
            && p.outing.curve
            && p.place == Place::Aviary
    }
    #[cfg(feature = "dev-viewer")]
    pub fn watch(&self, p: Progress) -> Option<Subject> {
        if self.page != Page::Techniques {
            return None;
        }
        match self.row {
            2 => Some(Subject::Sleeve),
            3 => Some(Subject::Feint),
            // The carp teaches the wide arc. A tight variation has no take.
            4 if p.outing.curve && !self.tight => Some(Subject::RiverBend),
            _ => None,
        }
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn release(&mut self) {
        self.drag = None;
        self.over = None;
    }
    fn tab(&mut self, page: Page, p: Progress) {
        self.inspection = Vec2::ZERO;
        self.page = page;
        self.row = match page {
            Page::Map => p.place as usize,
            Page::Quests => quests(p)
                .position(|l| l == p.outing.pin)
                .unwrap_or_default(),
            Page::Techniques if p.outing.curve => 4,
            _ => 0,
        };
        self.release();
        self.note = None;
    }
}

impl Session {
    pub(super) fn journal_open(&self) -> bool {
        self.panel == Panel::Journal && self.menu.is_some()
    }
    pub(super) fn open_journal(&mut self) {
        if self.root_panel() != Panel::Journey
            || self.viewing()
            || self.binding.is_some()
            || self.transition_committed()
            || self.menu.is_some() && self.panel != Panel::Journey
        {
            return;
        }
        let Some(p) = self.night.as_ref().map(|n| n.progress) else {
            return;
        };
        let source = self.menu;
        let page = self.folio.page;
        // The host suspends cursor capture while a menu is open. Keep the
        // requested capture, movement and hover exactly as ordinary pause
        // does. Key-ups still apply, but menu presses never enter gameplay.
        self.pause(true);
        self.panel = Panel::Journal;
        self.folio = Folio {
            source,
            outfit: p.outing.outfit,
            groups: p.groups,
            tight: p.outing.tight,
            ..Default::default()
        };
        self.folio.tab(page, p);
    }
    pub(super) fn close_journal(&mut self) {
        self.stop_fitting();
        self.folio.release();
        if let Some(row) = self.folio.source.take() {
            self.panel = Panel::Journey;
            self.menu = Some(row);
        } else {
            self.pause(false);
        }
    }
    pub(super) fn stop_fitting(&mut self) {
        self.folio.inspection = Vec2::ZERO;
    }
    pub(super) fn fitting_motion(&self) -> bool {
        self.fitting().is_some() && self.folio.inspection != Vec2::ZERO
    }
    fn fitting_zoom(&self, steps: f32) -> f32 {
        (self.folio.zoom + steps * 0.25).clamp(-1., 1.8)
    }
    pub(super) fn fitting_needs_frame(&self) -> bool {
        let rate = self.folio.inspection;
        self.fitting_motion() && (rate.x != 0. || self.fitting_zoom(rate.y) != self.folio.zoom)
    }
    pub(super) fn inspect_fitting(&mut self, rate: Vec2) {
        self.folio.inspection = rate;
        if rate != Vec2::ZERO {
            self.folio.release();
            self.pad = true;
        }
    }
    pub(super) fn fitting(&self) -> Option<Outfit> {
        (self.journal_open() && self.folio.page == Page::Wardrobe).then_some(self.folio.outfit)
    }
    pub(super) fn journal_view(&mut self, dt: f32, aspect: f32) -> (Pose, View) {
        if self.fitting().is_none() {
            let pose = self.game.interpolated(self.debt as f32);
            let mut view = self.presented.unwrap_or_else(|| {
                self.camera
                    .clone()
                    .update(pose, &self.game.court, aspect, 0., true)
            });
            view.aspect = aspect;
            return (pose, view);
        }
        let motion = self.folio.inspection * dt;
        self.book_zoom(motion.y * 7.);
        let f = &mut self.folio;
        f.angle += motion.x * 3.1;
        if !self.options.steady {
            f.time += dt;
        }
        let mut p = Pose {
            feet: Vec3::ZERO,
            time: f.time,
            home: [true; 3],
            yaw: f.angle + 0.21,
            ..Default::default()
        };
        let size = layout::extent(aspect);
        let area = Layout::new(size);
        // The spread stays 500 units high in a tall window. Allow for the
        // sash swinging toward the lens without changing zoom as it turns.
        let stand = 3.62 * size.y / 720. + 0.96;
        let mut target = vec3(0., 0.91, 0.);
        let mut eye = vec3(0., 1.19, -stand);
        if f.flying {
            p.pitch = 0.11;
            p.airborne = 1.;
            p.bank = 0.34;
            p.scatter = 0.93;
            p.gait_speed = 17.;
            p.yaw += 2.93;
            // Rotate around the middle of the spread. The trailing silk
            // travels much farther than the mask, especially on a side view.
            p.feet = Vec3::Y * 0.13 - glam::Quat::from_rotation_y(p.yaw) * Vec3::Z * 0.95;
            target.y = 0.76;
            let distance = 5.05_f32.max(4.96 * size.y / area.span.x);
            eye = target + vec3(0., 0.24, -1.) * distance;
        }
        // A closer inspection should keep the worn mask in frame. Leave
        // the flight spread centred on the extended mantle instead.
        if !f.flying {
            target.y += f.zoom.max(0.) * 0.18;
            eye.y += f.zoom.max(0.) * 0.13;
        }
        let fov = (43. - f.zoom * 6.5).to_radians();
        // Translate the complete camera rig to frame the mask at the centre
        // of the illustration without turning it away from the viewer.
        let panel_center = area.art.x + 0.5 * area.span.x;
        let offset =
            (panel_center - size.x * 0.5) / size.y * 2. * (fov * 0.5).tan() * eye.distance(target);
        target.x = offset;
        eye.x = offset;
        (
            p,
            View {
                eye,
                aim: target,
                fov,
                aspect,
            },
        )
    }
}

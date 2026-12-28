//! Native UI coordinates are shared by rendering and hit testing, including
//! the six landmarks in the print. Extra height is kept outside the spread.
use super::{Folio, Hit, Page, Progress};
use crate::flight::hud::{atlas, inside};
use glam::{Vec2, vec2};

pub(in crate::flight) fn extent(aspect: f32) -> Vec2 {
    vec2((720. * aspect).max(960.), (960. / aspect).max(720.))
}

#[derive(Clone, Copy, Debug)]
pub(in crate::flight) struct Layout {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub rail: f32,
    pub art: Vec2,
    pub span: Vec2,
}
impl Layout {
    pub fn new(size: Vec2) -> Self {
        let w = size.x.min(1500.) - 70.;
        let x = (size.x - w) * 0.5;
        let y = (size.y - 672.) * 0.5;
        let rail = (w * 0.314).clamp(318., 396.);
        let split = rail + 40.;
        Self {
            x,
            y,
            w,
            rail,
            art: vec2(x + split, y + 95.),
            span: vec2(w - split, 500.),
        }
    }
    pub fn tab(&self, page: Page) -> (f32, f32) {
        let step = (self.w - 122.) / 5.;
        (self.x + page as usize as f32 * step, step - 6.)
    }
    pub fn navigation(&self) -> impl Iterator<Item = (Hit, Vec2, Vec2)> {
        let top = self.y + 12.;
        let tabs = Page::ALL.into_iter().map(move |page| {
            let (left, width) = self.tab(page);
            (Hit::Tab(page), vec2(left, top), vec2(width, 48.))
        });
        let close = (
            Hit::Close,
            vec2(self.x + self.w - 114., top),
            vec2(114., 48.),
        );
        tabs.chain(std::iter::once(close))
    }
    pub fn step(page: Page) -> f32 {
        match page {
            Page::Map => 44.,
            Page::Quests => 30.,
            Page::Wardrobe => 71.,
            Page::Colony => 82.,
            Page::Techniques => 56.,
        }
    }
    pub fn row(&self, page: Page, index: usize) -> f32 {
        let top = if page == Page::Quests { 128. } else { 162. };
        self.y + top + Self::step(page) * index as f32
    }
    pub fn row_area(&self, page: Page, index: usize) -> (Vec2, Vec2) {
        let inset = if page == Page::Quests { 0.75 } else { 2. };
        let at = vec2(self.x, self.row(page, index) + inset);
        (at, vec2(self.rail, Self::step(page) - 2. * inset))
    }
    // Both the ink and the mouse use these same rectangles. A gap is
    // deliberately inert, especially between committing and undoing.
    pub fn actions(&self, can_undo: bool) -> impl Iterator<Item = (Hit, Vec2, Vec2)> {
        let apply = vec2(self.x, self.y + 548.);
        let undo = apply + Vec2::X * (self.rail - 82.);
        // Undo vanishes after its first click. Leave its slot empty so
        // another click here can never turn into Apply.
        let wide = self.rail - 88.;
        std::iter::once((Hit::Apply, apply, vec2(wide, 48.))).chain(can_undo.then_some((
            Hit::Undo,
            undo,
            vec2(82., 48.),
        )))
    }
    pub const ADJUSTER_RADIUS: f32 = 17.;
    pub fn adjusters(&self, page: Page, row: usize) -> [(i32, Vec2); 2] {
        let right = self.x + self.rail;
        let y = self.row(page, row) + Self::step(page) * 0.5;
        [(-1, vec2(right - 60., y)), (1, vec2(right - 21., y))]
    }
    #[cfg(feature = "dev-viewer")]
    pub fn watch(&self) -> (Hit, Vec2, Vec2) {
        let at = vec2(self.x + self.w - 144., self.y + 548.);
        (Hit::Watch, at, vec2(144., 47.))
    }
    pub fn portrait(&self) -> [(Hit, Vec2, Vec2); 3] {
        let base = vec2(self.x + self.w, self.y + 548.);
        [
            (Hit::Turn(-1), base - Vec2::X * 210., vec2(44., 47.)),
            (Hit::Turn(1), base - Vec2::X * 162., vec2(44., 47.)),
            (Hit::Pose, base - Vec2::X * 114., vec2(112., 47.)),
        ]
    }
    pub fn hit(&self, f: &Folio, p: Progress, can_fit: bool, at: Vec2) -> Option<Hit> {
        if !at.is_finite() {
            return None;
        }
        let (x, y) = (at.x - self.x, at.y - self.y);
        if !(0.0..self.w).contains(&x) || !(0.0..672.).contains(&y) {
            return None;
        }
        let under = |(hit, start, span): (Hit, Vec2, Vec2)| inside(at, start, span).then_some(hit);
        if y < 95. {
            return self.navigation().find_map(under);
        }
        if x < self.rail {
            if y >= 548. {
                return self.actions(f.can_undo(p)).find_map(under);
            }
            let first = self.row(f.page, 0);
            if at.y >= first {
                let row = ((at.y - first) / Self::step(f.page)) as usize;
                if row < f.rows(p) {
                    let (start, span) = self.row_area(f.page, row);
                    if !inside(at, start, span) {
                        return None;
                    }
                    if f.editable(row, p, can_fit)
                        && let Some((dir, _)) =
                            self.adjusters(f.page, row)
                                .into_iter()
                                .find(|&(_, center)| {
                                    let radius = Vec2::splat(Self::ADJUSTER_RADIUS);
                                    inside(at, center - radius, radius * 2.)
                                })
                    {
                        return Some(Hit::Change(row, dir));
                    }
                    return Some(Hit::Row(row));
                }
            }
        }
        if at.x >= self.art.x && (95.0..595.).contains(&y) {
            #[cfg(feature = "dev-viewer")]
            if f.watch(p).is_some() {
                return under(self.watch());
            }
            if f.page == Page::Map {
                return atlas::hit(self.art, self.span, at).map(Hit::Node);
            }
            if f.page == Page::Wardrobe {
                if y >= 548. && x >= self.w - 212. {
                    return self.portrait().into_iter().find_map(under);
                }
                return Some(Hit::Preview);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests;

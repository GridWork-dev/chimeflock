//! Both drawing and input use HUD coordinates. No pixel-scale mouse math here.
use super::{Filter, Gallery};
use crate::flight::hud::inside;
use glam::{Vec2, vec2};

pub(in crate::flight) const ROWS: usize = 9;

#[derive(Clone, Copy, Debug)]
pub(in crate::flight) struct Area {
    pub at: Vec2,
    pub size: Vec2,
}
impl Area {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            at: vec2(x, y),
            size: vec2(w, h),
        }
    }
    pub fn contains(self, p: Vec2) -> bool {
        p.cmpge(self.at).all() && p.cmplt(self.at + self.size).all()
    }
    pub fn center(self) -> Vec2 {
        self.at + self.size * 0.5
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::flight) enum Button {
    Tune,
    Tailor,
    Cloak(bool),
    Colony,
    Bank(usize),
    Adjust(usize, i8),
    Defaults,
    Preset(bool),
    Compare,
    Look(usize),
    Sample(usize),
    Browse,
    Exit,
    Search,
    Clear,
    Tab(Filter),
    Item(usize),
    RowPlay(usize),
    Page(i32),
    Effect(usize),
    Sound,
    Follow,
    Play,
    Nudge(i32),
    Reset,
    Speed,
    Seek,
    Panel,
}
use Button::*;

pub(in crate::flight) struct Layout {
    pub list: Area,
    pub deck: Area,
    pub rail: Area,
    pub tools: Area,
    pub row: f32,
}

impl Layout {
    pub fn new(size: Vec2) -> Self {
        let list = Area::new(22., 22., 288., (size.y - 160.).min(672.));
        let width = (size.x - 44.).min(1344.);
        let deck = Area::new((size.x - width) * 0.5, size.y - 116., width, 94.);
        let rail = Area::new(deck.at.x + 336., deck.at.y + 51., width - 546., 33.);
        let tools = Area::new(size.x - 22. - 608., 22., 608., 50.);
        Self {
            list,
            deck,
            rail,
            tools,
            row: (list.size.y - 200.) / ROWS as f32,
        }
    }
    // The top tools and transport stay up when the index is folded.
    pub fn stage(&self, open: bool) -> Area {
        let left = if open {
            self.list.at.x + self.list.size.x
        } else {
            0.
        };
        let top = 110.;
        let width = self.deck.center().x * 2. - left;
        Area::new(left, top, width, self.deck.at.y - top)
    }

    pub fn each(&self, g: &Gallery, timed: bool, mut emit: impl FnMut(Button, Area)) {
        let x = self.list.at.x;
        let y = self.list.at.y;
        if g.open {
            emit(Panel, self.list);
            emit(Browse, Area::new(x + 170., y + 7., 108., 41.));
            let clear = !g.query.is_empty();
            let width = if clear { 217. } else { 262. };
            emit(Search, Area::new(x + 13., y + 56., width, 40.));
            if clear {
                emit(Clear, Area::new(x + 235., y + 56., 40., 40.));
            }
            let mut left = x + 13.;
            for (tab, w) in Filter::TABS.into_iter().zip([38., 68., 65., 79.]) {
                emit(Tab(tab), Area::new(left, y + 102., w, 37.));
                left += w + 4.;
            }
            for i in 0..ROWS.min(g.results().len().saturating_sub(g.start)) {
                let index = g.start + i;
                let top = y + 151. + self.row * i as f32;
                let height = self.row - 4.;
                let replay = g.results()[index].is_replay();
                let width = if replay { 222. } else { 264. };
                emit(Item(index), Area::new(x + 12., top, width, height));
                if replay {
                    emit(RowPlay(index), Area::new(x + 238., top, 38., height));
                }
            }
            let foot = y + self.list.size.y - 45.;
            if g.start > 0 {
                emit(Page(-1), Area::new(x + 192., foot, 40., 38.));
            }
            if g.start + ROWS < g.results().len() {
                emit(Page(1), Area::new(x + 236., foot, 40., 38.));
            }
        } else {
            emit(Browse, Area::new(x, y, 158., 40.));
        }
        let right = self.tools.at.x + self.tools.size.x;
        let mut control = |button, rect: Area| {
            emit(
                Panel,
                Area {
                    at: rect.at - Vec2::splat(3.),
                    size: rect.size + Vec2::splat(6.),
                },
            );
            emit(button, rect);
        };
        control(
            Tune,
            if g.open {
                Area::new(right - 272., 76., 110., 34.)
            } else {
                Area::new(188., 22., 118., 40.)
            },
        );
        if g.tuning {
            control(Tailor, Area::new(168., 83., 126., 34.));
            if g.tailoring {
                control(Cloak(false), Area::new(320., 76., 112., 34.));
                control(Cloak(true), Area::new(440., 76., 116., 34.));
                control(Colony, Area::new(564., 76., 147., 34.));
            }
            for i in 0..2 {
                control(Bank(i), Area::new(36. + i as f32 * 132., 125., 126., 36.));
            }
            for i in 0..5 {
                let top = 172. + i as f32 * 43.;
                control(Adjust(i, -1), Area::new(212., top, 38., 36.));
                control(Adjust(i, 1), Area::new(256., top, 38., 36.));
            }
            for (i, b) in [Defaults, Preset(false), Preset(true)]
                .into_iter()
                .enumerate()
            {
                control(b, Area::new(36. + i as f32 * 88., 397., 82., 38.));
            }
        }
        control(Compare, Area::new(right - 156., 76., 156., 34.));
        if !g.open && (g.study.grid || g.study.pick != 0) {
            control(Look(0), Area::new(right - 270., 76., 110., 34.));
            for j in 0..4 {
                control(Sample(j), Area::new(22. + j as f32 * 113., 76., 109., 34.));
            }
        }
        if g.study.grid && !g.open {
            let size = vec2(right + 22., self.deck.at.y + 116.);
            for i in 0..6 {
                let (x, y, _) = crate::flight::study::tile(i);
                control(
                    Look(i + 1),
                    Area::new(x * size.x + 6., y * size.y + 5., 168., 34.),
                );
            }
        }
        emit(Panel, self.tools);
        let mut left = self.tools.at.x + 4.;
        for (button, width) in [
            (Effect(0), 66.),
            (Effect(1), 108.),
            (Effect(2), 56.),
            (Effect(3), 60.),
            (Sound, 112.),
            (Follow, 83.),
            (Exit, 91.),
        ] {
            emit(
                button,
                Area::new(left, self.tools.at.y + 3., width, self.tools.size.y - 6.),
            );
            left += width + 4.;
        }

        let x = self.deck.at.x;
        let y = self.deck.at.y;
        emit(Panel, self.deck);
        emit(Play, Area::new(x + 13., y + 7., 44., 42.));
        emit(Reset, Area::new(x + 13., y + 54., 82., 34.));
        if timed {
            emit(Nudge(-1), Area::new(x + 100., y + 54., 70., 34.));
            emit(Nudge(1), Area::new(x + 175., y + 54., 70., 34.));
            emit(Seek, self.rail);
        }
        emit(Speed, Area::new(x + 250., y + 54., 72., 34.));
    }
    pub fn hit(&self, gallery: &Gallery, timed: bool, p: Vec2) -> Option<Button> {
        if !p.is_finite() {
            return None;
        }
        let mut hit = None;
        self.each(gallery, timed, |button, rect| {
            // Only the timeline is a continuous, square-ended drag target.
            let over = if button == Seek {
                rect.contains(p)
            } else {
                inside(p, rect.at, rect.size)
            };
            if over {
                hit = Some(button);
            }
        });
        hit
    }
}

#[cfg(test)]
mod tests;

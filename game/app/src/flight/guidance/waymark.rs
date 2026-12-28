//! The one door through which the world draws a guidance mark. A mark
//! that says where to go or when to press asks this value whether it may
//! draw, how strongly and on which clock. Telegraphs and state never do.
//! Outside tests the only constructor is `World::waymark`, so a world
//! function cannot make a Full mark of its own. `audit` keeps a registry
//! of every world drawing function and checks that each guidance one
//! takes a mark and reads it.
use super::Level;
use crate::flight::scene::World;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::flight) struct Waymark {
    level: Level,
    steady: bool,
    route: f32,
    time: f32,
}

impl World<'_> {
    /// Every guidance mark in the world comes from here: the player's
    /// level, Steady camera and the route fade of this frame.
    pub fn waymark(self, time: f32) -> Waymark {
        Waymark::make(self.guidance, self.steady, time).faded(self.route_help)
    }
}

/// Full guidance on the scene clock, for tests.
#[cfg(test)]
impl Default for Waymark {
    fn default() -> Self {
        Self::make(Level::Full, false, 0.)
    }
}

impl Waymark {
    fn make(level: Level, steady: bool, time: f32) -> Self {
        Self {
            level,
            steady,
            route: 1.,
            time,
        }
    }

    /// A mark at any level, for tests.
    #[cfg(test)]
    pub fn new(level: Level, steady: bool, time: f32) -> Self {
        Self::make(level, steady, time)
    }

    /// Route marks recede on familiar travel. The level still decides
    /// whether they draw at all.
    fn faded(self, route: f32) -> Self {
        Self {
            route: route.clamp(0., 1.),
            ..self
        }
    }

    /// The same mark at another route strength, for tests.
    #[cfg(test)]
    pub fn at_route(self, route: f32) -> Self {
        self.faded(route)
    }

    /// The same mark on another clock, such as the age of a run.
    pub fn timed(self, time: f32) -> Self {
        Self { time, ..self }
    }

    /// Steady camera, without touching the level or the fade.
    pub fn stilled(self, steady: bool) -> Self {
        Self {
            steady: self.steady || steady,
            ..self
        }
    }

    /// Whether a guidance mark draws at all.
    pub fn shown(self) -> bool {
        self.level.marks()
    }

    /// Strength of a route mark: its familiar-travel fade, zero at Off.
    pub fn route(self) -> f32 {
        if self.shown() { self.route } else { 0. }
    }

    /// The only clock a guidance mark may pulse on. It holds still under
    /// Steady camera and at Off, where a lit opening stays lit but quiet.
    pub fn clock(self) -> f32 {
        if self.shown() && !self.steady {
            self.time
        } else {
            0.
        }
    }

    /// Whether guidance pulses hold still.
    pub fn still(self) -> bool {
        self.steady || !self.shown()
    }

    /// A timing colour change: `cue` while the cue holds and the level
    /// shows marks, otherwise the plain colour.
    pub fn dye(self, cue: bool, guide: u32, plain: u32) -> u32 {
        if cue && self.shown() { guide } else { plain }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_hides_and_stills_and_steady_only_stills() {
        for level in Level::ALL {
            for steady in [false, true] {
                let mark = Waymark::new(level, steady, 3.).faded(0.36);
                let on = level != Level::Off;
                assert_eq!(mark.shown(), on);
                assert_eq!(mark.route(), if on { 0.36 } else { 0. });
                assert_eq!(mark.clock(), if on && !steady { 3. } else { 0. });
                assert_eq!(mark.still(), steady || !on);
                assert_eq!(mark.dye(true, 1, 2), if on { 1 } else { 2 });
                assert_eq!(mark.dye(false, 1, 2), 2);
            }
        }
        let run = Waymark::new(Level::Full, false, 3.).timed(0.5);
        assert_eq!(run.clock(), 0.5);
        assert_eq!(run.stilled(true).clock(), 0.);
    }
}

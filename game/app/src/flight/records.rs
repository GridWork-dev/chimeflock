//! Festival stamps, best times and the alternate mouse layout stay independent of the
//! current journey. Starting a new story never erases them.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Records {
    pub free_look: bool,
    pub kite: bool,
    pub toy: bool,
    pub parade: bool,
    pub lotus: bool,
    pub encore: bool,
    pub best: [u32; 2],
}

use cf_gameplay::flight::journey::Place;

impl Records {
    fn slot(place: Place) -> Option<usize> {
        match place {
            Place::Street => Some(0),
            Place::Canal => Some(1),
            _ => None,
        }
    }
    pub fn time(&self, place: Place) -> Option<u32> {
        let t = self.best[Self::slot(place)?];
        (t > 0).then_some(t)
    }
    pub fn finish(&mut self, place: Place, ticks: u32) -> bool {
        let Some(i) = Self::slot(place) else {
            return false;
        };
        if ticks == 0 || self.time(place).is_some_and(|old| old <= ticks) {
            return false;
        }
        self.best[i] = ticks;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_only_improve_and_do_not_leak_between_courses() {
        let mut r = Records::default();
        assert!(!r.finish(Place::Square, 720));
        for (place, first) in [(Place::Street, 914), (Place::Canal, 1108)] {
            assert_eq!(r.time(place), None);
            assert!(!r.finish(place, 0));
            assert!(r.finish(place, first));
            assert!(!r.finish(place, first));
            assert!(!r.finish(place, first + 1));
            assert!(r.finish(place, first - 1));
        }
        assert_eq!(r.time(Place::Street), Some(913));
        assert_eq!(r.time(Place::Canal), Some(1107));
    }
}

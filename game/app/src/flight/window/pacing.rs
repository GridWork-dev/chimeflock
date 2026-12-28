//! Native visibility, surface recovery and the presentation clock. The
//! simulation still owns its independent fixed steps and fractional tick.
use super::{ControlFlow, Duration, Instant, PhysicalSize, Session, Vec2, continuous};

const IDLE: Duration = Duration::from_millis(33);
const BACKGROUND: Duration = Duration::from_millis(200);

pub(super) enum Change {
    Focus(bool),
    Occlusion(bool),
    Size(PhysicalSize<u32>),
    Timeout,
    SurfaceHidden,
    Acquired,
}

pub(super) struct Display {
    focused: bool,
    occluded: bool,
    zero_size: bool,
    surface_hidden: bool,
    retry: Option<Instant>,
    orbiting: bool,
}

impl Display {
    pub(super) fn new(focused: bool, size: PhysicalSize<u32>) -> Self {
        Self {
            focused,
            occluded: false,
            zero_size: size.width == 0 || size.height == 0,
            surface_hidden: false,
            retry: None,
            orbiting: false,
        }
    }

    pub(super) fn active(&self) -> bool {
        self.focused && !self.occluded && !self.zero_size && !self.surface_hidden
    }

    pub(super) fn can_draw(&self, now: Instant) -> bool {
        !self.occluded && !self.zero_size && self.retry.is_none_or(|due| now >= due)
    }

    pub(super) fn change(
        &mut self,
        change: Change,
        s: &mut Session,
        last: &mut Instant,
        now: Instant,
    ) {
        let active = self.active();
        match change {
            Change::Focus(focused) => self.focused = focused,
            Change::Occlusion(occluded) => self.occluded = occluded,
            Change::Size(size) => self.zero_size = size.width == 0 || size.height == 0,
            Change::Timeout => self.retry = Some(now + IDLE),
            Change::SurfaceHidden => {
                self.surface_hidden = true;
                self.retry = Some(now + BACKGROUND);
            }
            Change::Acquired => {
                self.surface_hidden = false;
                self.retry = None;
            }
        }
        if active != self.active() {
            *last = now;
            if !self.active() {
                s.suspend();
                s.want_mouse = false;
            }
        }
    }

    /// Missing a drawable while active does not suspend gameplay. A hidden
    /// surface, a menu or a viewer must never spend time on the host flight.
    pub(super) fn timeout(
        &mut self,
        s: &mut Session,
        last: &mut Instant,
        now: Instant,
        play: impl FnMut(crate::flight::sound::Cue, f32, f32),
    ) {
        self.change(Change::Timeout, s, last, now);
        if self.active() && s.menu.is_none() && !s.viewing() {
            s.advance_live(now.saturating_duration_since(*last).as_secs_f64(), play);
            *last = now;
        }
    }

    // An arrow or stick is a rate. Its first sample must not include the
    // idle interval since the viewer's last on-demand redraw.
    pub(super) fn orbit(&mut self, s: &Session, last: &mut Instant, now: Instant) {
        let moving = s.menu.is_none() && s.controls.orbit() != Vec2::ZERO;
        // Only a frozen take in the Dev viewer orbits on demand.
        #[cfg(feature = "dev-viewer")]
        let moving = moving && s.inspect.as_ref().is_some_and(|study| !study.playing);
        #[cfg(not(feature = "dev-viewer"))]
        let moving = moving && s.viewing();
        if moving && !self.orbiting {
            *last = now;
        }
        self.orbiting = moving;
    }

    pub(super) fn schedule(&self, s: &Session, last: Instant, now: Instant) -> (ControlFlow, bool) {
        if !self.focused || self.occluded || self.zero_size {
            return (ControlFlow::WaitUntil(now + BACKGROUND), false);
        }
        // Preserve a still screen's one invalidation and pace repeated misses
        // even if an input or the OS independently asks for another frame.
        if let Some(due) = self.retry {
            return (
                ControlFlow::WaitUntil(if now < due { due } else { now + IDLE }),
                now >= due,
            );
        }
        if continuous(s) {
            return (ControlFlow::Poll, true);
        }
        let animate = (s.title || s.fitting().is_some())
            && !s.viewing()
            && (s.panel.root() || s.journal_open())
            && !s.options.steady;
        if animate && now < last + IDLE {
            (ControlFlow::WaitUntil(last + IDLE), false)
        } else {
            (ControlFlow::WaitUntil(now + IDLE), animate)
        }
    }
}

pub(super) fn journal_move(
    s: &mut Session,
    mouse: &mut Option<Vec2>,
    next: Vec2,
    size: Vec2,
) -> bool {
    let before = (s.pad, s.folio.over);
    let turning = s.folio.dragging() && mouse.is_some_and(|p| p.x != next.x);
    s.journal_hover(Some(next), size);
    *mouse = Some(next);
    turning || before != (s.pad, s.folio.over)
}

pub(super) fn audio_status(s: &mut Session, available: bool) -> bool {
    if !available {
        #[cfg(feature = "dev-viewer")]
        {
            s.audio.play = false;
        }
    }
    std::mem::replace(&mut s.audio_available, available) != available
}

#[cfg(test)]
mod tests;

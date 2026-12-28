//! One reach test for every strike cue. The lens, the word at the mask and
//! the control strip ask this module instead of the bell or drill.
use super::super::session::Session;

/// A loose bell offers two moments. The player sees them as two stages of
/// one signal on the lens, never as two separate marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::flight) enum Strike {
    /// A tap now is held by the input buffer until this closing pass
    /// reaches the bell. Press now.
    Ready,
    /// The sleeve is within reach of the loose bell on this tick.
    Reach,
}

/// Read from the live pose, including on a redraw between two ticks.
pub(in crate::flight) fn strike(s: &Session) -> Option<Strike> {
    let p = s.game.pose;
    if let Some(o) = s.night.as_ref().and_then(|n| n.ox.as_ref()) {
        return if o.in_reach(p) {
            Some(Strike::Reach)
        } else {
            o.strike_now(p).then_some(Strike::Ready)
        };
    }
    // The practice drill scores on contact only and has no look-ahead.
    let trial = s.practice.as_ref()?;
    trial.drill.in_reach(p).then_some(Strike::Reach)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::{
        Pose,
        ceremony::REACH,
        journey::{Place, Progress},
    };
    use glam::Vec3;

    #[test]
    fn the_look_ahead_opens_the_signal_before_reach_and_never_after() -> crate::flight::Result<()> {
        let mut s = Session::default();
        s.resume_journey(Progress {
            fitted: true,
            through: true,
            place: Place::Square,
            ..Default::default()
        });
        let o = s
            .night
            .as_mut()
            .and_then(|n| n.ox.as_mut())
            .ok_or("Missing Ox")?;
        o.loose = 0.9;
        let at = o.target() - Vec3::Y * 1.16;
        let closing = Pose {
            feet: at + Vec3::X * (REACH + 0.21),
            velocity: Vec3::NEG_X * 12.,
            ..Default::default()
        };
        s.game.pose = closing;
        assert_eq!(strike(&s), Some(Strike::Ready));
        s.game.pose.feet.x -= 0.24;
        assert_eq!(strike(&s), Some(Strike::Reach));
        // Leaving at the same distance is too late for a buffered tap.
        s.game.pose = Pose {
            velocity: Vec3::X * 12.,
            ..closing
        };
        assert_eq!(strike(&s), None);
        Ok(())
    }
}

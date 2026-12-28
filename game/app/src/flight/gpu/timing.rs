//! Names the renderer's passes for the engine's timestamp timer and holds
//! the capture-only switches for the frame profile. The default probe
//! writes no queries and changes no draw, so the game and every other
//! capture encode the passes they would encode without it.
#[cfg(feature = "dev-viewer")]
use super::{Metal, Result};
use cf_runtime::timing::Timer;
#[cfg(feature = "dev-viewer")]
use cf_runtime::timing::Times;
use wgpu as w;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::flight) enum Pass {
    Shadow,
    Mirror,
    Lit,
    Effects,
    Bright,
    Horizontal,
    Vertical,
    Print,
}
impl Pass {
    pub(in crate::flight) const ALL: [Self; 8] = [
        Self::Shadow,
        Self::Mirror,
        Self::Lit,
        Self::Effects,
        Self::Bright,
        Self::Horizontal,
        Self::Vertical,
        Self::Print,
    ];
    pub(in crate::flight) const BLOOM: [Self; 3] = [Self::Bright, Self::Horizontal, Self::Vertical];
    #[cfg(any(feature = "dev-viewer", test))]
    pub(in crate::flight) fn name(self) -> &'static str {
        match self {
            Self::Shadow => "shadow",
            Self::Mirror => "mirror",
            Self::Lit => "lit",
            Self::Effects => "effects",
            Self::Bright => "bloom_bright",
            Self::Horizontal => "bloom_horizontal",
            Self::Vertical => "bloom_vertical",
            Self::Print => "print",
        }
    }
}

const PASSES: usize = Pass::ALL.len();

#[cfg(feature = "dev-viewer")]
/// Milliseconds per pass for one frame, indexed by `Pass as usize`.
pub(in crate::flight) type PassTimes = Times<PASSES>;

#[derive(Default)]
pub(super) struct Probe {
    timer: Timer<PASSES>,
    /// Capture-only lever. Leave the city and district out of the shadow
    /// map to measure what redrawing those static casters costs.
    pub skip_static_shadows: bool,
    /// Keep the queries but write none, to time frames without them.
    pub paused: bool,
}
impl Probe {
    #[cfg(feature = "dev-viewer")]
    pub fn time(&mut self, gpu: &Metal, on: bool) -> Result<()> {
        self.timer.time(gpu, on)
    }
    pub fn writes(&self, pass: Pass) -> Option<w::RenderPassTimestampWrites<'_>> {
        if self.paused {
            return None;
        }
        self.timer.writes(pass as usize)
    }
    #[cfg(feature = "dev-viewer")]
    /// Read the last submitted frame. Blocks until the device finishes it.
    pub fn read(&self, gpu: &Metal) -> Result<Option<PassTimes>> {
        self.timer.read(gpu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_indices_follow_the_profile_columns() {
        for (i, pass) in Pass::ALL.into_iter().enumerate() {
            assert_eq!(pass as usize, i, "{}", pass.name());
        }
        assert_eq!(Pass::BLOOM.map(|p| p as usize), [4, 5, 6]);
        let probe = Probe::default();
        assert!(
            Pass::ALL
                .into_iter()
                .all(|pass| probe.writes(pass).is_none())
        );
    }
}

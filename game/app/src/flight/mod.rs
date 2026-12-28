//! Native game host. Play and offscreen verification share one scene and simulation.
mod archive;
mod aviary;
mod bindings;
mod camera;
mod city;
mod commands;
mod comparison;
mod dancer;
mod districts;
#[cfg(test)]
mod equivalence;
#[cfg(test)]
mod exercises;
mod folio;
mod garden;
mod gesture;
mod gpu;
mod guardian;
mod guidance;
mod hud;
mod ink;
mod input;
mod levels;
mod mesh;
mod night;
mod opera;
mod pageant;
mod panel;
#[cfg(any(feature = "dev-viewer", test))]
mod pilot;
mod practice;
mod procession;
mod resonance;
#[cfg(feature = "dev-viewer")]
mod rival;
mod session;
mod silk;
mod sound;
#[cfg(any(debug_assertions, feature = "live-tuning", test))]
mod tuning;
mod wake;
mod waters;
mod wayfinding;
mod window;
mod wording;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
mod court;
mod records;
#[cfg(any(feature = "dev-viewer", test))]
mod rehearsal;
#[cfg(any(feature = "dev-viewer", test))]
mod route;
mod runs;
mod scene;
#[cfg(test)]
mod smoke;
mod study;

/// Everything only the Dev build carries: capture, inspection, the gallery and
/// Sound check. Regular compiles none of it. The files stay beside their
/// neighbours, and the glob import lets them name shared modules through `super`.
#[cfg(feature = "dev-viewer")]
#[path = "."]
mod dev {
    use super::*;
    pub(super) mod capture;
    pub(super) mod gallery;
    pub(super) mod inspect;
    pub(super) mod listen;
    mod viewer;
}
#[cfg(feature = "dev-viewer")]
use dev::{capture, gallery, inspect, listen};

pub fn run(mode: &str) -> std::process::ExitCode {
    let status = match mode {
        "--flight" => window::play(),
        #[cfg(feature = "dev-viewer")]
        _ => developer(mode),
        #[cfg(not(feature = "dev-viewer"))]
        _ => Err("Unknown game mode".into()),
    };
    report(status)
}

#[cfg(feature = "dev-viewer")]
fn developer(mode: &str) -> Result<()> {
    match mode {
        "--smoke" | "--offscreen" => capture::offscreen(),
        "--capture" => capture::stills(),
        "--night-capture" => capture::stills_only(),
        "--outing-capture" => capture::outing::stills(),
        "--night-reel" | "--night-score" => capture::film(mode == "--night-score"),
        "--styles-reel" | "--styles-score" => capture::styles_film(mode == "--styles-score"),
        "--dance-reel" | "--dance-score" => capture::outing::film(mode == "--dance-score"),
        "--rival-reel" | "--rival-score" => capture::rival::film(mode == "--rival-score", false),
        "--bats-reel" | "--bats-score" => capture::rival::film(mode == "--bats-score", true),
        "--cues" => capture::cues(),
        "--measure" => capture::measure(),
        "--night-measure" => capture::benchmark(),
        "--reel" | "--score" => capture::reel(mode == "--score", false),
        "--bell-reel" | "--bell-score" => capture::reel(mode == "--bell-score", true),
        _ => Err("Unknown game mode".into()),
    }
}

/// `--frame-profile [options]` replays the First Night offscreen and writes
/// per-frame phase and GPU pass times under target/frame-profile.
#[cfg(feature = "dev-viewer")]
pub fn profile(args: &[String]) -> std::process::ExitCode {
    report(capture::frame_profile(args))
}

fn report(status: Result<()>) -> std::process::ExitCode {
    match status {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Chimeflock failed. {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

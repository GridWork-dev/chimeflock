//! A small command line. Started from the app bundle, it opens the game.
#[cfg(target_os = "macos")]
mod flight;

use std::{env, process::ExitCode};

const TITLE: &str = concat!("Chimeflock ", env!("CARGO_PKG_VERSION"));
#[cfg(all(target_os = "macos", feature = "dev-viewer"))]
const USAGE: &str = "Usage: chimeflock [--flight | --capture | --measure | --offscreen | --reel | --score | --bell-reel | --bell-score | --night-measure | --outing-capture | --night-capture | --night-reel | --night-score | --styles-reel | --styles-score | --dance-reel | --dance-score | --rival-reel | --rival-score | --bats-reel | --bats-score | --cues | --version | --help]\n       chimeflock --frame-profile [--size WxH] [--rate 60|120] [--timing on|off] [--alternate timing|mirror|static-shadows|cap] [--cap default|none|PIXELS] [--mirror on|off] [--static-shadows on|off] [--label NAME]";
#[cfg(all(target_os = "macos", not(feature = "dev-viewer")))]
const REGULAR_USAGE: &str = "Usage: chimeflock [--flight | --version | --help]";
#[cfg(not(target_os = "macos"))]
const USAGE: &str = "Usage: chimeflock [--version | --help]";
#[cfg(target_os = "macos")]
const NATIVE: &str = "Build The First Night and The Second Outing with `bun run flight` at target/flight/Chimeflock.app.\n\
                      Run `bun run test:flight` for offscreen play and capture checks.\n";
#[cfg(not(target_os = "macos"))]
const NATIVE: &str =
    "The game runs on macOS. Other systems build the rules and their tests only.\n";
const STAGE: &str = "Run `bun run doctor` to check this machine.";

fn main() -> ExitCode {
    #[cfg(all(target_os = "macos", not(feature = "dev-viewer")))]
    return regular();
    #[cfg(not(all(target_os = "macos", not(feature = "dev-viewer"))))]
    dev()
}

/// Regular opens the game. It refuses every developer command.
#[cfg(all(target_os = "macos", not(feature = "dev-viewer")))]
fn regular() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let first = args.next();
    let alone = args.next().is_none();
    match first.as_ref().and_then(|a| a.to_str()) {
        Some("--flight") if alone => flight::run("--flight"),
        Some("--help") if alone => {
            println!("{REGULAR_USAGE}\n{NATIVE}{STAGE}");
            ExitCode::SUCCESS
        }
        Some("--version") if alone => {
            println!("{TITLE}");
            ExitCode::SUCCESS
        }
        None if first.is_none() => {
            if env::current_exe()
                .ok()
                .and_then(|p| p.file_name().map(|s| s == "Chimeflock"))
                .unwrap_or(false)
            {
                return flight::run("--flight");
            }
            println!("{TITLE}\n{NATIVE}{STAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{REGULAR_USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(not(all(target_os = "macos", not(feature = "dev-viewer"))))]
fn dev() -> ExitCode {
    #[cfg(target_os = "macos")]
    if env::args_os()
        .nth(1)
        .is_some_and(|a| a == "--frame-profile")
    {
        let options: Option<Vec<String>> = env::args_os()
            .skip(2)
            .map(|a| a.into_string().ok())
            .collect();
        if let Some(options) = options {
            return flight::profile(&options);
        }
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let mut args = env::args_os().skip(1);
    let first = args.next();
    if args.next().is_none() {
        match first.as_deref().and_then(|s| s.to_str()) {
            None if first.is_none() => {
                #[cfg(target_os = "macos")]
                if env::current_exe()
                    .ok()
                    .and_then(|p| p.file_name().map(|s| s == "Chimeflock"))
                    .unwrap_or(false)
                {
                    return flight::run("--flight");
                }
                println!("{TITLE}\n{NATIVE}{STAGE}");
                return ExitCode::SUCCESS;
            }
            #[cfg(target_os = "macos")]
            Some(
                mode @ ("--flight" | "--smoke" | "--offscreen" | "--capture" | "--measure"
                | "--reel" | "--score" | "--cues" | "--bell-reel" | "--bell-score"
                | "--night-measure" | "--outing-capture" | "--night-capture"
                | "--night-reel" | "--night-score" | "--styles-reel" | "--styles-score"
                | "--dance-reel" | "--dance-score" | "--rival-reel" | "--rival-score"
                | "--bats-reel" | "--bats-score"),
            ) => {
                return flight::run(mode);
            }
            Some("--version" | "-V") => {
                println!("{TITLE}");
                return ExitCode::SUCCESS;
            }
            Some("--help" | "-h") => {
                println!("{USAGE}\n{NATIVE}{STAGE}");
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
    }
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

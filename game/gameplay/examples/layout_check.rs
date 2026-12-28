//! Check a set of layout files the way a reload does: parse each file, then
//! build every court and check it. `bun run validate` runs this so the Bun
//! validator and the game share one geometry check.
//!
//! Usage: `layout_check <world.toml> <square.toml> ... <opera.toml>`, the
//! seven paths in `layout::FILES` order. Prints `file: key: message` and
//! exits 1 for a refused layout, 2 for unreadable input.
use cf_gameplay::flight::layout::{FILES, Layout};
use std::process::ExitCode;

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.len() != FILES.len() {
        eprintln!(
            "expected {} layout files in this order: {}",
            FILES.len(),
            FILES.join(", ")
        );
        return ExitCode::from(2);
    }
    let mut texts = Vec::with_capacity(FILES.len());
    for path in &paths {
        match std::fs::read_to_string(path) {
            Ok(text) => texts.push(text),
            Err(e) => {
                eprintln!("{path}: could not read: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let mut sources = FILES.map(|name| (name, ""));
    for (pair, text) in sources.iter_mut().zip(&texts) {
        pair.1 = text.as_str();
    }
    match Layout::parse(&sources) {
        Ok(_) => ExitCode::SUCCESS,
        Err((file, error)) => {
            eprintln!("{file}: {error}");
            ExitCode::from(1)
        }
    }
}

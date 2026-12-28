//! Embed the tracked camera tuning file as a constant. The file is the
//! source of truth. A malformed file fails the build with its line number.
//!
//! Also check the tracked layout the way a reload does: parse each file,
//! build every court and check it. The rules crate embeds the layout without
//! building courts, so a layout with a box of no size or a spawn inside a
//! wall fails here, with its file and key.
#[allow(dead_code)]
#[path = "../gameplay/src/tuning/toml.rs"]
mod toml;

use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(env::var("OUT_DIR")?);
    println!("cargo::rerun-if-changed=../gameplay/src/tuning/toml.rs");
    let source = manifest.join("../../content/tuning/camera.toml");
    println!("cargo::rerun-if-changed={}", source.display());
    let text = fs::read_to_string(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    let doc = toml::parse(&text).map_err(|e| format!("{}: {e}", source.display()))?;
    fs::write(out.join("camera.rs"), doc.rust_literal("Tuning"))?;
    check_layout(&manifest)
}

fn check_layout(manifest: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    use cf_gameplay::flight::layout::{FILES, Layout};
    let dir = manifest.join("../../content/tuning/layout");
    let mut texts = Vec::with_capacity(FILES.len());
    for name in FILES {
        let path = dir.join(name);
        println!("cargo::rerun-if-changed={}", path.display());
        texts.push(fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    let mut sources = FILES.map(|name| (name, ""));
    for (pair, text) in sources.iter_mut().zip(&texts) {
        pair.1 = text.as_str();
    }
    Layout::parse(&sources).map_err(|(file, e)| format!("content/tuning/layout/{file}: {e}"))?;
    Ok(())
}

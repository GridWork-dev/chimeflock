//! Embed the tracked rules tuning files as constants. The files are the
//! source of truth. A malformed file fails the build with its line number.
#[allow(dead_code)]
#[path = "src/tuning/toml.rs"]
mod toml;
include!("src/districts.rs");
macro_rules! layout_types {
    ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
        const TYPES: &[(&str,&str)] = &[("world","World"), $((stringify!($file), stringify!($name)),)*];
    };
}
districts!(layout_types);

use std::{env, fs, path::PathBuf};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

/// Read and parse `content/tuning/<file>`, naming the file in any error.
fn load(file: &str) -> std::result::Result<toml::Document, Box<dyn std::error::Error>> {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let source = manifest.join("../../content/tuning").join(file);
    println!("cargo::rerun-if-changed={}", source.display());
    let text = fs::read_to_string(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    Ok(toml::parse(&text).map_err(|e| format!("{}: {e}", source.display()))?)
}

fn write(target: &str, text: String) -> Result {
    let out = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(out.join(target), text)?;
    Ok(())
}

/// Layout tables are named after the file and their path, except shared
/// shapes: every box under `[solid]` or `[mirrored]` is a `Block` and every
/// free-flight ring a `Ring`.
fn layout_type(root: &str, path: &str) -> String {
    let segments: Vec<&str> = path.split('.').collect();
    match segments.as_slice() {
        ["solid" | "mirrored", _] => "Block".into(),
        ["lighting"] => "Lighting".into(),
        ["ring", _] => "Ring".into(),
        _ => segments
            .iter()
            .fold(root.to_owned(), |name, s| name + &toml::camel(s)),
    }
}

fn main() -> Result {
    println!("cargo::rerun-if-changed=src/tuning/toml.rs");
    write("flight.rs", load("flight.toml")?.rust_literal("Feel"))?;
    println!("cargo::rerun-if-changed=src/districts.rs");
    for &(file, root) in TYPES {
        let doc = load(&format!("layout/{file}.toml"))?;
        let text = doc.rust_literal_with(root, &|path| layout_type(root, path));
        write(&format!("layout_{file}.rs"), text)?;
    }
    Ok(())
}

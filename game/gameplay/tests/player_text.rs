//! The client owns the words a player reads. The rules return values.
use std::{fs, path::Path};

/// Literals that read as a sentence: a capital first letter and a space.
fn sentences(source: &str) -> Vec<&str> {
    // Inline test modules sit at the end of their file.
    let code = source
        .split_once("#[cfg(test)]\nmod tests {")
        .map_or(source, |(code, _)| code);
    code.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| line.split('"').skip(1).step_by(2))
        .filter(|text| text.starts_with(char::is_uppercase) && text.contains(' '))
        .collect()
}

/// Files compiled only for tests.
const TEST_ONLY: [&str; 2] = ["flight/continuity.rs", "flight/course/edges.rs"];

fn scan(root: &Path, dir: &Path, found: &mut Vec<String>) -> std::io::Result<usize> {
    let mut files = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.strip_prefix(root).unwrap_or(&path);
        if path.is_dir() {
            if !path.ends_with("tests") {
                files += scan(root, &path, found)?;
            }
        } else if !path.ends_with("tests.rs") && !TEST_ONLY.iter().any(|t| name == Path::new(t)) {
            files += 1;
            for text in sentences(&fs::read_to_string(&path)?) {
                found.push(format!("{}: {text}", name.display()));
            }
        }
    }
    Ok(files)
}

#[test]
fn the_check_finds_a_sentence() {
    let planted = "// \"In a comment\"\nfn f() -> &str { \"Board the ferry\" }\nconst K: &str = \"canal\";\n#[cfg(test)]\nmod tests {\n    \"Only in a test\"\n}\n";
    assert_eq!(sentences(planted), ["Board the ferry"]);
}

#[test]
fn the_rules_hold_no_player_facing_sentence() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    assert!(scan(&root, &root, &mut found)? > 40, "scanned too little");
    assert!(found.is_empty(), "{found:#?}");
    Ok(())
}

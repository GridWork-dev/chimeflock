//! Every function that draws the world is registered with one class. The
//! key is the function, not its colour: a guidance mark in gold, red or
//! ivory is caught the same way as one in jade.
//!
//! A world drawing function is any function outside the interface, the
//! captures, the guidance model, the mesh type and test code that
//!
//! - names a mesh other than as a shared `&Mesh` in its signature:
//!   `&mut Mesh` in any spelling, a returned `Mesh`, a generic bound, a
//!   `type` alias of a mesh, or a pen (a struct that mutably borrows a
//!   mesh, such as the Ox's `Pen`);
//! - mutably borrows a mesh in its body, closures included;
//! - is a method of a struct holding a mesh that touches the mesh field,
//!   such as the window's `Live::draw`; or
//! - is a pen method that draws through another method of the pen.
//!
//! The scan fails when:
//!
//! - such a function is not in `REGISTRY`, or a registered one is gone;
//! - a guidance function does not take a `Waymark` and really use it: a
//!   method call on it or passing it on. `let _ = mark;` and a field named
//!   `mark` do not count;
//! - any other function reads a mark's level directly: calls `shown`,
//!   `route`, `clock`, `still`, `marks` or `words`, calls any method but
//!   `timed` and `stilled` on its `Waymark` parameter (so `dye` and
//!   `mark.timed(t).dye(..)` fail), names a `Waymark::` path, or reads the
//!   world's `guidance`.
//!
//! Each check looks at single tokens and their neighbours. The audit does
//! not follow values: a guidance function can still hand a level-derived
//! colour, strength or clock to a function of another class, and only a
//! person reading the code will notice. A text scanner cannot tell two
//! bindings of the same name apart without failing honest code, so
//! following values would need a real Rust parser.
//!
//! The level-method check goes by name alone, whatever the receiver: a
//! function of another class that calls `.route()` or `.marks()` on some
//! unrelated type fails and needs a different method name.
//!
//! It is a lint, not a proof, and it also cannot see:
//!
//! - a colour constant written out that equals a guidance colour;
//! - anything inside a macro, including `fn` items in `macro_rules!`;
//! - names brought in with `use ... as`, and wrappers of a wrapper of a
//!   mesh;
//! - a `#[test]` function whose signature holds a `;`, such as `[u8; N]`;
//! - any other Rust the hand parser cannot read.
//!
//! `docs/world-marks.md` is generated from the registry
//! and must match it. Set `CF_WRITE_WORLD_MARKS=1` to rewrite it.
mod parse;
mod registry;
use parse::{
    Ref, calls, chain, close, code, fields, functions, mentions, next, previous, refs, words,
};
use registry::{Class, REGISTRY};
use std::{fs, path::Path};

/// Modules that draw no world. The interface has its own level tests, and
/// `mesh` is the mesh type itself.
const OUTSIDE: [&str; 4] = ["hud", "capture", "guidance", "mesh"];

/// Methods that read a mark's level, fade or clock.
const LEVEL: [&str; 6] = ["shown", "route", "clock", "still", "marks", "words"];

/// Methods that only retime a mark, so calling them reads no level.
const RETIME: [&str; 2] = ["timed", "stilled"];

type Entry = (&'static str, &'static str, Class, &'static str);

struct Source {
    path: String,
    module: String,
    code: Vec<u8>,
}

/// `a/b.rs` and `a/b/mod.rs` are module `a/b`; the root `mod.rs` is "".
fn module(path: &str) -> String {
    let stem = path.trim_end_matches(".rs");
    if stem == "mod" {
        String::new()
    } else {
        stem.trim_end_matches("/mod").to_string()
    }
}

fn child(module: &str, name: &str) -> String {
    if module.is_empty() {
        name.to_string()
    } else {
        format!("{module}/{name}")
    }
}

fn inside(module: &str, root: &str) -> bool {
    module == root || module.starts_with(&format!("{root}/"))
}

/// Mesh types (`Mesh` and its aliases) and the structs that own or
/// mutably borrow one, with their mesh fields. A struct that only reads a
/// mesh holds none.
fn mesh_types(sources: &[Source]) -> (Vec<String>, Vec<(String, String)>) {
    let mut types = vec!["Mesh".to_string()];
    loop {
        let before = types.len();
        for src in sources {
            for (name, ty) in parse::aliases(&src.code) {
                if types.iter().any(|t| mentions(&ty, t)) && !types.contains(&name) {
                    types.push(name);
                }
            }
        }
        if types.len() == before {
            break;
        }
    }
    let mut holders: Vec<(String, String)> = vec![];
    for src in sources {
        for (owner, field, ty) in fields(&src.code) {
            if types
                .iter()
                .any(|t| refs(&ty, t).iter().any(|r| *r != Ref::Shared))
            {
                holders.push((owner, field));
            }
        }
    }
    (types, holders)
}

/// Is `f` a world drawing function? Its signature names a mesh type
/// other than as a shared borrow, its body mutably borrows a mesh
/// (closures included), or it is a pen method that draws.
fn draws(
    f: &parse::Function,
    types: &[String],
    holders: &[(String, String)],
    pen: &[String],
) -> bool {
    let signature = types
        .iter()
        .any(|t| refs(&f.signature, t).iter().any(|r| *r != Ref::Shared));
    let body = types.iter().any(|t| refs(&f.body, t).contains(&Ref::Mut));
    let method = f.owner.as_ref().is_some_and(|o| {
        holders
            .iter()
            .any(|(h, field)| h == o && touches(&f.body, &format!("self.{field}")))
            || pen.iter().any(|p| {
                p.strip_prefix(&format!("{o}::"))
                    .is_some_and(|m| f.body.contains(&format!("self.{m}(")))
            })
    });
    signature || body || method
}

/// Names of the `Waymark` parameters in a signature.
fn mark_params(signature: &str) -> Vec<String> {
    let s = signature.as_bytes();
    // Skip the generics, then take the bracketed parameter list.
    let mut depth = 0_i32;
    let open = (0..s.len()).find(|&i| {
        match s[i] {
            b'<' => depth += 1,
            b'>' if i > 0 && s[i - 1] != b'-' => depth -= 1,
            _ => {}
        }
        depth == 0 && s[i] == b'('
    });
    let Some(open) = open else {
        return vec![];
    };
    let inner = &signature[open + 1..close(s, open) - 1];
    let mut params = vec![];
    let mut depth = 0_i32;
    let mut start = 0;
    for (i, c) in inner.char_indices().chain([(inner.len(), ',')]) {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth <= 0 => {
                params.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    params
        .into_iter()
        .filter_map(|p| p.split_once(':'))
        .filter(|(_, ty)| ty.trim().trim_start_matches('&').rsplit("::").next() == Some("Waymark"))
        .map(|(name, _)| name.trim().trim_start_matches("mut ").to_string())
        .collect()
}

/// Does `body` hold `needle` as a whole name, not as the start of a longer
/// one? `self.m` is not in `self.mode`.
fn touches(body: &str, needle: &str) -> bool {
    body.match_indices(needle).any(|(at, _)| {
        !body
            .as_bytes()
            .get(at + needle.len())
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
    })
}

/// Is the word at `at` a whole argument of the call spanning `from..to`?
fn argument(body: &[u8], at: usize, len: usize, from: usize, to: usize) -> bool {
    let before = previous(body, at).map(|(_, c)| c);
    let after = next(body, at + len);
    let start = before == Some(b',') || previous(body, at).is_some_and(|(i, _)| i + 1 == from);
    let end = match after {
        Some((i, c)) => c == b',' || i >= to,
        None => false,
    };
    start && end
}

fn check(path: &str, f: &parse::Function, class: Class, findings: &mut Vec<String>) {
    let body = f.body.as_bytes();
    let params = mark_params(&f.signature);
    if class == Class::Guidance {
        let spans = calls(body);
        let innermost = |at: usize| {
            spans
                .iter()
                .filter(|(_, a, b)| *a <= at && at < *b)
                .min_by_key(|(_, a, b)| b - a)
        };
        let used = params.iter().filter(|n| !n.starts_with('_')).any(|n| {
            words(body).iter().any(|&(at, w)| {
                if w != n || previous(body, at).is_some_and(|(_, c)| c == b'.') {
                    return false;
                }
                let method = next(body, at + w.len()).is_some_and(|(_, c)| c == b'.')
                    && !chain(body, at + w.len()).is_empty();
                let passed = innermost(at).is_some_and(|(callee, a, b)| {
                    *callee != "drop"
                        && !callee.ends_with("::drop")
                        && argument(body, at, w.len(), *a, *b)
                });
                method || passed
            })
        });
        if !used {
            findings.push(format!(
                "{path}: guidance `{}` must take a `Waymark` and use it",
                f.name
            ));
        }
        return;
    }
    let mut read = |what: String| {
        findings.push(format!(
            "{path}: {} `{}` {what}. Move that decision into a guidance function that takes the mark",
            class.name(),
            f.name
        ));
    };
    for (at, w) in words(body) {
        let dotted = previous(body, at).is_some_and(|(_, c)| c == b'.');
        let called = next(body, at + w.len()).is_some_and(|(_, c)| c == b'(');
        if dotted && w == "guidance" && !called {
            read("reads the world's guidance level".into());
        }
        if dotted && called && LEVEL.contains(&w) {
            read(format!("calls `.{w}()`"));
        }
        if w == "Waymark"
            && next(body, at + w.len())
                .is_some_and(|(i, c)| c == b':' && body.get(i + 1) == Some(&b':'))
        {
            read("calls a `Waymark::` method".into());
        }
        // Any method but a retime on a `Waymark` parameter, such as `dye`.
        if !dotted
            && params.iter().any(|n| n == w)
            && let Some(m) = chain(body, at + w.len())
                .into_iter()
                .find(|m| !RETIME.contains(&m.as_str()))
        {
            read(format!("reads its mark with `.{m}`"));
        }
    }
}

/// One finding per rule broken.
fn audit(files: &[(String, String)], registry: &[Entry]) -> Vec<String> {
    let mut test_files = vec![];
    let mut sources = vec![];
    for (path, src) in files {
        let mut s = code(src);
        let module = module(path);
        for name in parse::without_tests(&mut s) {
            test_files.push(child(&module, &name));
        }
        sources.push(Source {
            path: path.clone(),
            module,
            code: s,
        });
    }
    sources.retain(|src| {
        !OUTSIDE.iter().any(|o| inside(&src.module, o))
            && !src.module.split('/').any(|p| p == "tests")
            && !test_files.iter().any(|t| inside(&src.module, t))
    });
    let (mut types, holders) = mesh_types(&sources);
    // Structs that borrow a mesh to draw with, such as the Ox's `Pen`.
    // Taking one is drawing; a struct that owns a mesh is not a pen.
    let pens: Vec<String> = sources
        .iter()
        .flat_map(|src| fields(&src.code))
        .filter(|(_, _, ty)| types.iter().any(|t| refs(ty, t).contains(&Ref::Mut)))
        .map(|(owner, ..)| owner)
        .collect();
    types.extend(pens.iter().cloned());
    let mut findings = vec![];
    let mut seen = vec![false; registry.len()];
    for (k, (p, name, ..)) in registry.iter().enumerate() {
        if registry[..k].iter().any(|(q, n, ..)| q == p && n == name) {
            findings.push(format!("{p}: `{name}` is registered twice"));
        }
    }
    for src in &sources {
        let path = src.path.as_str();
        let all = functions(&src.code);
        // Pen methods that draw through another method of the pen.
        let mut pen: Vec<String> = vec![];
        loop {
            let found: Vec<String> = all
                .iter()
                .filter(|f| f.owner.as_ref().is_some_and(|o| pens.contains(o)))
                .filter(|f| draws(f, &types, &holders, &pen))
                .map(|f| f.name.clone())
                .collect();
            if found.len() == pen.len() {
                break;
            }
            pen = found;
        }
        for f in all {
            if !draws(&f, &types, &holders, &pen) {
                continue;
            }
            let Some(k) = registry
                .iter()
                .position(|&(p, n, ..)| p == path && n == f.name)
            else {
                findings.push(format!(
                    "{path}: `{}` draws into the world but is not registered. Add it to `guidance/audit/registry.rs` with its class",
                    f.name
                ));
                continue;
            };
            for (j, &(p, n, ..)) in registry.iter().enumerate() {
                seen[j] |= p == path && n == f.name;
            }
            let (_, _, class, reason) = registry[k];
            if reason.trim().is_empty() {
                findings.push(format!("{path}: `{}` needs a reason for its class", f.name));
            }
            check(path, &f, class, &mut findings);
        }
    }
    for (k, (path, name, ..)) in registry.iter().enumerate() {
        if !seen[k] {
            findings.push(format!(
                "{path}: `{name}` is registered but no longer draws into the world"
            ));
        }
    }
    findings.sort();
    findings.dedup();
    findings
}

fn flight() -> Vec<(String, String)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.extension().is_some_and(|e| e == "rs")
                && let (Ok(rel), Ok(src)) = (path.strip_prefix(root), fs::read_to_string(&path))
            {
                out.push((rel.to_string_lossy().replace('\\', "/"), src));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/flight");
    let mut out = vec![];
    walk(&root, &root, &mut out);
    out
}

/// The generated page: counts per class, then every function.
fn page() -> String {
    let mut rows: Vec<&Entry> = REGISTRY.iter().collect();
    rows.sort_by_key(|&&(p, n, ..)| (p, n));
    let mut out = String::from(
        "# World marks, function by function\n\n\
         Generated from `game/app/src/flight/guidance/audit/registry.rs` by the test \
         `every_world_drawing_function_is_registered_with_one_class`. Do not edit it by hand. \
         To rewrite it, run that test with `CF_WRITE_WORLD_MARKS=1`. \
         [Guidance](guidance.md) explains the classes and the rules.\n\n\
         | Class | Functions |\n| --- | --- |\n",
    );
    for c in Class::ALL {
        let n = REGISTRY.iter().filter(|e| e.2 == c).count();
        out += &format!("| {} | {n} |\n", c.name());
    }
    out += &format!("| All | {} |\n", REGISTRY.len());
    out += "\n| File | Function | Class | Reason |\n| --- | --- | --- | --- |\n";
    for (p, n, c, r) in rows {
        out += &format!(
            "| `{p}` | `{n}` | {} | {} |\n",
            c.name(),
            r.replace('|', "\\|")
        );
    }
    out
}

#[test]
fn every_world_drawing_function_is_registered_with_one_class() {
    let files = flight();
    assert!(files.len() > 200, "found only {} files", files.len());
    let findings = audit(&files, REGISTRY);
    assert!(findings.is_empty(), "\n{}", findings.join("\n"));
    let doc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/world-marks.md");
    let expected = page();
    if std::env::var_os("CF_WRITE_WORLD_MARKS").is_some() {
        assert!(fs::write(&doc, &expected).is_ok());
    }
    let written = fs::read_to_string(&doc).unwrap_or_default();
    assert!(
        written == expected,
        "{} does not match the registry. Run with CF_WRITE_WORLD_MARKS=1",
        doc.display()
    );
}

fn file(path: &str, src: &str) -> Vec<(String, String)> {
    vec![(path.to_string(), src.to_string())]
}

fn one(path: &str, src: &str, registry: &[Entry]) -> Vec<String> {
    audit(&file(path, src), registry)
}

#[test]
fn a_new_unregistered_world_draw_fails() {
    let src = "fn reticle(m: &mut Mesh, at: Vec3) { m.tri(at, at, at, 0xffb638, 1.); }";
    assert_eq!(one("waters/loom.rs", src, &[]).len(), 1);
    let entry = [("waters/loom.rs", "reticle", Class::State, "test")];
    assert!(one("waters/loom.rs", src, &entry).is_empty());
    // Every way a function can reach a mesh is found.
    for src in [
        "fn a(m: &'a mut Mesh) {}",
        "fn a(m: & mut Mesh) {}",
        "fn a(m: &mut super::super::Mesh) {}",
        "fn a() -> Mesh { Mesh::default() }",
        "fn a<M: AsMut<Mesh>>(m: M) {}",
        "type Canvas = Mesh;\nfn a(c: &mut Canvas) {}",
        "fn a(draw: impl FnOnce(&mut Mesh)) {}",
        "fn a(v: &mut Vec<u8>) { let f = |m: &mut Mesh| m.tri(); }",
    ] {
        let found = one("scene/planted.rs", src, &[]);
        assert!(
            found.iter().any(|f| f.contains("`a` draws")),
            "{src}: {found:?}"
        );
    }
    // A pen borrows a mesh to draw with: its methods that touch the mesh
    // or draw through another pen method, and every function taking the
    // pen, are drawing functions.
    let pen = "struct Pen<'a> { m: &'a mut Mesh, x: f32 }\n\
               impl Pen<'_> { fn tri(&mut self) { self.m.tri(); } fn tri_n(&mut self) { self.tri(); }\n\
               fn scale(&self) -> f32 { self.x } }\n\
               fn body(p: &mut Pen) { p.tri(); }";
    let found = one("guardian.rs", pen, &[]);
    for name in ["Pen::tri", "Pen::tri_n", "body"] {
        assert!(
            found.iter().any(|f| f.contains(&format!("`{name}` draws"))),
            "{name}: {found:?}"
        );
    }
    assert!(
        !found.iter().any(|f| f.contains("`Pen::scale`")),
        "{found:?}"
    );
    // A struct that owns the frame's mesh draws only where it touches it;
    // a struct that only reads a mesh draws nothing.
    // A field whose name only starts like the mesh field is not the mesh.
    let live = "struct Live { moving: Mesh, moving_at: f32, open: bool }\n\
                impl Live { fn draw(&mut self) { animate(&mut self.moving); } fn event(&mut self) { self.draw(); }\n\
                fn tick(&mut self) { self.moving_at = 0.; } }\n\
                struct Frame<'a> { moving: &'a Mesh }\n\
                fn start() -> Live { Live { moving: Mesh::moving(), open: true } }\n\
                fn upload(f: Frame, scenery: &Mesh) {}";
    let found = one("window.rs", live, &[]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`Live::draw` draws"), "{found:?}");
    // Methods are named by their type, even with `impl Trait` in a
    // signature before them.
    let method = "fn wrap(m: &mut Mesh, draw: impl FnOnce(&mut Mesh)) {\n\
                  fn inner(m: &mut Mesh) {} draw(m) }\n\
                  impl<'a> Fish<'a> { fn scales(&self, m: &mut super::Mesh) {} }";
    let entry = [
        ("scene/carp.rs", "wrap", Class::Primitive, "test"),
        ("scene/carp.rs", "wrap::inner", Class::Primitive, "test"),
        ("scene/carp.rs", "Fish::scales", Class::Scenery, "test"),
    ];
    assert!(one("scene/carp.rs", method, &entry).is_empty());
    // Comments, nested ones included, test code and the interface are not
    // world draws. A test module declared in a `mod.rs` is test code.
    let quiet = "fn pick(c: u32) -> u32 { c }\n\
                 /* outer /* inner */ fn hidden(m: &mut Mesh) {} */\n\
                 #[cfg(test)]\nmod tests { fn a(m: &mut Mesh) {} }\n#[test]\nfn b() { fn c(m: &mut Mesh) {} }";
    assert!(one("scene/planted.rs", quiet, &[]).is_empty());
    assert!(one("hud/planted.rs", "fn d(m: &mut Mesh) {}", &[]).is_empty());
    let root = vec![
        (
            "mod.rs".to_string(),
            "#[cfg(test)]\nmod checks;".to_string(),
        ),
        ("checks.rs".to_string(), "fn e(m: &mut Mesh) {}".to_string()),
    ];
    assert!(audit(&root, &[]).is_empty());
}

#[test]
fn a_guidance_function_that_ignores_its_mark_fails() {
    let entry = [("scene/planted.rs", "notches", Class::Guidance, "test")];
    let check = |src: &str| one("scene/planted.rs", src, &entry).len();
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { if mark.shown() { m.tri(); } }"),
        0
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { aim(m, mark); }"),
        0
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { m.tri(); }"),
        1
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, _mark: Waymark) { m.tri(); }"),
        1
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { let _ = mark; m.tri(); }"),
        1
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { m.tri(self.mark); }"),
        1
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { drop(mark); }"),
        1
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { std::mem::drop(mark); }"),
        1
    );
    // Only `drop` itself discards the mark; a name that ends the same way
    // is an ordinary call.
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { raindrop(m, mark); }"),
        0
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, shown: bool) { if shown { m.tri(); } }"),
        1
    );
}

#[test]
fn any_other_function_that_reads_a_mark_fails() {
    let state = [
        ("scene/planted.rs", "notches", Class::State, "test"),
        ("scene/planted.rs", "aim", Class::Guidance, "test"),
    ];
    let aim = "\nfn aim(m: &mut Mesh, mark: Waymark) { mark.shown(); }";
    let check = |src: &str| one("scene/planted.rs", &format!("{src}{aim}"), &state).len();
    // Passing a mark on to a drawing function, or retiming it, is fine.
    assert_eq!(
        check("fn notches(m: &mut Mesh, mark: Waymark) { aim(m, mark.timed(1.)); }"),
        0
    );
    assert_eq!(
        check(
            "fn notches(m: &mut Mesh, mark: Waymark) { let mark = mark.stilled(true); aim(m, mark); }"
        ),
        0
    );
    assert_eq!(
        check("fn notches(m: &mut Mesh, w: World) { let mark = w.waymark(1.); aim(m, mark); }"),
        0
    );
    // One planted case per check: each names the finding it must raise.
    let mut misses = vec![];
    for (read, finding) in [
        (
            "if mark.shown() { m.tri(); }",
            "reads its mark with `.shown`",
        ),
        ("if o.shown () { m.tri(); }", "calls `.shown()`"),
        ("if o.marks() { m.tri(); }", "calls `.marks()`"),
        (
            "let g = w.guidance; m.tri(g);",
            "reads the world's guidance level",
        ),
        (
            "if Waymark::shown(o) { m.tri(); }",
            "calls a `Waymark::` method",
        ),
        ("m.tri(mark.dye(true, 1, 2));", "reads its mark with `.dye`"),
        (
            "m.tri(mark.timed(t).dye(true, 1, 2));",
            "reads its mark with `.dye`",
        ),
    ] {
        let src = format!("fn notches(m: &mut Mesh, mark: Waymark, w: World) {{ {read} }}{aim}");
        let found = one("scene/planted.rs", &src, &state);
        if !found.iter().any(|f| f.contains(finding)) {
            misses.push(format!("{read}: {found:?}"));
        }
    }
    assert!(misses.is_empty(), "\n{}", misses.join("\n"));
}

#[test]
fn the_parser_reads_awkward_source() {
    let entry = |name| [("scene/planted.rs", name, Class::Primitive, "test")];
    let mut misses = vec![];
    let mut quiet = |src: &str, registry: &[Entry]| {
        let found = one("scene/planted.rs", src, registry);
        if !found.is_empty() {
            misses.push(format!("{src}: {found:?}"));
        }
    };
    // A raw string with hashes and a quote inside hides its text.
    quiet(
        "fn a() { let s = r##\"say \"hi fn hidden(m: &mut Mesh) {} \"##; }",
        &[],
    );
    // A byte character literal holding a quote opens no string.
    let byte = "fn a() -> u8 { b'\"' }\nfn hidden(m: &mut Mesh) {}";
    quiet(byte, &entry("hidden"));
    // An escaped quote in a character literal closes after the escape, so
    // the brace in the next literal stays hidden.
    // A character of several bytes closes after its last byte.
    for chars in [
        "['\\'', '{']",
        "['\\'','{']",
        "[b'\\'', b'{']",
        "['\u{2014}','{']",
        "['\u{e9}', '{']",
        "['\u{1f3ee}','{']",
    ] {
        quiet(
            &format!("fn a() {{ let c = {chars}; }}\nfn hidden(m: &mut Mesh) {{}}"),
            &entry("hidden"),
        );
    }
    // A spaced test attribute is test code.
    quiet("#[cfg( test )]\nmod t { fn c(m: &mut Mesh) {} }", &[]);
    // `impl Trait` with a newline before `for` names the type.
    quiet(
        "impl Trait\nfor Fish { fn scales(&self, m: &mut Mesh) {} }",
        &entry("Fish::scales"),
    );
    // A `Waymark` parameter is found when the function returns a tuple.
    let guidance = [("scene/planted.rs", "notches", Class::Guidance, "test")];
    quiet(
        "fn notches(m: &mut Mesh, mark: Waymark) -> (f32, f32) { aim(m, mark); (0., 0.) }",
        &guidance,
    );
    // A tuple struct borrowing a mesh is a pen.
    let pen = "struct Pen<'a>(&'a mut Mesh);\n\
               impl Pen<'_> { fn tri(&mut self) { self.0.tri(); } }\nfn body(p: &mut Pen) {}";
    let found = one("guardian.rs", pen, &[]);
    for name in ["Pen::tri", "body"] {
        if !found.iter().any(|f| f.contains(&format!("`{name}` draws"))) {
            misses.push(format!("tuple pen {name}: {found:?}"));
        }
    }
    assert!(misses.is_empty(), "\n{}", misses.join("\n"));
}

#[test]
fn a_registered_function_that_was_deleted_fails() {
    let entry = [("scene/planted.rs", "notches", Class::Guidance, "test")];
    let findings = one("scene/planted.rs", "fn other() {}", &entry);
    assert_eq!(findings.len(), 1, "{findings:?}");
    let twice = [entry[0], entry[0]];
    let src = "fn notches(m: &mut Mesh, mark: Waymark) { mark.shown(); }";
    assert_eq!(one("scene/planted.rs", src, &twice).len(), 1);
}

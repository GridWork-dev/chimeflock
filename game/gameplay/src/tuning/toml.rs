//! A small TOML subset for tuning files: tables, arrays of tables, numbers,
//! plain strings, arrays and comments. Numbers keep their source text so a
//! build script can embed them as literals and a reload parses the same
//! digits, which gives identical bits either way.
//!
//! This file depends only on `std`. The build scripts include it by path.
use std::{
    collections::{HashMap, HashSet},
    fmt,
};

/// Longest dotted key or table path. The tracked keys are under 40.
pub const MAX_KEY: usize = 128;
/// Most values and headers one file may hold. The tracked files hold about
/// a hundred values. Together with the key cap this bounds the work a
/// hostile file can cause.
pub const MAX_VALUES: usize = 1024;
pub const MAX_HEADERS: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// Source digits. `float` is true when the text has a fraction or exponent.
    Number {
        text: String,
        float: bool,
    },
    Text(String),
    List(Vec<Value>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Dotted path. Array-of-table items add their index as a segment.
    pub key: String,
    pub value: Value,
    pub line: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub entries: Vec<Entry>,
    /// Number of items in each array of tables, keyed by its dotted path.
    pub arrays: Vec<(String, usize)>,
    /// Every `[table]` and `[[array]]` header path with its first line, so a
    /// reader can refuse a header nothing asked for, even an empty one.
    pub headers: Vec<(String, usize)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    /// The dotted key the error concerns, when one is known.
    pub key: Option<String>,
    pub message: String,
}

impl Error {
    pub fn at(line: usize, key: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            line,
            key: key.map(str::to_owned),
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.key {
            Some(key) if self.line > 0 => write!(f, "line {}: {key}: {}", self.line, self.message),
            Some(key) => write!(f, "{key}: {}", self.message),
            None => write!(f, "line {}: {}", self.line, self.message),
        }
    }
}

impl std::error::Error for Error {}

struct Cursor<'a> {
    text: &'a [u8],
    at: usize,
    line: usize,
}

fn bare(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }
    fn fail<T>(&self, message: impl Into<String>) -> Result<T, Error> {
        Err(Error::at(self.line, None, message))
    }
    /// Spaces and tabs only.
    fn blank(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.at += 1;
        }
    }
    fn comment(&mut self) {
        if self.peek() == Some(b'#') {
            while !matches!(self.peek(), None | Some(b'\n')) {
                self.at += 1;
            }
        }
    }
    fn newline(&mut self) -> bool {
        match self.peek() {
            Some(b'\n') => {
                self.at += 1;
                self.line += 1;
                true
            }
            Some(b'\r') if self.text.get(self.at + 1) == Some(&b'\n') => {
                self.at += 2;
                self.line += 1;
                true
            }
            _ => false,
        }
    }
    /// Blank space, comments and line breaks inside an array.
    fn gap(&mut self) {
        loop {
            self.blank();
            self.comment();
            if !self.newline() {
                return;
            }
        }
    }
    /// The rest of a line after a header or value: a comment or nothing.
    fn end_of_line(&mut self) -> Result<(), Error> {
        self.blank();
        self.comment();
        if self.peek().is_none() || self.newline() {
            Ok(())
        } else {
            self.fail("expected the end of the line")
        }
    }
    fn word(&mut self) -> Result<String, Error> {
        let start = self.at;
        while self.peek().is_some_and(bare) {
            self.at += 1;
        }
        if start == self.at {
            return self.fail("expected a key made of letters, digits and underscores");
        }
        let word = String::from_utf8_lossy(&self.text[start..self.at]).into_owned();
        if word.bytes().all(|c| c.is_ascii_digit()) {
            // Digit segments are reserved for array-of-table items.
            return Err(Error::at(
                self.line,
                Some(&word),
                "a key needs a letter or underscore",
            ));
        }
        Ok(word)
    }
    fn path(&mut self) -> Result<String, Error> {
        self.blank();
        let mut path = self.word()?;
        while self.peek() == Some(b'.') {
            self.at += 1;
            path.push('.');
            path.push_str(&self.word()?);
        }
        self.blank();
        long(self.line, &path)?;
        Ok(path)
    }
    fn number(&mut self) -> Result<Value, Error> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        let digits = |c: &mut Self| {
            let from = c.at;
            while c.peek().is_some_and(|d| d.is_ascii_digit()) {
                c.at += 1;
            }
            c.at - from
        };
        let whole = self.at;
        let count = digits(self);
        if count == 0 {
            return self.fail("expected a number");
        }
        if count > 1 && self.text[whole] == b'0' {
            return self.fail("a number cannot start with a leading zero");
        }
        let mut float = false;
        if self.peek() == Some(b'.') {
            self.at += 1;
            float = true;
            if digits(self) == 0 {
                return self.fail("write at least one digit after the decimal point");
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            float = true;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if digits(self) == 0 {
                return self.fail("expected exponent digits");
            }
        }
        if self.peek().is_some_and(|c| bare(c) || c == b'.') {
            return self.fail("unexpected character in a number");
        }
        let text = String::from_utf8_lossy(&self.text[start..self.at]).into_owned();
        Ok(Value::Number { text, float })
    }
    fn string(&mut self) -> Result<Value, Error> {
        self.at += 1;
        let start = self.at;
        while let Some(c) = self.peek() {
            match c {
                b'"' => {
                    let text = String::from_utf8_lossy(&self.text[start..self.at]).into_owned();
                    self.at += 1;
                    return Ok(Value::Text(text));
                }
                b'\\' | b'\n' | b'\r' => {
                    return self.fail("strings are one line with no escapes");
                }
                c if (c < 0x20 && c != b'\t') || c == 0x7f => {
                    return self.fail("strings cannot hold control characters");
                }
                _ => self.at += 1,
            }
        }
        self.fail("unterminated string")
    }
    fn list(&mut self, depth: usize) -> Result<Value, Error> {
        // Depth counts from zero at the outermost array.
        if depth >= 4 {
            return self.fail("arrays nest at most four deep");
        }
        self.at += 1;
        let mut items = Vec::new();
        loop {
            self.gap();
            if self.peek() == Some(b']') {
                self.at += 1;
                return Ok(Value::List(items));
            }
            items.push(self.value(depth + 1)?);
            self.gap();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {}
                _ => return self.fail("expected a comma or the end of the array"),
            }
        }
    }
    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        match self.peek() {
            Some(b'[') => self.list(depth),
            Some(b'"') => self.string(),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => self.fail("expected a number, a string or an array"),
        }
    }
}

/// Refuse a key or path longer than [`MAX_KEY`], naming its start.
fn long(line: usize, key: &str) -> Result<(), Error> {
    if key.len() <= MAX_KEY {
        return Ok(());
    }
    // Keys are ASCII, so any byte offset is a character boundary.
    let start = format!("{}...", key.get(..40).unwrap_or(key));
    Err(Error::at(
        line,
        Some(&start),
        format!("is longer than {MAX_KEY} characters"),
    ))
}

/// Every path seen so far, and every proper prefix of each, so a clash is
/// one set lookup per segment rather than a scan of the file.
#[derive(Default)]
struct Seen {
    values: HashSet<String>,
    above_values: HashSet<String>,
    headers: HashSet<String>,
    above_headers: HashSet<String>,
    arrays: HashMap<String, usize>,
}

/// `path` and each shorter dotted prefix of it.
fn prefixes(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('.')
        .map(|(i, _)| &path[..i])
        .chain(std::iter::once(path))
}

fn add_with_prefixes(set: &mut HashSet<String>, above: &mut HashSet<String>, path: &str) {
    for p in prefixes(path) {
        if p.len() < path.len() {
            above.insert(p.to_owned());
        }
    }
    set.insert(path.to_owned());
}

/// Why `path` cannot be a new table, if it collides with what came before.
fn header_clash(seen: &Seen, path: &str, repeated: bool) -> Option<&'static str> {
    if prefixes(path).any(|p| seen.values.contains(p)) {
        return Some("is already a value");
    }
    if prefixes(path).any(|p| p.len() < path.len() && seen.arrays.contains_key(p)) {
        return Some("cannot sit inside an array of tables");
    }
    let array = seen.arrays.contains_key(path);
    let table = seen.headers.contains(path) && !array;
    // The reverse of a table inside an array: an array of tables may not
    // gather a table or value written before it.
    if repeated && !array && (seen.above_headers.contains(path) || seen.above_values.contains(path))
    {
        return Some("cannot hold a table defined before it");
    }
    match (repeated, array, table) {
        (true, _, true) => Some("is already a table"),
        (false, true, _) => Some("is already an array of tables"),
        (false, _, true) => Some("table is defined twice"),
        _ => None,
    }
}

/// Why `key` cannot be a new value, if it collides with what came before.
fn key_clash(seen: &Seen, key: &str) -> Option<&'static str> {
    if seen.values.contains(key) {
        return Some("is defined twice");
    }
    (seen.headers.contains(key) || seen.above_headers.contains(key)).then_some("is already a table")
}

/// Parse a whole file. Keys may not repeat, tables may not reopen and a
/// value may not share a path with a table. A leading byte order mark is
/// ignored. Keys, values and headers are capped ([`MAX_KEY`],
/// [`MAX_VALUES`], [`MAX_HEADERS`]) and clashes are set lookups, so the work
/// grows linearly with the file.
pub fn parse(source: &str) -> Result<Document, Error> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut c = Cursor {
        text: source.as_bytes(),
        at: 0,
        line: 1,
    };
    let mut doc = Document::default();
    let mut seen = Seen::default();
    let mut table = String::new();
    loop {
        c.blank();
        c.comment();
        if c.newline() {
            continue;
        }
        let Some(next) = c.peek() else {
            return Ok(doc);
        };
        if next == b'[' {
            c.at += 1;
            let repeated = c.peek() == Some(b'[');
            if repeated {
                c.at += 1;
            }
            let path = c.path()?;
            let line = c.line;
            let keyed = |e: Error| Error {
                key: e.key.or_else(|| Some(path.clone())),
                ..e
            };
            for _ in 0..1 + usize::from(repeated) {
                if c.peek() != Some(b']') {
                    return Err(Error::at(
                        line,
                        Some(&path),
                        "expected ] after the table name",
                    ));
                }
                c.at += 1;
            }
            c.end_of_line().map_err(keyed)?;
            if let Some(why) = header_clash(&seen, &path, repeated) {
                return Err(Error::at(line, Some(&path), why));
            }
            if !seen.headers.contains(&path) {
                if seen.headers.len() >= MAX_HEADERS {
                    let why = format!("is past the {MAX_HEADERS} tables a file may hold");
                    return Err(Error::at(line, Some(&path), why));
                }
                add_with_prefixes(&mut seen.headers, &mut seen.above_headers, &path);
                doc.headers.push((path.clone(), line));
            }
            table = if repeated {
                let count = seen.arrays.entry(path.clone()).or_insert(0);
                *count += 1;
                let index = *count - 1;
                match doc.arrays.iter_mut().find(|(name, _)| *name == path) {
                    Some((_, n)) => *n = *count,
                    None => doc.arrays.push((path.clone(), 1)),
                }
                format!("{path}.{index}")
            } else {
                path
            };
            continue;
        }
        let line = c.line;
        let name = c.word()?;
        let key = if table.is_empty() {
            name
        } else {
            format!("{table}.{name}")
        };
        long(line, &key)?;
        let keyed = |e: Error| Error {
            key: e.key.or_else(|| Some(key.clone())),
            ..e
        };
        c.blank();
        if c.peek() != Some(b'=') {
            return Err(Error::at(line, Some(&key), "expected = after the key"));
        }
        c.at += 1;
        c.blank();
        let value = c.value(0).map_err(keyed)?;
        c.end_of_line().map_err(keyed)?;
        if let Some(why) = key_clash(&seen, &key) {
            return Err(Error::at(line, Some(&key), why));
        }
        if doc.entries.len() >= MAX_VALUES {
            let why = format!("is past the {MAX_VALUES} values a file may hold");
            return Err(Error::at(line, Some(&key), why));
        }
        add_with_prefixes(&mut seen.values, &mut seen.above_values, &key);
        doc.entries.push(Entry { key, value, line });
    }
}

pub fn camel(segment: &str) -> String {
    segment
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect()
}

/// The first segment of `key` below `prefix`, if `key` lies inside it.
fn child<'a>(prefix: &str, key: &'a str) -> Option<&'a str> {
    let rest = if prefix.is_empty() {
        key
    } else {
        key.strip_prefix(prefix)?.strip_prefix('.')?
    };
    rest.split('.').next()
}

/// Strings become borrowed `Cow`s, so a build can embed them as constants
/// and a reload can own them. Lists, nested or flat, are fixed-size arrays.
fn literal(value: &Value) -> String {
    match value {
        Value::Number { text, .. } => text.clone(),
        Value::Text(text) => format!("::std::borrow::Cow::Borrowed({text:?})"),
        Value::List(items) => {
            let inner: Vec<String> = items.iter().map(literal).collect();
            format!("[{}]", inner.join(", "))
        }
    }
}

impl Document {
    /// A Rust struct expression for build scripts. A table named `a_b`
    /// becomes a struct named `AB`, and an array of tables named `items`
    /// becomes a slice of `Items`. Field types come from the struct
    /// definitions, so a missing, extra or mistyped key fails to compile.
    pub fn rust_literal(&self, root: &str) -> String {
        self.rust_literal_with(root, &|path: &str| {
            camel(path.rsplit('.').next().unwrap_or(path))
        })
    }

    /// As [`Document::rust_literal`], with `name` choosing the struct name
    /// for each table from its dotted path.
    pub fn rust_literal_with(&self, root: &str, name: &dyn Fn(&str) -> String) -> String {
        self.struct_literal(root, "", name)
    }

    fn struct_literal(&self, name: &str, prefix: &str, types: &dyn Fn(&str) -> String) -> String {
        let mut fields: Vec<String> = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        let names = self
            .entries
            .iter()
            .map(|e| e.key.as_str())
            .chain(self.arrays.iter().map(|(k, _)| k.as_str()));
        for key in names {
            let Some(field) = child(prefix, key) else {
                continue;
            };
            if seen.contains(&field) || field.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            seen.push(field);
            let path = if prefix.is_empty() {
                field.to_owned()
            } else {
                format!("{prefix}.{field}")
            };
            let text = if let Some(entry) = self.entries.iter().find(|e| e.key == path) {
                literal(&entry.value)
            } else if let Some((_, count)) = self.arrays.iter().find(|(k, _)| *k == path) {
                let items: Vec<String> = (0..*count)
                    .map(|i| self.struct_literal(&types(&path), &format!("{path}.{i}"), types))
                    .collect();
                format!("::std::borrow::Cow::Borrowed(&[{}])", items.join(", "))
            } else {
                self.struct_literal(&types(&path), &path, types)
            };
            fields.push(format!("{field}: {text}"));
        }
        format!("{name} {{ {} }}", fields.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tables_numbers_arrays_and_comments() -> Result<(), Error> {
        let doc = parse(
            "# heading\n[a]\nx = -0.58 # m\ny = [0, 10, 22]\n\n[a.b]\nz = 1e-3\n[[c]]\nk = \"deck\"\nv = [\n  [1.0, 2.0], # one\n  [3.0, 4.0],\n]\n[[c]]\nk = \"pier\"\n",
        )?;
        let keys: Vec<&str> = doc.entries.iter().map(|e| e.key.as_str()).collect();
        assert_eq!(keys, ["a.x", "a.y", "a.b.z", "c.0.k", "c.0.v", "c.1.k"]);
        assert_eq!(doc.arrays, [("c".to_owned(), 2)]);
        assert_eq!(
            doc.entries[0].value,
            Value::Number {
                text: "-0.58".into(),
                float: true
            }
        );
        assert_eq!(doc.entries[4].line, 10);
        Ok(())
    }

    #[test]
    fn rejects_malformed_input_with_a_line() {
        for (source, line) in [
            ("x = 1.\n", 1),
            ("\nx = .5\n", 2),
            ("x = 01\n", 1),
            ("x = 1\nx = 2\n", 2),
            ("[a]\n[a]\n", 2),
            ("x = [1, 2\n", 2),
            ("x = 1 2\n", 1),
            ("x = \"a\\n\"\n", 1),
            ("x = { y = 1 }\n", 1),
            ("x.y = 1\n", 1),
            ("x = inf\n", 1),
        ] {
            assert_eq!(parse(source).map_err(|e| e.line), Err(line), "{source:?}");
        }
    }

    #[test]
    fn rejects_values_and_tables_that_share_a_path() {
        for (source, want) in [
            ("a = 1\n[a]\n", "line 2: a: is already a value"),
            ("[a]\nb = 1\n[a.b]\n", "line 3: a.b: is already a value"),
            ("[a.b]\n[a]\nb = 1\n", "line 3: a.b: is already a table"),
            ("[a]\n[[a]]\n", "line 2: a: is already a table"),
            ("[[a]]\n[a]\n", "line 2: a: is already an array of tables"),
            (
                "[[a]]\n[a.b]\n",
                "line 2: a.b: cannot sit inside an array of tables",
            ),
            (
                "[[a]]\n[[a.b]]\n",
                "line 2: a.b: cannot sit inside an array of tables",
            ),
            ("0 = 1\n", "line 1: 0: a key needs a letter or underscore"),
            ("[a.0]\n", "line 1: 0: a key needs a letter or underscore"),
            (
                "[a]\nx = 2.5.0\n",
                "line 2: a.x: unexpected character in a number",
            ),
            ("[a]\nx 1\n", "line 2: a.x: expected = after the key"),
            (
                "[a]\nx = 1 2\n",
                "line 2: a.x: expected the end of the line",
            ),
            (
                "[a]\nx = \"bell\u{7}\"\n",
                "line 2: a.x: strings cannot hold control characters",
            ),
        ] {
            let got = parse(source).map(|_| ()).map_err(|e| e.to_string());
            assert_eq!(got, Err(want.to_owned()), "{source:?}");
        }
        // The reverse order is refused too.
        let got = parse("[a.b]\n[[a]]\n")
            .map(|_| ())
            .map_err(|e| e.to_string());
        assert_eq!(
            got,
            Err("line 2: a: cannot hold a table defined before it".into())
        );
        let got = parse("[a]\nb.c = 1\n")
            .map(|_| ())
            .map_err(|e| e.to_string());
        assert_eq!(got, Err("line 2: a.b: expected = after the key".into()));
        // Repeated array items are fine, and a leading byte order mark is ignored.
        assert!(parse("[[a]]\nx = 1\n[[a]]\nx = 2\n").is_ok());
        assert_eq!(parse("\u{feff}x = 1\n").map(|d| d.entries.len()), Ok(1));
    }

    #[test]
    fn writes_nested_struct_literals_from_source_digits() -> Result<(), Error> {
        let doc = parse(
            "[motion]\nfly = 19.5\nrun_speed = 8.9\n[colony]\nreturn_speed = [23.0, 21.0]\n[[layout_item]]\nat = [1.0, -2.5]\n",
        )?;
        assert_eq!(
            doc.rust_literal("Feel"),
            "Feel { motion: Motion { fly: 19.5, run_speed: 8.9 }, colony: Colony { return_speed: [23.0, 21.0] }, layout_item: ::std::borrow::Cow::Borrowed(&[LayoutItem { at: [1.0, -2.5] }]) }"
        );
        // Strings are borrowed; nested lists stay fixed-size arrays.
        let doc = parse("kind = \"deck\"\npath = [\n  [1.0, 2.0],\n  [3.0, 4.0],\n]\n")?;
        assert_eq!(
            doc.rust_literal("Item"),
            "Item { kind: ::std::borrow::Cow::Borrowed(\"deck\"), path: [[1.0, 2.0], [3.0, 4.0]] }"
        );
        Ok(())
    }

    // A hostile file under the client's 64 KiB cap: one 32,000-character
    // table name and thousands of keys repeating it. Before the caps this
    // allocated about 255 MB and took seconds even optimized.
    #[test]
    fn a_hostile_file_is_refused_quickly_by_key() {
        let start = std::time::Instant::now();
        let long = "t".repeat(32_000);
        let keys: String = (0..4_191).map(|i| format!("k{i} = 1\n")).collect();
        let source = format!("[{long}]\n{keys}");
        let refused = parse(&source).err().map(|e| (e.line, e.message));
        assert_eq!(
            refused,
            Some((1, "is longer than 128 characters".to_owned()))
        );
        // Many short keys under one ordinary table hit the count cap.
        let many: String = (0..5_000).map(|i| format!("k{i} = 1\n")).collect();
        let error = parse(&format!("[t]\n{many}")).err();
        assert_eq!(
            error
                .as_ref()
                .map(|e| (e.line, e.key.as_deref(), e.message.as_str())),
            Some((
                1026,
                Some("t.k1024"),
                "is past the 1024 values a file may hold"
            ))
        );
        // Nested keys near the length cap still parse.
        let deep = format!("[{}]\nk = 1\n", ["seg"; 31].join("."));
        assert!(parse(&deep).is_ok());
        let took = start.elapsed();
        assert!(took < std::time::Duration::from_secs(1), "{took:?}");
    }

    #[test]
    fn arrays_nest_four_deep_and_no_further() {
        assert!(parse("x = [[[[1]]]]\n").is_ok());
        let got = parse("x = [[[[[1]]]]]\n")
            .map(|_| ())
            .map_err(|e| e.to_string());
        assert_eq!(got, Err("line 1: x: arrays nest at most four deep".into()));
    }
}

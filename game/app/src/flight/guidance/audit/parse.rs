//! Just enough Rust reading for the audit: blank comments, strings and
//! test code, then find functions, impl blocks, mesh holders and calls.
//! Offsets are preserved, so every span maps back to the source.

fn ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn blank(s: &mut [u8], from: usize, to: usize) {
    let to = to.min(s.len());
    for c in &mut s[from.min(to)..to] {
        if *c != b'\n' {
            *c = b' ';
        }
    }
}

/// Blank comments (nested block comments included) and the insides of
/// string and character literals, keeping every newline.
pub(super) fn code(src: &str) -> Vec<u8> {
    let s = src.as_bytes();
    let mut out = s.to_vec();
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if rest.starts_with(b"//") {
            let end = rest
                .iter()
                .position(|&c| c == b'\n')
                .map_or(s.len(), |n| i + n);
            blank(&mut out, i, end);
            i = end;
        } else if rest.starts_with(b"/*") {
            let mut depth = 0;
            let mut j = i;
            while j < s.len() {
                if s[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if s[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            blank(&mut out, i, j);
            i = j;
        } else if let Some((open, hashes)) = raw(s, i) {
            // `r"..."`, `r##"..."##` and `br#"..."#`.
            let mut close = b"\"".to_vec();
            close.extend(std::iter::repeat_n(b'#', hashes));
            let end = s[open..]
                .windows(close.len())
                .position(|w| w == close.as_slice())
                .map_or(s.len(), |n| open + n + close.len());
            blank(&mut out, open, end.saturating_sub(close.len()));
            i = end;
        } else if s[i] == b'"' {
            let mut j = i + 1;
            while j < s.len() && s[j] != b'"' {
                j += if s[j] == b'\\' { 2 } else { 1 };
            }
            blank(&mut out, i + 1, j);
            i = j + 1;
        } else if s[i] == b'\'' && (i == 0 || !ident(s[i - 1]) || byte(s, i)) {
            // A character literal, not a lifetime.
            let end = if rest.get(1) == Some(&b'\\') {
                // Skip the escaped character itself, which may be a quote.
                rest.get(3..)
                    .and_then(|r| r.iter().position(|&c| c == b'\''))
                    .map(|n| i + n + 4)
            } else {
                // One character, which may be up to four bytes long.
                let wide = match rest.get(1) {
                    Some(&b) if b >= 0xf0 => 4,
                    Some(&b) if b >= 0xe0 => 3,
                    Some(&b) if b >= 0xc0 => 2,
                    _ => 1,
                };
                (rest.get(1 + wide) == Some(&b'\'')).then_some(i + wide + 2)
            };
            if let Some(end) = end {
                blank(&mut out, i + 1, end - 1);
                i = end;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Is there a raw string at `i`? Returns where its text starts and its
/// number of `#`.
fn raw(s: &[u8], i: usize) -> Option<(usize, usize)> {
    let start = if s.get(i) == Some(&b'b') { i + 1 } else { i };
    if s.get(start) != Some(&b'r') || i > 0 && ident(s[i - 1]) {
        return None;
    }
    let hashes = s[start + 1..].iter().take_while(|&&c| c == b'#').count();
    (s.get(start + 1 + hashes) == Some(&b'"')).then_some((start + 2 + hashes, hashes))
}

/// Is the quote at `i` a byte literal such as `b'"'`?
fn byte(s: &[u8], i: usize) -> bool {
    i >= 1 && s[i - 1] == b'b' && (i == 1 || !ident(s[i - 2]))
}

/// The offset just past the bracket that closes the one at `open`.
pub(super) fn close(s: &[u8], open: usize) -> usize {
    let (a, b) = match s.get(open) {
        Some(b'(') => (b'(', b')'),
        Some(b'[') => (b'[', b']'),
        _ => (b'{', b'}'),
    };
    let mut depth = 0;
    for (i, &c) in s.iter().enumerate().skip(open) {
        if c == a {
            depth += 1;
        } else if c == b {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
    }
    s.len()
}

pub(super) fn words(s: &[u8]) -> Vec<(usize, &str)> {
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        if ident(s[i]) && (i == 0 || !ident(s[i - 1])) {
            let start = i;
            while i < s.len() && ident(s[i]) {
                i += 1;
            }
            if let Ok(w) = std::str::from_utf8(&s[start..i]) {
                out.push((start, w));
            }
        } else {
            i += 1;
        }
    }
    out
}

/// The next byte after `at` that is not whitespace.
pub(super) fn next(s: &[u8], at: usize) -> Option<(usize, u8)> {
    s.iter()
        .enumerate()
        .skip(at)
        .find(|(_, c)| !c.is_ascii_whitespace())
        .map(|(i, &c)| (i, c))
}

/// The last byte before `at` that is not whitespace.
pub(super) fn previous(s: &[u8], at: usize) -> Option<(usize, u8)> {
    s[..at]
        .iter()
        .enumerate()
        .rev()
        .find(|(_, c)| !c.is_ascii_whitespace())
        .map(|(i, &c)| (i, c))
}

/// Blank every `#[cfg(test)]` and `#[test]` item and return the names of
/// test-only module files it declares.
pub(super) fn without_tests(s: &mut [u8]) -> Vec<String> {
    let mut files = vec![];
    let mut from = 0;
    while let Some(at) = s[from..]
        .windows(2)
        .position(|w| w == b"#[")
        .map(|n| from + n)
    {
        // `#[test]` and `#[cfg(test)]`, spaced or not.
        let after = close(s, at + 1);
        let tag: Vec<u8> = s[at + 2..after - 1]
            .iter()
            .copied()
            .filter(|c| !c.is_ascii_whitespace())
            .collect();
        if tag != b"test" && tag != b"cfg(test)" {
            from = after;
            continue;
        }
        let semi = s[after..].iter().position(|&c| c == b';');
        let brace = s[after..].iter().position(|&c| c == b'{');
        let end = match (semi, brace) {
            (Some(a), b) if b.is_none_or(|b| a < b) => {
                let item = String::from_utf8_lossy(&s[after..after + a]).to_string();
                let item = item
                    .trim()
                    .trim_start_matches("pub(super) ")
                    .trim_start_matches("pub ");
                if let Some(name) = item.strip_prefix("mod ") {
                    files.push(name.trim().to_string());
                }
                after + a + 1
            }
            (_, Some(b)) => close(s, after + b),
            (_, None) => s.len(),
        };
        blank(s, at, end);
        from = end;
    }
    files
}

/// The opening brace of a function body, or `None` for a declaration.
fn body_start(s: &[u8], from: usize) -> Option<usize> {
    let mut depth = 0_i32;
    for (i, &c) in s.iter().enumerate().skip(from) {
        match c {
            b'(' | b'[' | b'<' => depth += 1,
            b')' | b']' => depth -= 1,
            b'>' if s[i - 1] != b'-' => depth -= 1,
            b'{' if depth <= 0 => return Some(i),
            b';' if depth <= 0 => return None,
            _ => {}
        }
    }
    None
}

/// The type an `impl` header names, without generics or a path.
fn implemented(head: &str) -> String {
    let head = head.split_whitespace().collect::<Vec<_>>().join(" ");
    let target = head.rsplit(" for ").next().unwrap_or("");
    let mut depth = 0;
    let mut plain = String::new();
    for c in target.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    plain
        .split_whitespace()
        .next()
        .unwrap_or("")
        .rsplit("::")
        .next()
        .unwrap_or("")
        .to_string()
}

/// `impl` blocks: an `impl` at item position, not `impl Trait` in a type.
fn impls(s: &[u8]) -> Vec<(usize, usize, String)> {
    let mut out = vec![];
    for (at, w) in words(s) {
        if w != "impl" {
            continue;
        }
        let item = previous(s, at).is_none_or(|(_, c)| matches!(c, b'}' | b';' | b'{' | b']'));
        if !item {
            continue;
        }
        let Some(open) = s[at..].iter().position(|&c| c == b'{').map(|n| at + n) else {
            continue;
        };
        let head = String::from_utf8_lossy(&s[at + 4..open]).to_string();
        if !head.contains(';') {
            out.push((open, close(s, open), implemented(&head)));
        }
    }
    out
}

#[derive(Debug)]
pub(super) struct Function {
    /// `name`, `Type::name` inside an impl or `outer::name` inside a
    /// function.
    pub name: String,
    pub signature: String,
    /// The body, braces included.
    pub body: String,
    /// The type of the impl block it belongs to, if any.
    pub owner: Option<String>,
}

/// Every function with a body, named by its innermost container.
pub(super) fn functions(s: &[u8]) -> Vec<Function> {
    let all = words(s);
    let blocks = impls(s);
    let mut fns: Vec<(usize, usize, usize, String)> = vec![];
    for (k, &(at, w)) in all.iter().enumerate() {
        if w == "fn"
            && let Some(&(_, name)) = all.get(k + 1)
            && next(s, at + 2).is_some_and(|(i, _)| s[i..].starts_with(name.as_bytes()))
            && let Some(open) = body_start(s, at)
        {
            fns.push((at, open, close(s, open), name.to_string()));
        }
    }
    let mut spans: Vec<(usize, usize, String, bool)> = blocks
        .iter()
        .map(|(o, e, n)| (*o, *e, n.clone(), true))
        .collect();
    for (_, open, end, name) in &fns {
        spans.push((*open, *end, name.clone(), false));
    }
    fns.into_iter()
        .map(|(at, open, end, name)| {
            let outer = spans
                .iter()
                .filter(|(o, e, ..)| *o < at && at < *e)
                .min_by_key(|(o, e, ..)| e - o);
            let owner = outer.filter(|o| o.3).map(|o| o.2.clone());
            let name = match outer {
                Some((_, _, o, _)) => format!("{o}::{name}"),
                None => name,
            };
            Function {
                name,
                signature: String::from_utf8_lossy(&s[at..open])
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                body: String::from_utf8_lossy(&s[open..end]).to_string(),
                owner,
            }
        })
        .collect()
}

/// `type Name = ...;` aliases and `struct Name { field: Type }` fields.
pub(super) fn aliases(s: &[u8]) -> Vec<(String, String)> {
    let all = words(s);
    let mut out = vec![];
    for (k, &(at, w)) in all.iter().enumerate() {
        if w == "type"
            && let Some(&(_, name)) = all.get(k + 1)
            && let Some(eq) = s[at..].iter().position(|&c| c == b'=')
            && let Some(semi) = s[at..].iter().position(|&c| c == b';')
            && eq < semi
        {
            out.push((
                name.to_string(),
                String::from_utf8_lossy(&s[at + eq + 1..at + semi]).to_string(),
            ));
        }
    }
    out
}

/// Structs and the text of each field: `(struct, field, type)`. A tuple
/// struct's fields are named `0`, `1` and so on.
pub(super) fn fields(s: &[u8]) -> Vec<(String, String, String)> {
    let all = words(s);
    let mut out = vec![];
    for (k, &(at, w)) in all.iter().enumerate() {
        if w != "struct" {
            continue;
        }
        let Some(&(_, name)) = all.get(k + 1) else {
            continue;
        };
        let Some(open) = s[at..]
            .iter()
            .position(|&c| matches!(c, b'{' | b'(' | b';'))
            .map(|n| at + n)
            .filter(|&o| s[o] != b';')
        else {
            continue;
        };
        let tuple = s[open] == b'(';
        let body = String::from_utf8_lossy(&s[open + 1..close(s, open) - 1]).to_string();
        let mut depth = 0;
        let mut field = String::new();
        let mut index = 0;
        let mut push = |field: &str| {
            if tuple {
                if !field.trim().is_empty() {
                    out.push((
                        name.to_string(),
                        index.to_string(),
                        field.trim().to_string(),
                    ));
                    index += 1;
                }
            } else if let Some((n, ty)) = field.split_once(':') {
                let n = n.trim().rsplit(' ').next().unwrap_or("").to_string();
                out.push((name.to_string(), n, ty.trim().to_string()));
            }
        };
        for c in body.chars() {
            match c {
                '<' | '(' | '[' => depth += 1,
                '>' | ')' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    push(&field);
                    field.clear();
                    continue;
                }
                _ => {}
            }
            field.push(c);
        }
        push(&field);
    }
    out
}

/// Follow `.method(..).field` after `at` and return each name in turn.
pub(super) fn chain(s: &[u8], mut at: usize) -> Vec<String> {
    let mut names = vec![];
    while let Some((dot, b'.')) = next(s, at) {
        // `..` is a range, not a member.
        if s.get(dot + 1) == Some(&b'.') {
            break;
        }
        let Some((start, c)) = next(s, dot + 1) else {
            break;
        };
        if !ident(c) {
            break;
        }
        let mut end = start;
        while end < s.len() && ident(s[end]) {
            end += 1;
        }
        names.push(String::from_utf8_lossy(&s[start..end]).to_string());
        match next(s, end) {
            Some((open, b'(')) => at = close(s, open),
            _ => at = end,
        }
    }
    names
}

/// Each call in `body`: the callee path as written and the span of its
/// arguments. Method calls keep their leading dot, such as `.draw`.
pub(super) fn calls(s: &[u8]) -> Vec<(String, usize, usize)> {
    let mut out = vec![];
    for (at, _) in words(s) {
        let mut end = at;
        while end < s.len() && ident(s[end]) {
            end += 1;
        }
        let Some((open, b'(')) = next(s, end) else {
            continue;
        };
        // Walk back over a `path::` prefix.
        let mut start = at;
        while start >= 2 && &s[start - 2..start] == b"::" {
            let mut k = start - 2;
            while k > 0 && ident(s[k - 1]) {
                k -= 1;
            }
            start = k;
        }
        if start > 0 && ident(s[start - 1]) {
            continue;
        }
        let dot = previous(s, start).is_some_and(|(_, c)| c == b'.');
        let path = String::from_utf8_lossy(&s[start..end]).to_string();
        out.push((
            if dot { format!(".{path}") } else { path },
            open + 1,
            close(s, open) - 1,
        ));
    }
    out
}

/// How `text` names a type, occurrence by occurrence.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ref {
    /// `&Mesh`, `&'a Mesh`: only reads one.
    Shared,
    /// `&mut Mesh` in any spelling.
    Mut,
    /// An owned or returned `Mesh`, `Mesh::new()` or a generic bound.
    Owned,
}

pub(super) fn refs(text: &str, ty: &str) -> Vec<Ref> {
    let s = text.as_bytes();
    let mut out = vec![];
    for &(at, w) in &words(s) {
        if w != ty {
            continue;
        }
        // Step back over a `path::` prefix.
        let mut start = at;
        while start >= 2 && &s[start - 2..start] == b"::" {
            let mut k = start - 2;
            while k > 0 && ident(s[k - 1]) {
                k -= 1;
            }
            start = k;
        }
        let word_before = |at: usize| {
            previous(s, at).filter(|&(_, c)| ident(c)).map(|(i, _)| {
                let mut k = i;
                while k > 0 && ident(s[k - 1]) {
                    k -= 1;
                }
                (k, &s[k..=i])
            })
        };
        let mut at = start;
        let mutable = match word_before(at) {
            Some((k, b"mut")) => {
                at = k;
                true
            }
            _ => false,
        };
        // Over a lifetime: `&'a mut Mesh`.
        if let Some((k, _)) = word_before(at)
            && k > 0
            && s[k - 1] == b'\''
        {
            at = k - 1;
        }
        out.push(match previous(s, at) {
            Some((_, b'&')) if mutable => Ref::Mut,
            Some((_, b'&')) => Ref::Shared,
            _ => Ref::Owned,
        });
    }
    out
}

/// Whole-word occurrence of `name` in `text`.
pub(super) fn mentions(text: &str, name: &str) -> bool {
    words(text.as_bytes()).iter().any(|&(_, w)| w == name)
}

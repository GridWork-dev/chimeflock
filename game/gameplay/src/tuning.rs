//! Tuning files. The tracked TOML files under `content/tuning` are the source
//! of truth. Build scripts embed them as constants, and a development client
//! can parse an edited copy with [`Reader`]. Nothing here reads the disk or
//! keeps state between calls.
pub mod toml;

use std::borrow::Cow;
pub use toml::{Document, Error, Value};

/// A number type a tuning key can hold.
pub trait Scalar: Copy + PartialOrd + std::fmt::Display {
    /// Whether the source must be written with a decimal point.
    const FLOAT: bool;
    fn read(text: &str) -> Option<Self>;
}

impl Scalar for f32 {
    const FLOAT: bool = true;
    fn read(text: &str) -> Option<Self> {
        text.parse::<f32>().ok().filter(|v| v.is_finite())
    }
}

macro_rules! integer {
    ($($t:ty),*) => {$(
        impl Scalar for $t {
            const FLOAT: bool = false;
            fn read(text: &str) -> Option<Self> {
                text.parse().ok()
            }
        }
    )*};
}
integer!(u8, u16, i8);

/// A group of keys read from one table.
pub trait Table: Sized {
    fn read(r: &mut Reader<'_>, prefix: &str) -> Result<Self, Error>;
}

pub fn join(prefix: &str, field: &str) -> String {
    if prefix.is_empty() {
        field.to_owned()
    } else {
        format!("{prefix}.{field}")
    }
}

/// Typed, range-checked lookups over a parsed file. Every key must be read
/// exactly once; [`Reader::finish`] rejects anything left over.
pub struct Reader<'a> {
    doc: &'a Document,
    used: Vec<bool>,
    /// Tables a schema asked for. Any other header is refused.
    tables: Vec<String>,
}

impl<'a> Reader<'a> {
    pub fn new(doc: &'a Document) -> Self {
        Self {
            doc,
            used: vec![false; doc.entries.len()],
            tables: Vec::new(),
        }
    }

    fn entry(&mut self, key: &str) -> Result<&'a toml::Entry, Error> {
        let doc = self.doc;
        let index = doc
            .entries
            .iter()
            .position(|e| e.key == key)
            .ok_or_else(|| Error::at(0, Some(key), "is missing"))?;
        self.used[index] = true;
        Ok(&doc.entries[index])
    }

    fn scalar<T: Scalar>(
        key: &str,
        line: usize,
        value: &Value,
        min: T,
        max: T,
    ) -> Result<T, Error> {
        let fail = |message: String| Error::at(line, Some(key), message);
        let Value::Number { text, float } = value else {
            return Err(fail("expected a number".into()));
        };
        if *float != T::FLOAT {
            return Err(fail(if T::FLOAT {
                format!("write {text} with a decimal point, for example {text}.0")
            } else {
                format!("expected a whole number, found {text}")
            }));
        }
        let v = T::read(text).ok_or_else(|| fail(format!("{text} is not a usable number")))?;
        if v < min || v > max {
            return Err(fail(format!("{text} is outside the range {min} to {max}")));
        }
        Ok(v)
    }

    pub fn number<T: Scalar>(&mut self, key: &str, min: T, max: T) -> Result<T, Error> {
        let e = self.entry(key)?;
        Self::scalar(key, e.line, &e.value, min, max)
    }

    pub fn list<T: Scalar, const N: usize>(
        &mut self,
        key: &str,
        min: T,
        max: T,
    ) -> Result<[T; N], Error> {
        let e = self.entry(key)?;
        let Value::List(items) = &e.value else {
            return Err(Error::at(
                e.line,
                Some(key),
                format!("expected an array of {N} numbers"),
            ));
        };
        if items.len() != N {
            return Err(Error::at(
                e.line,
                Some(key),
                format!("expected {N} numbers, found {}", items.len()),
            ));
        }
        let mut out = [min; N];
        for (slot, item) in out.iter_mut().zip(items) {
            *slot = Self::scalar(key, e.line, item, min, max)?;
        }
        Ok(out)
    }

    /// A one-line string.
    pub fn text(&mut self, key: &str) -> Result<Cow<'static, str>, Error> {
        let e = self.entry(key)?;
        match &e.value {
            Value::Text(text) if !text.trim().is_empty() => Ok(Cow::Owned(text.clone())),
            Value::Text(_) => Err(Error::at(e.line, Some(key), "cannot be empty")),
            _ => Err(Error::at(e.line, Some(key), "expected a string in quotes")),
        }
    }

    /// A string that must be one of `options`.
    pub fn choice(&mut self, key: &str, options: &[&str]) -> Result<Cow<'static, str>, Error> {
        let line = self.entry(key)?.line;
        let text = self.text(key)?;
        if options.contains(&text.as_ref()) {
            Ok(text)
        } else {
            let list = options.join(", ");
            Err(Error::at(
                line,
                Some(key),
                format!("{text} is not one of {list}"),
            ))
        }
    }

    /// A fixed number of fixed-size number arrays, for example `M` points.
    pub fn grid<T: Scalar, const N: usize, const M: usize>(
        &mut self,
        key: &str,
        min: T,
        max: T,
    ) -> Result<[[T; N]; M], Error> {
        let e = self.entry(key)?;
        let fail = |message: String| Error::at(e.line, Some(key), message);
        let Value::List(rows) = &e.value else {
            return Err(fail(format!("expected {M} arrays of {N} numbers")));
        };
        if rows.len() != M {
            return Err(fail(format!("expected {M} rows, found {}", rows.len())));
        }
        let mut out = [[min; N]; M];
        for (slot, row) in out.iter_mut().zip(rows) {
            let Value::List(items) = row else {
                return Err(fail(format!(
                    "expected an array of {N} numbers in each row"
                )));
            };
            if items.len() != N {
                return Err(fail(format!(
                    "expected {N} numbers in each row, found {}",
                    items.len()
                )));
            }
            for (cell, item) in slot.iter_mut().zip(items) {
                *cell = Self::scalar(key, e.line, item, min, max)?;
            }
        }
        Ok(out)
    }

    /// Every item of an array of tables, in file order. An absent array is
    /// empty; a schema that needs items checks the count itself.
    pub fn items<T: Table + Clone>(&mut self, key: &str) -> Result<Cow<'static, [T]>, Error> {
        self.tables.push(key.to_owned());
        let doc = self.doc;
        let count = doc
            .arrays
            .iter()
            .find(|(name, _)| name == key)
            .map_or(0, |(_, count)| *count);
        if count == 0 && doc.entries.iter().any(|e| e.key == key) {
            let line = doc
                .entries
                .iter()
                .find(|e| e.key == key)
                .map_or(0, |e| e.line);
            return Err(Error::at(
                line,
                Some(key),
                "expected [[tables]], found a value",
            ));
        }
        // A single [table] header is not an array of tables, even an empty one.
        if count == 0
            && let Some((_, line)) = doc.headers.iter().find(|(name, _)| name == key)
        {
            return Err(Error::at(
                *line,
                Some(key),
                "expected [[tables]], found a [table]",
            ));
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            out.push(T::read(self, &format!("{key}.{i}"))?);
        }
        Ok(Cow::Owned(out))
    }

    pub fn table<T: Table>(&mut self, key: &str) -> Result<T, Error> {
        self.tables.push(key.to_owned());
        T::read(self, key)
    }

    /// Reject keys and headers no table asked for, so a typo cannot pass
    /// silently, even as an empty `[table]` or an `[[array]]`.
    pub fn finish(self) -> Result<(), Error> {
        let key = self
            .used
            .iter()
            .position(|used| !used)
            .map(|i| &self.doc.entries[i])
            .map(|e| (e.line, e.key.as_str(), "is not a known key"));
        let header = self
            .doc
            .headers
            .iter()
            .find(|(path, _)| !self.tables.contains(path))
            .map(|(path, line)| (*line, path.as_str(), "is not a known table"));
        let first = match (key, header) {
            (Some(a), Some(b)) => Some(if b.0 < a.0 { b } else { a }),
            (a, b) => a.or(b),
        };
        match first {
            Some((line, key, why)) => Err(Error::at(line, Some(key), why)),
            None => Ok(()),
        }
    }
}

/// Parse a whole file into the root table `T`.
pub fn read<T: Table>(source: &str) -> Result<T, Error> {
    let doc = toml::parse(source)?;
    let mut r = Reader::new(&doc);
    let value = T::read(&mut r, "")?;
    r.finish()?;
    Ok(value)
}

/// Declare tuning tables. Each field names how it is read and its range:
/// `number(min, max)`, `list(min, max)` for a fixed array, `grid(min, max)`
/// for a fixed array of fixed arrays, `text()`, `choice(&[...])`, `items()` for an
/// array of tables, or `table()`. Tables derive `Clone`; add
/// `#[derive(Copy)]` to a table that holds no strings or slices.
/// The struct names must match the table names in the file (see
/// [`Document::rust_literal`]).
#[macro_export]
macro_rules! tuning_tables {
    ($(
        $(#[$doc:meta])*
        $name:ident {
            $( $(#[$field_doc:meta])* $field:ident : $ty:ty = $how:ident ( $($arg:expr),* ) ),* $(,)?
        }
    )*) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $( $(#[$field_doc])* pub $field: $ty, )*
        }
        impl $crate::tuning::Table for $name {
            fn read(
                r: &mut $crate::tuning::Reader<'_>,
                prefix: &str,
            ) -> Result<Self, $crate::tuning::Error> {
                Ok(Self {
                    $( $field: r.$how(&$crate::tuning::join(prefix, stringify!($field)) $(, $arg)*)?, )*
                })
            }
        }
    )*};
}

#[cfg(test)]
mod tests {
    use super::*;

    tuning_tables! {
        Root { a: A = table(), b: [u16; 2] = list(0, 100) }
        A { x: f32 = number(0., 10.), n: u8 = number(1, 5) }
        Map { name: Cow<'static, str> = text(), item: Cow<'static, [Item]> = items() }
        Item {
            kind: Cow<'static, str> = choice(&["deck", "pier"]),
            path: [[f32; 2]; 2] = grid(-10., 10.),
        }
    }

    #[test]
    fn reads_strings_arrays_of_tables_and_nested_arrays() -> Result<(), Error> {
        let map: Map = read(
            "name = \"canal\"\n[[item]]\nkind = \"deck\"\npath = [\n  [1.0, 2.0],\n  [3.0, -4.0],\n]\n[[item]]\nkind = \"pier\"\npath = [[0.0, 0.0], [5.0, 5.0]]\n",
        )?;
        assert_eq!(map.name, "canal");
        assert_eq!(map.item.len(), 2);
        assert_eq!(map.item[0].kind, "deck");
        assert_eq!(map.item[0].path, [[1., 2.], [3., -4.]]);
        assert_eq!(map.item[1].path, [[0., 0.], [5., 5.]]);
        let check = |source: &str, want: &str| {
            let got = read::<Map>(source).map(|_| ()).map_err(|e| e.to_string());
            assert_eq!(got, Err(want.to_owned()), "{source:?}");
        };
        check("name = 3\n", "line 1: name: expected a string in quotes");
        check("name = \" \"\n", "line 1: name: cannot be empty");
        check(
            "name = \"a\"\n[[item]]\nkind = \"wall\"\npath = []\n",
            "line 3: item.0.kind: wall is not one of deck, pier",
        );
        check(
            "name = \"a\"\n[[item]]\nkind = \"deck\"\npath = [[1.0, 2.0]]\n",
            "line 4: item.0.path: expected 2 rows, found 1",
        );
        check(
            "name = \"a\"\n[[item]]\nkind = \"deck\"\npath = [[1.0], [2.0, 3.0]]\n",
            "line 4: item.0.path: expected 2 numbers in each row, found 1",
        );
        check(
            "name = \"a\"\n[[item]]\nkind = \"deck\"\npath = [[1.0, 20.0], [0.0, 0.0]]\n",
            "line 4: item.0.path: 20.0 is outside the range -10 to 10",
        );
        check(
            "name = \"a\"\n[[item]]\nkind = \"deck\"\n",
            "item.0.path: is missing",
        );
        check(
            "name = \"a\"\nitem = 1\n",
            "line 2: item: expected [[tables]], found a value",
        );
        // A single [table] where an array of tables belongs, empty or not.
        check(
            "name = \"a\"\n[item]\n",
            "line 2: item: expected [[tables]], found a [table]",
        );
        check(
            "name = \"a\"\n[item]\nkind = \"deck\"\npath = [[1.0, 2.0], [3.0, 4.0]]\n",
            "line 2: item: expected [[tables]], found a [table]",
        );
        Ok(())
    }

    #[test]
    fn errors_name_the_key() {
        let check = |source: &str, want: &str| {
            let got = read::<Root>(source).map(|_| ()).map_err(|e| e.to_string());
            assert_eq!(got, Err(want.to_owned()), "{source:?}");
        };
        check(
            "b = [1, 2]\n[a]\nx = 11.0\nn = 2\n",
            "line 3: a.x: 11.0 is outside the range 0 to 10",
        );
        check(
            "b = [1, 2]\n[a]\nx = 1\nn = 2\n",
            "line 3: a.x: write 1 with a decimal point, for example 1.0",
        );
        check(
            "b = [1, 2]\n[a]\nx = 1.0\nn = 2.0\n",
            "line 4: a.n: expected a whole number, found 2.0",
        );
        check(
            "b = [1]\n[a]\nx = 1.0\nn = 2\n",
            "line 1: b: expected 2 numbers, found 1",
        );
        check("b = [1, 2]\n[a]\nx = 1.0\n", "a.n: is missing");
        check(
            "b = [1, 2]\n[a]\nx = 1.0\nn = 2\nm = 3\n",
            "line 5: a.m: is not a known key",
        );
        check(
            "b = [1, 2]\n[a]\nx = 1e40\nn = 2\n",
            "line 3: a.x: 1e40 is not a usable number",
        );
        // A malformed value still names the key it belongs to.
        check(
            "b = [1, 2]\n[a]\nx = 2.5.0\nn = 2\n",
            "line 3: a.x: unexpected character in a number",
        );
        check(
            "b = [1, 2]\n[a]\nx 1.0\nn = 2\n",
            "line 3: a.x: expected = after the key",
        );
        // Headers nothing asked for are refused, even when empty.
        for header in ["[typo]", "[[typo]]", "[a.extra]"] {
            let path = header.trim_matches(['[', ']']);
            check(
                &format!("b = [1, 2]\n[a]\nx = 1.0\nn = 2\n{header}\n"),
                &format!("line 5: {path}: is not a known table"),
            );
        }
    }

    #[test]
    fn parsed_digits_match_compiled_literals() -> Result<(), Error> {
        let r: Root = read("b = [0, 22]\n[a]\nx = 0.115\nn = 3\n")?;
        assert_eq!(r.a.x.to_bits(), 0.115_f32.to_bits());
        assert_eq!(r.b, [0, 22]);
        Ok(())
    }
}

//! Minimal TOML parser using only `std`, tailored for course data files
//! (such as `quizzes/NN-slug.toml`).
//!
//! Supports tables (`[table]`), arrays of tables (`[[question]]`), basic
//! strings (`"..."`), multiline basic strings (`"""..."""`), literal strings
//! (`'...'`), multiline literal strings (`'''...'''`), booleans, signed
//! integers, arrays (`[...]`), and `#` comments.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum TomlValue {
    String(String),
    Integer(i64),
    Bool(bool),
    Array(Vec<TomlValue>),
    Table(BTreeMap<String, TomlValue>),
}

impl TomlValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[TomlValue]> {
        match self {
            Self::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<&BTreeMap<String, TomlValue>> {
        match self {
            Self::Table(map) => Some(map),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&TomlValue> {
        self.as_table()?.get(key)
    }
}

pub fn parse(input: &str) -> Result<TomlValue, String> {
    let normalized = input.replace("\r\n", "\n");
    let mut parser = Parser {
        src: normalized.as_bytes(),
        pos: 0,
        line: 1,
    };
    let mut root = BTreeMap::new();
    let mut current_path: Vec<PathSeg> = Vec::new();

    loop {
        parser.skip_ws_and_comments();
        let Some(b) = parser.peek() else {
            break;
        };
        if b == b'[' {
            if parser.peek_at(1) == Some(b'[') {
                parser.pos += 2;
                let keys = parser.parse_key_path()?;
                parser.skip_inline_ws();
                if !parser.consume_bytes(b"]]") {
                    return Err(parser.err("expected ']]' closing array-of-tables header"));
                }
                parser.expect_line_end()?;
                current_path = push_array_table(&mut root, &keys)?;
            } else {
                parser.pos += 1;
                let keys = parser.parse_key_path()?;
                parser.skip_inline_ws();
                if parser.next_byte() != Some(b']') {
                    return Err(parser.err("expected ']' closing table header"));
                }
                parser.expect_line_end()?;
                current_path = ensure_table_path(&mut root, &keys)?;
            }
        } else {
            let keys = parser.parse_key_path()?;
            parser.skip_inline_ws();
            if parser.next_byte() != Some(b'=') {
                return Err(parser.err("expected '=' after key"));
            }
            parser.skip_inline_ws();
            let value = parser.parse_value()?;
            parser.expect_line_end()?;
            let target = resolve_table_mut(&mut root, &current_path)?;
            insert_dotted(target, &keys, value)?;
        }
    }

    Ok(TomlValue::Table(root))
}

#[derive(Debug, Clone)]
enum PathSeg {
    Key(String),
    ArrayLast(String),
}

fn ensure_table_path(
    root: &mut BTreeMap<String, TomlValue>,
    keys: &[String],
) -> Result<Vec<PathSeg>, String> {
    let mut cur = root;
    let mut path = Vec::with_capacity(keys.len());
    for key in keys {
        let entry = cur
            .entry(key.clone())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        match entry {
            TomlValue::Table(t) => {
                cur = t;
                path.push(PathSeg::Key(key.clone()));
            }
            TomlValue::Array(arr) => {
                let last = arr
                    .last_mut()
                    .ok_or_else(|| format!("empty array table '{key}'"))?;
                let TomlValue::Table(t) = last else {
                    return Err(format!("'{key}' is not a table"));
                };
                cur = t;
                path.push(PathSeg::ArrayLast(key.clone()));
            }
            _ => return Err(format!("key '{key}' is already defined as a non-table")),
        }
    }
    Ok(path)
}

fn push_array_table(
    root: &mut BTreeMap<String, TomlValue>,
    keys: &[String],
) -> Result<Vec<PathSeg>, String> {
    if keys.is_empty() {
        return Err("empty array-of-tables header".to_string());
    }
    let (last_key, prefix) = keys
        .split_last()
        .ok_or_else(|| "empty array-of-tables header".to_string())?;
    let mut path = ensure_table_path(root, prefix)?;
    let parent = resolve_table_mut(root, &path)?;
    let entry = parent
        .entry(last_key.clone())
        .or_insert_with(|| TomlValue::Array(Vec::new()));
    let TomlValue::Array(arr) = entry else {
        return Err(format!("'{last_key}' is already defined as a non-array"));
    };
    arr.push(TomlValue::Table(BTreeMap::new()));
    path.push(PathSeg::ArrayLast(last_key.clone()));
    Ok(path)
}

fn resolve_table_mut<'a>(
    root: &'a mut BTreeMap<String, TomlValue>,
    path: &[PathSeg],
) -> Result<&'a mut BTreeMap<String, TomlValue>, String> {
    let mut cur = root;
    for seg in path {
        match seg {
            PathSeg::Key(k) => match cur.get_mut(k) {
                Some(TomlValue::Table(t)) => cur = t,
                _ => return Err(format!("internal error resolving table '{k}'")),
            },
            PathSeg::ArrayLast(k) => match cur.get_mut(k) {
                Some(TomlValue::Array(arr)) => match arr.last_mut() {
                    Some(TomlValue::Table(t)) => cur = t,
                    _ => return Err(format!("internal error resolving array table '{k}'")),
                },
                _ => return Err(format!("internal error resolving array '{k}'")),
            },
        }
    }
    Ok(cur)
}

fn insert_dotted(
    table: &mut BTreeMap<String, TomlValue>,
    keys: &[String],
    value: TomlValue,
) -> Result<(), String> {
    let Some((last, prefix)) = keys.split_last() else {
        return Err("empty key".to_string());
    };
    let mut cur = table;
    for k in prefix {
        let entry = cur
            .entry(k.clone())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        let TomlValue::Table(next) = entry else {
            return Err(format!("key '{k}' is not a table"));
        };
        cur = next;
    }
    if cur.contains_key(last) {
        return Err(format!("duplicate TOML key '{last}'"));
    }
    cur.insert(last.clone(), value);
    Ok(())
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
    line: usize,
}

impl<'a> Parser<'a> {
    fn err(&self, msg: &str) -> String {
        format!("TOML line {}: {msg}", self.line)
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.src.get(self.pos + offset).copied()
    }

    fn next_byte(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
        }
        Some(b)
    }

    fn consume_bytes(&mut self, expected: &[u8]) -> bool {
        if self.src[self.pos..].starts_with(expected) {
            for &b in expected {
                if b == b'\n' {
                    self.line += 1;
                }
            }
            self.pos += expected.len();
            true
        } else {
            false
        }
    }

    fn skip_inline_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    fn skip_ws_and_comments(&mut self) {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\n') => {
                    self.next_byte();
                }
                Some(b'#') => {
                    while let Some(b) = self.next_byte() {
                        if b == b'\n' {
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
    }

    fn expect_line_end(&mut self) -> Result<(), String> {
        self.skip_inline_ws();
        match self.peek() {
            None => Ok(()),
            Some(b'\n') => {
                self.next_byte();
                Ok(())
            }
            Some(b'#') => {
                while let Some(b) = self.next_byte() {
                    if b == b'\n' {
                        break;
                    }
                }
                Ok(())
            }
            Some(other) => Err(self.err(&format!(
                "unexpected character '{}' at end of line",
                other as char
            ))),
        }
    }

    fn parse_key_path(&mut self) -> Result<Vec<String>, String> {
        let mut keys = Vec::new();
        loop {
            self.skip_inline_ws();
            keys.push(self.parse_single_key()?);
            self.skip_inline_ws();
            if self.peek() == Some(b'.') {
                self.pos += 1;
            } else {
                break;
            }
        }
        Ok(keys)
    }

    fn parse_single_key(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(b'"') => self.parse_basic_string(),
            Some(b'\'') => self.parse_literal_string(),
            Some(_) => {
                let start = self.pos;
                while let Some(b) = self.peek() {
                    if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                if self.pos == start {
                    return Err(self.err("expected key name"));
                }
                let s = std::str::from_utf8(&self.src[start..self.pos])
                    .map_err(|_| self.err("invalid UTF-8 in key"))?;
                Ok(s.to_string())
            }
            None => Err(self.err("unexpected EOF while reading key")),
        }
    }

    fn parse_value(&mut self) -> Result<TomlValue, String> {
        if self.src[self.pos..].starts_with(b"\"\"\"") {
            return self.parse_multiline_basic_string().map(TomlValue::String);
        }
        if self.src[self.pos..].starts_with(b"'''") {
            return self.parse_multiline_literal_string().map(TomlValue::String);
        }
        match self.peek() {
            Some(b'"') => self.parse_basic_string().map(TomlValue::String),
            Some(b'\'') => self.parse_literal_string().map(TomlValue::String),
            Some(b'[') => self.parse_array(),
            Some(b't') if self.consume_bytes(b"true") => Ok(TomlValue::Bool(true)),
            Some(b'f') if self.consume_bytes(b"false") => Ok(TomlValue::Bool(false)),
            Some(b'-' | b'+' | b'0'..=b'9') => self.parse_integer(),
            Some(other) => Err(self.err(&format!(
                "unexpected value starting with '{}'",
                other as char
            ))),
            None => Err(self.err("unexpected EOF while reading value")),
        }
    }

    fn parse_basic_string(&mut self) -> Result<String, String> {
        if self.next_byte() != Some(b'"') {
            return Err(self.err("expected '\"'"));
        }
        let mut out = String::new();
        loop {
            let b = self
                .next_byte()
                .ok_or_else(|| self.err("unterminated basic string"))?;
            match b {
                b'"' => return Ok(out),
                b'\n' => return Err(self.err("newline inside single-line basic string")),
                b'\\' => self.parse_escape(&mut out, false)?,
                _ => {
                    let start = self.pos - 1;
                    let s = std::str::from_utf8(&self.src[start..])
                        .map_err(|e| self.err(&format!("invalid UTF-8: {e}")))?;
                    let ch = s.chars().next().ok_or_else(|| self.err("EOF"))?;
                    self.pos = start + ch.len_utf8();
                    out.push(ch);
                }
            }
        }
    }

    fn parse_multiline_basic_string(&mut self) -> Result<String, String> {
        self.pos += 3; // """
        // Per TOML spec, trim a newline immediately following the opening delimiter.
        if self.peek() == Some(b'\n') {
            self.next_byte();
        }
        let mut out = String::new();
        loop {
            if self.src[self.pos..].starts_with(b"\"\"\"") {
                self.pos += 3;
                // Handle up to two trailing quotes before the closing delimiter (e.g. """"").
                while self.peek() == Some(b'"') {
                    out.push('"');
                    self.pos += 1;
                }
                return Ok(out);
            }
            let b = self
                .next_byte()
                .ok_or_else(|| self.err("unterminated multiline basic string"))?;
            match b {
                b'\\' => self.parse_escape(&mut out, true)?,
                _ => {
                    let start = self.pos - 1;
                    let s = std::str::from_utf8(&self.src[start..])
                        .map_err(|e| self.err(&format!("invalid UTF-8: {e}")))?;
                    let ch = s.chars().next().ok_or_else(|| self.err("EOF"))?;
                    self.pos = start + ch.len_utf8();
                    out.push(ch);
                }
            }
        }
    }

    fn parse_escape(&mut self, out: &mut String, allow_line_ending: bool) -> Result<(), String> {
        let esc = self
            .next_byte()
            .ok_or_else(|| self.err("unterminated escape sequence"))?;
        match esc {
            b'b' => out.push('\u{08}'),
            b't' => out.push('\t'),
            b'n' => out.push('\n'),
            b'f' => out.push('\u{0C}'),
            b'r' => out.push('\r'),
            b'"' => out.push('"'),
            b'\\' => out.push('\\'),
            b'u' => {
                let code = self.parse_hex(4)?;
                let ch = char::from_u32(code).ok_or_else(|| self.err("invalid \\u escape"))?;
                out.push(ch);
            }
            b'U' => {
                let code = self.parse_hex(8)?;
                let ch = char::from_u32(code).ok_or_else(|| self.err("invalid \\U escape"))?;
                out.push(ch);
            }
            b' ' | b'\t' | b'\n' if allow_line_ending => {
                if esc != b'\n' {
                    self.skip_inline_ws();
                    if self.next_byte() != Some(b'\n') {
                        return Err(self.err("invalid line-ending backslash escape"));
                    }
                }
                while matches!(self.peek(), Some(b' ' | b'\t' | b'\n')) {
                    self.next_byte();
                }
            }
            other => {
                return Err(self.err(&format!("invalid escape '\\{}'", other as char)));
            }
        }
        Ok(())
    }

    fn parse_hex(&mut self, len: usize) -> Result<u32, String> {
        if self.pos + len > self.src.len() {
            return Err(self.err("truncated unicode escape"));
        }
        let slice = std::str::from_utf8(&self.src[self.pos..self.pos + len])
            .map_err(|_| self.err("non-ASCII unicode escape"))?;
        self.pos += len;
        u32::from_str_radix(slice, 16).map_err(|_| self.err(&format!("invalid hex '{slice}'")))
    }

    fn parse_literal_string(&mut self) -> Result<String, String> {
        if self.next_byte() != Some(b'\'') {
            return Err(self.err("expected '\''"));
        }
        let start = self.pos;
        while let Some(b) = self.next_byte() {
            if b == b'\'' {
                let s = std::str::from_utf8(&self.src[start..self.pos - 1])
                    .map_err(|e| self.err(&format!("invalid UTF-8: {e}")))?;
                return Ok(s.to_string());
            }
            if b == b'\n' {
                return Err(self.err("newline inside single-line literal string"));
            }
        }
        Err(self.err("unterminated literal string"))
    }

    fn parse_multiline_literal_string(&mut self) -> Result<String, String> {
        self.pos += 3; // '''
        if self.peek() == Some(b'\n') {
            self.next_byte();
        }
        let start = self.pos;
        while self.pos < self.src.len() {
            if self.src[self.pos..].starts_with(b"'''") {
                let end = self.pos;
                self.pos += 3;
                let s = std::str::from_utf8(&self.src[start..end])
                    .map_err(|e| self.err(&format!("invalid UTF-8: {e}")))?;
                return Ok(s.to_string());
            }
            self.next_byte();
        }
        Err(self.err("unterminated multiline literal string"))
    }

    fn parse_integer(&mut self) -> Result<TomlValue, String> {
        let start = self.pos;
        if matches!(self.peek(), Some(b'-' | b'+')) {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || b == b'_' {
                self.pos += 1;
            } else {
                break;
            }
        }
        let raw = std::str::from_utf8(&self.src[start..self.pos])
            .map_err(|_| self.err("invalid UTF-8 in integer"))?;
        let cleaned = raw.replace('_', "");
        let n: i64 = cleaned
            .parse()
            .map_err(|e| self.err(&format!("invalid integer '{raw}': {e}")))?;
        Ok(TomlValue::Integer(n))
    }

    fn parse_array(&mut self) -> Result<TomlValue, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        loop {
            self.skip_ws_and_comments();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(TomlValue::Array(items));
            }
            items.push(self.parse_value()?);
            self.skip_ws_and_comments();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(TomlValue::Array(items));
                }
                _ => return Err(self.err("expected ',' or ']' in array")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quiz_toml() {
        let input = r#"
# Quiz file
lesson = "01-hello-world"

[[question]]
id = "q1"
kind = "output"
answer = "Hello, World!\n"
options = [
  "Hello, World!",
  'Nothing',
]
correct_option = 0
explanation = """
Line one.
Line two.
"""

[[question]]
id = "q2"
kind = "compile"
compiles = false
error_code = "E0423"
"#;
        let doc = parse(input).expect("valid TOML");
        assert_eq!(
            doc.get("lesson").and_then(TomlValue::as_str),
            Some("01-hello-world")
        );
        let qs = doc
            .get("question")
            .and_then(TomlValue::as_array)
            .expect("questions");
        assert_eq!(qs.len(), 2);
        assert_eq!(
            qs[0].get("answer").and_then(TomlValue::as_str),
            Some("Hello, World!\n")
        );
        assert_eq!(
            qs[0].get("explanation").and_then(TomlValue::as_str),
            Some("Line one.\nLine two.\n")
        );
        assert_eq!(
            qs[1].get("compiles").and_then(TomlValue::as_bool),
            Some(false)
        );
    }
}

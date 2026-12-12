//! Python `json.dumps(..., ensure_ascii=False)` and a parser that keeps key order.
//!
//! Floats follow `repr`, which is what CPython's json encoder emits. Objects keep
//! insertion order. Integers stay integers, so `30` is not rewritten as `30.0`.

use std::collections::HashSet;

#[derive(Clone, Debug)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    BigInt(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl PartialEq for Json {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Null, Self::Null) => true,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.to_bits() == b.to_bits(),
            (Self::BigInt(a), Self::BigInt(b)) => a == b,
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Array(a), Self::Array(b)) => a == b,
            (Self::Object(a), Self::Object(b)) => a == b,
            _ => false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Syntax,
    Duplicate,
    /// CPython raises `RecursionError` past its C stack budget. Stop before a
    /// debug build of this parser overflows and aborts.
    Recursion,
}

/// CPython 3.12 raises `RecursionError` once a JSON value is nested past this
/// many containers. The debug main thread overflows earlier, so deeper
/// documents are parsed on a larger stack.
const MAX_JSON_DEPTH: usize = 9997;
const INLINE_JSON_DEPTH: usize = 128;

impl Json {
    pub fn object<const N: usize>(pairs: [(&str, Json); N]) -> Self {
        Self::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Self::Object(pairs) => Some(pairs),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }
}

pub fn upsert(pairs: &mut Vec<(String, Json)>, key: &str, value: Json) {
    if let Some((_, slot)) = pairs.iter_mut().find(|(name, _)| name == key) {
        *slot = value;
    } else {
        pairs.push((key.to_string(), value));
    }
}

pub fn object_get<'a>(value: &'a Json, key: &str) -> Option<&'a Json> {
    value
        .as_object()?
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, item)| item)
}

/// Python `json.dumps(..., sort_keys=True)`: every object’s keys, recursively.
pub fn sort_keys(value: &Json) -> Json {
    match value {
        Json::Array(items) => Json::Array(items.iter().map(sort_keys).collect()),
        Json::Object(pairs) => {
            let mut pairs: Vec<_> = pairs
                .iter()
                .map(|(key, item)| (key.clone(), sort_keys(item)))
                .collect();
            pairs.sort_by(|left, right| left.0.cmp(&right.0));
            Json::Object(pairs)
        }
        other => other.clone(),
    }
}

pub fn format_float(value: f64) -> Result<String, ()> {
    if !value.is_finite() {
        return Err(());
    }
    if value == 0.0 {
        return Ok(if value.is_sign_negative() {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        });
    }
    let mut buffer = ryu::Buffer::new();
    let raw = buffer.format_finite(value);
    Ok(pythonize_decimal(raw))
}

fn pythonize_decimal(raw: &str) -> String {
    let (negative, rest) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    let (mantissa, exponent) = match rest.find(['e', 'E']) {
        Some(index) => {
            let exp: i32 = rest[index + 1..].parse().unwrap_or(0);
            (&rest[..index], exp)
        }
        None => (rest, 0),
    };
    let (whole, frac) = match mantissa.find('.') {
        Some(index) => (&mantissa[..index], &mantissa[index + 1..]),
        None => (mantissa, ""),
    };
    let mut digits = format!("{whole}{frac}");
    let mut dec_exp = whole.len() as i32 - 1 + exponent;
    let lead = digits.chars().take_while(|ch| *ch == '0').count();
    if lead > 0 {
        digits = digits[lead..].to_string();
        dec_exp -= lead as i32;
    }
    let trail = digits.chars().rev().take_while(|ch| *ch == '0').count();
    if trail > 0 && trail < digits.len() {
        digits.truncate(digits.len() - trail);
    }
    if digits.is_empty() {
        return if negative {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        };
    }
    render_decimal(negative, &digits, dec_exp)
}

fn render_decimal(negative: bool, digits: &str, dec_exp: i32) -> String {
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    if !(-4..16).contains(&dec_exp) {
        let mut chars = digits.chars();
        out.push(chars.next().unwrap_or('0'));
        let rest: String = chars.collect();
        if !rest.is_empty() {
            out.push('.');
            out.push_str(&rest);
        }
        out.push('e');
        if dec_exp >= 0 {
            out.push('+');
        } else {
            out.push('-');
        }
        out.push_str(&format!("{:02}", dec_exp.abs()));
        return out;
    }
    if dec_exp >= 0 {
        let int_len = dec_exp as usize + 1;
        if digits.len() <= int_len {
            out.push_str(digits);
            for _ in 0..(int_len - digits.len()) {
                out.push('0');
            }
            out.push_str(".0");
        } else {
            out.push_str(&digits[..int_len]);
            out.push('.');
            out.push_str(&digits[int_len..]);
        }
        return out;
    }
    out.push_str("0.");
    for _ in 0..(-dec_exp as usize - 1) {
        out.push('0');
    }
    out.push_str(digits);
    out
}

pub fn push_escaped(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                out.push_str(&format!("\\u{code:04x}", code = control as u32));
            }
            other => out.push(other),
        }
    }
}

pub fn dumps(value: &Json, indent: Option<usize>) -> Result<String, ()> {
    let mut out = String::new();
    write_value(&mut out, value, indent, 0)?;
    Ok(out)
}

fn write_value(
    out: &mut String,
    value: &Json,
    indent: Option<usize>,
    level: usize,
) -> Result<(), ()> {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Int(number) => out.push_str(&number.to_string()),
        Json::BigInt(text) => out.push_str(text),
        Json::Float(number) => out.push_str(&format_float(*number)?),
        Json::String(text) => write_string(out, text),
        Json::Array(items) => write_list(out, items, indent, level, false)?,
        Json::Object(pairs) => write_list_obj(out, pairs, indent, level)?,
    }
    Ok(())
}

fn write_string(out: &mut String, text: &str) {
    out.push('"');
    push_escaped(out, text);
    out.push('"');
}

fn write_list(
    out: &mut String,
    items: &[Json],
    indent: Option<usize>,
    level: usize,
    _obj: bool,
) -> Result<(), ()> {
    if items.is_empty() {
        out.push_str("[]");
        return Ok(());
    }
    match indent {
        None => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_value(out, item, None, 0)?;
            }
            out.push(']');
        }
        Some(width) => {
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                push_indent(out, width * (level + 1));
                write_value(out, item, indent, level + 1)?;
            }
            out.push('\n');
            push_indent(out, width * level);
            out.push(']');
        }
    }
    Ok(())
}

fn write_list_obj(
    out: &mut String,
    pairs: &[(String, Json)],
    indent: Option<usize>,
    level: usize,
) -> Result<(), ()> {
    if pairs.is_empty() {
        out.push_str("{}");
        return Ok(());
    }
    match indent {
        None => {
            out.push('{');
            for (index, (key, value)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_string(out, key);
                out.push_str(": ");
                write_value(out, value, None, 0)?;
            }
            out.push('}');
        }
        Some(width) => {
            out.push_str("{\n");
            for (index, (key, value)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                push_indent(out, width * (level + 1));
                write_string(out, key);
                out.push_str(": ");
                write_value(out, value, indent, level + 1)?;
            }
            out.push('\n');
            push_indent(out, width * level);
            out.push('}');
        }
    }
    Ok(())
}

fn push_indent(out: &mut String, spaces: usize) {
    for _ in 0..spaces {
        out.push(' ');
    }
}

pub fn parse_json(text: &str, reject_duplicates: bool) -> Result<Json, ParseError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let opens = text
        .bytes()
        .filter(|byte| *byte == b'[' || *byte == b'{')
        .count();
    if opens <= INLINE_JSON_DEPTH {
        return parse_json_limited(text, reject_duplicates, INLINE_JSON_DEPTH);
    }
    let owned = text.to_string();
    let handle = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || parse_json_limited(&owned, reject_duplicates, MAX_JSON_DEPTH))
        .map_err(|_| ParseError::Recursion)?;
    match handle.join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

fn parse_json_limited(
    text: &str,
    reject_duplicates: bool,
    max_depth: usize,
) -> Result<Json, ParseError> {
    let mut parser = Parser {
        s: text,
        i: 0,
        reject_duplicates,
        depth: 0,
        max_depth,
    };
    parser.skip();
    let value = parser.parse_value()?;
    parser.skip();
    if parser.i != parser.s.len() {
        return Err(ParseError::Syntax);
    }
    Ok(value)
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
    reject_duplicates: bool,
    depth: usize,
    max_depth: usize,
}

impl Parser<'_> {
    fn skip(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<char> {
        self.s[self.i..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.i += ch.len_utf8();
        Some(ch)
    }

    fn parse_value(&mut self) -> Result<Json, ParseError> {
        self.skip();
        match self.peek() {
            Some('n') => self.word("null").map(|()| Json::Null),
            Some('t') => self.word("true").map(|()| Json::Bool(true)),
            Some('f') => self.word("false").map(|()| Json::Bool(false)),
            Some('"') => self.parse_string().map(Json::String),
            Some('{') => self.parse_object(),
            Some('[') => self.parse_array(),
            Some('-') | Some('0'..='9') | Some('N') | Some('I') => self.parse_number(),
            _ => Err(ParseError::Syntax),
        }
    }

    fn word(&mut self, expected: &str) -> Result<(), ParseError> {
        if !self.s[self.i..].starts_with(expected) {
            return Err(ParseError::Syntax);
        }
        let after = self.i + expected.len();
        if self.s[after..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            return Err(ParseError::Syntax);
        }
        self.i = after;
        Ok(())
    }

    fn push_depth(&mut self) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > self.max_depth {
            self.depth -= 1;
            return Err(ParseError::Recursion);
        }
        Ok(())
    }

    fn pop_depth(&mut self) {
        self.depth -= 1;
    }

    fn parse_array(&mut self) -> Result<Json, ParseError> {
        self.push_depth()?;
        let result = self.parse_array_body();
        self.pop_depth();
        result
    }

    fn parse_array_body(&mut self) -> Result<Json, ParseError> {
        self.bump();
        self.skip();
        let mut items = Vec::new();
        if self.peek() == Some(']') {
            self.bump();
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip();
            match self.bump() {
                Some(',') => {
                    self.skip();
                    continue;
                }
                Some(']') => return Ok(Json::Array(items)),
                _ => return Err(ParseError::Syntax),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, ParseError> {
        self.push_depth()?;
        let result = self.parse_object_body();
        self.pop_depth();
        result
    }

    fn parse_object_body(&mut self) -> Result<Json, ParseError> {
        self.bump();
        self.skip();
        let mut pairs = Vec::new();
        let mut seen = HashSet::new();
        let mut duplicate = false;
        if self.peek() == Some('}') {
            self.bump();
            return Ok(Json::Object(pairs));
        }
        loop {
            self.skip();
            if self.peek() != Some('"') {
                return Err(ParseError::Syntax);
            }
            let key = self.parse_string()?;
            self.skip();
            if self.bump() != Some(':') {
                return Err(ParseError::Syntax);
            }
            let value = self.parse_value()?;
            if !seen.insert(key.clone()) {
                duplicate = true;
                if !self.reject_duplicates {
                    if let Some((_, slot)) = pairs.iter_mut().find(|(name, _)| name == &key) {
                        *slot = value;
                    }
                }
            } else {
                pairs.push((key, value));
            }
            self.skip();
            match self.bump() {
                Some(',') => continue,
                Some('}') => {
                    if duplicate && self.reject_duplicates {
                        return Err(ParseError::Duplicate);
                    }
                    return Ok(Json::Object(pairs));
                }
                _ => return Err(ParseError::Syntax),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, ParseError> {
        if self.bump() != Some('"') {
            return Err(ParseError::Syntax);
        }
        let mut out = String::new();
        let mut pending: Option<u16> = None;
        loop {
            let ch = self.bump().ok_or(ParseError::Syntax)?;
            match ch {
                '"' => {
                    flush_pending(&mut out, &mut pending)?;
                    return Ok(out);
                }
                '\\' => {
                    let escaped = self.bump().ok_or(ParseError::Syntax)?;
                    let unit = match escaped {
                        '"' | '\\' | '/' => {
                            flush_pending(&mut out, &mut pending)?;
                            out.push(escaped);
                            continue;
                        }
                        'b' => {
                            flush_pending(&mut out, &mut pending)?;
                            out.push('\u{0008}');
                            continue;
                        }
                        'f' => {
                            flush_pending(&mut out, &mut pending)?;
                            out.push('\u{000c}');
                            continue;
                        }
                        'n' => {
                            flush_pending(&mut out, &mut pending)?;
                            out.push('\n');
                            continue;
                        }
                        'r' => {
                            flush_pending(&mut out, &mut pending)?;
                            out.push('\r');
                            continue;
                        }
                        't' => {
                            flush_pending(&mut out, &mut pending)?;
                            out.push('\t');
                            continue;
                        }
                        'u' => self.hex4()?,
                        _ => return Err(ParseError::Syntax),
                    };
                    push_utf16(&mut out, &mut pending, unit)?;
                }
                other if (other as u32) < 0x20 => return Err(ParseError::Syntax),
                other => {
                    flush_pending(&mut out, &mut pending)?;
                    out.push(other);
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u16, ParseError> {
        if self.i + 4 > self.s.len() {
            return Err(ParseError::Syntax);
        }
        let text = &self.s[self.i..self.i + 4];
        if !text.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return Err(ParseError::Syntax);
        }
        self.i += 4;
        u16::from_str_radix(text, 16).map_err(|_| ParseError::Syntax)
    }

    fn parse_number(&mut self) -> Result<Json, ParseError> {
        let start = self.i;
        let negative = if self.peek() == Some('-') {
            self.bump();
            true
        } else {
            false
        };
        if self.s[self.i..].starts_with("Infinity") {
            self.i += "Infinity".len();
            return Ok(Json::Float(if negative {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }));
        }
        if self.s[self.i..].starts_with("NaN") {
            self.i += 3;
            return Ok(Json::Float(f64::NAN));
        }
        let digits_at = self.i;
        if self.peek() == Some('0') {
            self.bump();
            if self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                return Err(ParseError::Syntax);
            }
        } else if self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump();
            }
        } else {
            return Err(ParseError::Syntax);
        }
        if self.i == digits_at {
            return Err(ParseError::Syntax);
        }
        let mut is_float = false;
        if self.peek() == Some('.') {
            is_float = true;
            self.bump();
            let frac = self.i;
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump();
            }
            if self.i == frac {
                return Err(ParseError::Syntax);
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            is_float = true;
            self.bump();
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.bump();
            }
            let exp = self.i;
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump();
            }
            if self.i == exp {
                return Err(ParseError::Syntax);
            }
        }
        let token = &self.s[start..self.i];
        if is_float {
            let number: f64 = token.parse().map_err(|_| ParseError::Syntax)?;
            Ok(Json::Float(number))
        } else if let Ok(number) = token.parse::<i64>() {
            Ok(Json::Int(number))
        } else {
            Ok(Json::BigInt(token.to_string()))
        }
    }
}

fn flush_pending(out: &mut String, pending: &mut Option<u16>) -> Result<(), ParseError> {
    if let Some(unit) = pending.take() {
        out.push(lone_surrogate(unit));
    }
    Ok(())
}

pub(crate) fn lone_surrogate(unit: u16) -> char {
    // Python strings can hold an unpaired surrogate. Map each one onto a
    // private-use scalar so later checks still see a non-ASCII character.
    char::from_u32(0xE000 + (unit as u32 - 0xD800)).expect("surrogate maps into private use")
}

fn push_utf16(out: &mut String, pending: &mut Option<u16>, unit: u16) -> Result<(), ParseError> {
    match (*pending, unit) {
        (Some(high), low) if (0xDC00..=0xDFFF).contains(&low) => {
            let code = 0x10000 + ((high as u32) - 0xD800) * 0x400 + ((low as u32) - 0xDC00);
            out.push(char::from_u32(code).ok_or(ParseError::Syntax)?);
            *pending = None;
        }
        (Some(high), next) => {
            out.push(lone_surrogate(high));
            *pending = None;
            push_utf16(out, pending, next)?;
        }
        (None, high) if (0xD800..=0xDBFF).contains(&high) => *pending = Some(high),
        (None, low) if (0xDC00..=0xDFFF).contains(&low) => out.push(lone_surrogate(low)),
        (None, unit) => out.push(char::from_u32(unit as u32).ok_or(ParseError::Syntax)?),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{dumps, format_float, parse_json, Json, ParseError};

    #[test]
    fn floats_match_python_repr_samples() {
        let samples = [
            (0.0, "0.0"),
            (1.0, "1.0"),
            (30.0, "30.0"),
            (0.5, "0.5"),
            (0.1, "0.1"),
            (1e-4, "0.0001"),
            (1e-5, "1e-05"),
            (1e-7, "1e-07"),
            (1e16, "1e+16"),
            (1e15, "1000000000000000.0"),
            (1700000000.1234567, "1700000000.1234567"),
            (1699999940.1234567, "1699999940.1234567"),
            (1699999970.1234567, "1699999970.1234567"),
        ];
        for (value, expected) in samples {
            assert_eq!(format_float(value).unwrap(), expected, "{value}");
        }
        assert_eq!(format_float(-0.0).unwrap(), "-0.0");
        assert_eq!(format_float(-1.5).unwrap(), "-1.5");
    }

    #[test]
    fn pretty_object_matches_python_shape() {
        let value = Json::object([
            ("schema_version", Json::Int(1)),
            ("valid", Json::Bool(true)),
            ("probe_count", Json::Int(0)),
        ]);
        assert_eq!(
            dumps(&value, Some(2)).unwrap(),
            "{\n  \"schema_version\": 1,\n  \"valid\": true,\n  \"probe_count\": 0\n}"
        );
    }

    #[test]
    fn duplicate_keys_keep_the_first_position_and_last_value() {
        let value = parse_json(r#"{"a": 1, "b": 2, "a": 3}"#, false).unwrap();
        assert_eq!(
            dumps(&value, Some(2)).unwrap(),
            "{\n  \"a\": 3,\n  \"b\": 2\n}"
        );
        assert!(parse_json(r#"{"a": 1, "a": 2}"#, true).is_err());
    }

    #[test]
    fn deeply_nested_arrays_return_recursion_error() {
        let text = format!("{}{}", "[".repeat(30_000), "]".repeat(30_000));
        assert_eq!(parse_json(&text, true), Err(ParseError::Recursion));
        let shallow = format!("{}{}", "[".repeat(2_000), "]".repeat(2_000));
        assert!(parse_json(&shallow, true).is_ok());
    }

    #[test]
    fn unicode_escape_is_unescaped_on_dump() {
        let value = parse_json(r#""\u4e2d""#, true).unwrap();
        assert_eq!(dumps(&value, None).unwrap(), "\"中\"");
    }

    #[test]
    fn finite_floats_match_python_json_dumps() {
        let mut values = vec![
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.1,
            0.5,
            30.0,
            1e-4,
            1e-5,
            1e-7,
            1e15,
            1e16,
            1700000000.1234567,
            1699999940.1234567,
            f64::MIN_POSITIVE,
            f64::MAX,
            f64::from_bits(1),
            f64::from_bits(0x000f_ffff_ffff_ffff),
        ];
        let mut state = 0x1234_5678_9abc_def0_u64;
        for _ in 0..256 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let value = f64::from_bits(state);
            if value.is_finite() {
                values.push(value);
            }
        }
        let mut payload = String::new();
        for value in &values {
            payload.push_str(&format!(
                "{} {}\n",
                hex_f64(*value),
                format_float(*value).unwrap()
            ));
        }
        let script = r#"
import json, struct, sys
for line in sys.stdin:
    hextext, rust = line.split()
    value = struct.unpack(">d", bytes.fromhex(hextext))[0]
    dumped = json.dumps(value)
    if dumped != rust:
        print(hextext, dumped, rust)
        sys.exit(1)
print("ok")
"#;
        let output = python_cmd()
            .arg("-c")
            .arg(script)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let result = {
            use std::io::Write;
            let mut child = output;
            child
                .stdin
                .take()
                .unwrap()
                .write_all(payload.as_bytes())
                .unwrap();
            child.wait_with_output().unwrap()
        };
        assert!(
            result.status.success(),
            "stdout {}\nstderr {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fn python_cmd() -> std::process::Command {
        for name in ["python3", "python"] {
            if let Ok(output) = std::process::Command::new(name).arg("--version").output() {
                if output.status.success() {
                    return std::process::Command::new(name);
                }
            }
        }
        panic!("python is required");
    }

    fn hex_f64(value: f64) -> String {
        let mut out = String::new();
        for byte in value.to_be_bytes() {
            out.push_str(&format!("{byte:02x}"));
        }
        out
    }
}

//! A parser for the literal subset emitted by the game's SavedVariables writer.

use anyhow::{bail, ensure, Context, Result};
use serde_json::{Map, Number, Value};
use std::{collections::BTreeMap, ops::Range};

use super::{Report, MAX_RECORDS};

pub(super) struct Entry {
    pub(super) key: String,
    pub(super) range: Range<usize>,
    pub(super) report: Option<Report>,
}

struct Parser<'a> {
    remaining: &'a [u8],
    length: usize,
}

enum Key {
    Name(String),
    Index(usize),
}

pub(super) fn parse(text: &str, variable: &str) -> Result<Vec<Entry>> {
    let mut p = Parser {
        remaining: text.strip_prefix('\u{feff}').unwrap_or(text).as_bytes(),
        length: text.len(),
    };
    ensure!(p.identifier() == variable, "Unexpected saved variable");
    p.expect(b'=')?;
    p.expect(b'{')?;
    let mut entries = Vec::<Entry>::new();
    while p.peek() != Some(b'}') {
        ensure!(entries.len() < MAX_RECORDS, "Too many saved reports");
        let start = p.position();
        let Key::Name(key) = p.key()?.context("Expected report ID")? else {
            bail!("Expected string report ID");
        };
        ensure!(
            !entries.iter().any(|entry| entry.key == key),
            "Duplicate report ID"
        );
        let value = p.value(1)?;
        let end = p.delimiter()?;
        entries.push(Entry {
            report: Report::from_lua(value, &key).ok(),
            key,
            range: start..end,
        });
    }
    p.expect(b'}')?;
    ensure!(p.peek().is_none(), "Unexpected saved variables");
    Ok(entries)
}

impl Parser<'_> {
    fn position(&self) -> usize {
        self.length - self.remaining.len()
    }

    fn trivia(&mut self) {
        loop {
            self.remaining = self.remaining.trim_ascii_start();
            if let Some(comment) = self.remaining.strip_prefix(b"--") {
                self.remaining = comment
                    .iter()
                    .position(|c| matches!(c, b'\r' | b'\n'))
                    .map_or(&[], |end| &comment[end..]);
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.trivia();
        self.remaining.first().copied()
    }

    fn read(&mut self) -> Result<u8> {
        let (&first, rest) = self
            .remaining
            .split_first()
            .context("Incomplete saved variables")?;
        self.remaining = rest;
        Ok(first)
    }

    fn expect(&mut self, byte: u8) -> Result<()> {
        ensure!(
            self.peek() == Some(byte),
            "Unexpected saved variables syntax"
        );
        self.read()?;
        Ok(())
    }

    fn take_while(&mut self, test: impl Fn(u8) -> bool) -> &str {
        let n = self.remaining.iter().take_while(|c| test(**c)).count();
        let (part, rest) = self.remaining.split_at(n);
        self.remaining = rest;
        std::str::from_utf8(part).expect("ASCII lexer")
    }

    fn identifier(&mut self) -> &str {
        self.trivia();
        self.take_while(|c| c.is_ascii_alphanumeric() || c == b'_')
    }

    fn key(&mut self) -> Result<Option<Key>> {
        match self.peek() {
            Some(b'[') => {
                self.read()?;
                let key = match self.peek() {
                    Some(b'"' | b'\'') => Key::Name(self.string()?),
                    Some(b'0'..=b'9') => {
                        Key::Index(self.take_while(|c| c.is_ascii_digit()).parse()?)
                    }
                    _ => bail!("Unexpected table key"),
                };
                self.expect(b']')?;
                self.expect(b'=')?;
                Ok(Some(key))
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {
                let key = self.identifier().to_owned();
                self.expect(b'=')?;
                Ok(Some(Key::Name(key)))
            }
            _ => Ok(None),
        }
    }

    fn delimiter(&mut self) -> Result<usize> {
        let end = self.position();
        match self.peek() {
            Some(b',' | b';') => {
                self.read()?;
                Ok(self.position())
            }
            Some(b'}') => Ok(end),
            _ => bail!("Expected table delimiter"),
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value> {
        ensure!(depth <= 5, "Saved variables nesting is too deep");
        match self.peek() {
            Some(b'{') => self.table(depth),
            Some(b'"' | b'\'') => Ok(Value::String(self.string()?)),
            Some(b'-' | b'0'..=b'9') => {
                let raw = self.take_while(|c| c.is_ascii_digit() || b"-+.eE".contains(&c));
                let number = if let Ok(int) = raw.parse::<i64>() {
                    Number::from(int)
                } else {
                    Number::from_f64(raw.parse()?).context("Invalid saved number")?
                };
                Ok(Value::Number(number))
            }
            _ => bail!("Expected a saved value"),
        }
    }

    fn table(&mut self, depth: usize) -> Result<Value> {
        self.expect(b'{')?;
        let mut fields = Map::new();
        let mut items = BTreeMap::new();
        let mut next = 1;
        while self.peek() != Some(b'}') {
            ensure!(fields.len() + items.len() < 256, "Too many saved values");
            let key = self.key()?;
            let value = self.value(depth + 1)?;
            match key {
                Some(Key::Name(name)) => {
                    ensure!(fields.insert(name, value).is_none(), "Duplicate table key");
                }
                index => {
                    let i = match index {
                        Some(Key::Index(i)) => i,
                        _ => {
                            next += 1;
                            next - 1
                        }
                    };
                    ensure!(items.insert(i, value).is_none(), "Duplicate array index");
                }
            }
            self.delimiter()?;
        }
        self.expect(b'}')?;
        if items.is_empty() {
            return Ok(Value::Object(fields));
        }
        ensure!(
            fields.is_empty() && items.keys().copied().eq(1..=items.len()),
            "Invalid saved array"
        );
        Ok(Value::Array(items.into_values().collect()))
    }

    fn string(&mut self) -> Result<String> {
        let quote = self.read()?;
        let mut bytes = Vec::new();
        loop {
            let item = self.read()?;
            if item == quote {
                return Ok(String::from_utf8(bytes)?);
            }
            let byte = if item == b'\\' {
                self.escape()?
            } else {
                ensure!(!matches!(item, b'\r' | b'\n'), "Invalid saved string");
                item
            };
            // No field permits more than the maximum stack size.
            ensure!(bytes.len() < 8192, "Saved string is too long");
            bytes.push(byte);
        }
    }

    fn escape(&mut self) -> Result<u8> {
        let escaped = match self.read()? {
            b'n' | b'\n' => b'\n',
            b'\r' => {
                if self.remaining.starts_with(b"\n") {
                    self.read()?;
                }
                b'\n'
            }
            b'r' => b'\r',
            b't' => b'\t',
            b'a' => 7,
            b'b' => 8,
            b'f' => 12,
            b'v' => 11,
            c @ (b'\\' | b'\'' | b'"') => c,
            c @ b'0'..=b'9' => {
                let mut n = u16::from(c - b'0');
                for _ in 0..2 {
                    let Some(&c @ b'0'..=b'9') = self.remaining.first() else {
                        break;
                    };
                    self.read()?;
                    n = 10 * n + u16::from(c - b'0');
                }
                u8::try_from(n)?
            }
            _ => bail!("Invalid saved string escape"),
        };
        Ok(escaped)
    }
}

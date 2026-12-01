//! The one loader of YAML of the runner, with the rules of `wb`'s (`src/yamlfile.rs` of fa1k3n/watchbill).
//!
//! It builds only plain values: texts, whole numbers, lists and tables.
//! A key written twice, a tag, an anchor, an alias and a merge key (`<<`) are refused, with the line.
//! A value is held to the type its field asks for. Where a text is asked for and a value written
//! plain may be read as something else (`yes`, `1.0`, a date), it is refused, and quotes are asked for.
//! A fault is a `LoadError`, whose message names the file and the line, and is never a panic.

use std::fmt;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;

use yaml_rust2::parser::{Event, Parser, Tag};
use yaml_rust2::scanner::TScalarStyle;

/// The deepest a list or a table may be nested.
const DEEPEST: usize = 64;

/// A file that is refused. Its `Display` is the whole message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadError {
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for LoadError {}

/// A value as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A value written plain, as it is written. What it is read as is decided when a field asks for it.
    Plain(String),
    /// A value in quotes, or written as a block (`|`, `>`): always a text.
    Quoted(String),
    List(Vec<Node>),
    /// The keys as they are written, in the order of the file.
    Table(Vec<(String, Node)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub value: Value,
    /// The line it starts on, from 1.
    pub line: usize,
}

impl Node {
    /// The value of `key`, where this is a table that has it.
    pub fn get(&self, key: &str) -> Option<&Node> {
        match &self.value {
            Value::Table(entries) => entries.iter().find(|(name, _)| name == key).map(|(_, node)| node),
            _ => None,
        }
    }

    /// The value as a text. A value written plain that YAML may read as another type is refused,
    /// and the reason asks for quotes.
    pub fn text(&self) -> Result<&str, String> {
        match &self.value {
            Value::Quoted(text) => Ok(text),
            Value::Plain(text) => match other_type(text) {
                None => Ok(text),
                Some(what) => Err(format!(
                    "line {}: `{}` written plain may be read as {}; put a text in quotes",
                    self.line, text, what
                )),
            },
            _ => Err(format!(
                "line {}: {} is here, where a text is asked for",
                self.line,
                self.what()
            )),
        }
    }

    /// The value as a whole number, written plain.
    pub fn whole(&self) -> Result<i64, String> {
        if let Value::Plain(text) = &self.value {
            if whole_number(text) {
                if let Ok(number) = text.parse::<i64>() {
                    return Ok(number);
                }
            }
        }
        Err(format!(
            "line {}: {} is here, where a whole number written plain is asked for",
            self.line,
            self.what()
        ))
    }

    /// The value as a list.
    pub fn list(&self) -> Result<&[Node], String> {
        match &self.value {
            Value::List(items) => Ok(items),
            _ => Err(format!(
                "line {}: {} is here, where a list is asked for",
                self.line,
                self.what()
            )),
        }
    }

    /// The value as a table, its keys in the order of the file.
    pub fn table(&self) -> Result<&[(String, Node)], String> {
        match &self.value {
            Value::Table(entries) => Ok(entries),
            _ => Err(format!(
                "line {}: {} is here, where a table is asked for",
                self.line,
                self.what()
            )),
        }
    }

    /// What the value is, in words for a message.
    fn what(&self) -> String {
        match &self.value {
            Value::Plain(text) => format!("`{}`", text),
            Value::Quoted(text) => format!("the text {:?}", text),
            Value::List(_) => "a list".to_string(),
            Value::Table(_) => "a table".to_string(),
        }
    }
}

// What a value written plain may be read as, by YAML 1.1 or 1.2. Each test is written wide: a
// value it takes for another type only has to be put in quotes.

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn without_sign(text: &str) -> &str {
    text.strip_prefix(['+', '-']).unwrap_or(text)
}

/// A whole number that every version of YAML reads alike: digits with no leading zero, and a sign or not.
fn whole_number(text: &str) -> bool {
    let rest = without_sign(text);
    digits(rest) && (rest.len() == 1 || !rest.starts_with('0'))
}

/// A number in any other form: a base, a leading zero, underscores, a fraction, an exponent, base
/// sixty, infinity or not a number.
fn other_number(text: &str) -> bool {
    let rest = without_sign(text);
    let lower = rest.to_ascii_lowercase();
    if lower == ".inf" || lower == ".nan" {
        return true;
    }
    for prefix in ["0x", "0o", "0b"] {
        if let Some(after) = lower.strip_prefix(prefix) {
            if !after.is_empty() && after.bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'_') {
                return true;
            }
        }
    }
    if !rest.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return false;
    }
    let numeric = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit() || byte == b'_');
    if rest.contains(':') {
        // Base sixty (1.1): `1:20`, `190:20:30.15`.
        return rest.split(':').all(|part| {
            let part = part.split_once('.').map_or(part, |(whole, _)| whole);
            !part.is_empty() && numeric(part)
        }) && rest
            .split(':')
            .next_back()
            .is_some_and(|last| numeric(&last.replace('.', "")));
    }
    let (mantissa, exponent) = match rest.find(['e', 'E']) {
        Some(at) => (&rest[..at], Some(&rest[at + 1..])),
        None => (rest, None),
    };
    let mantissa_ok = numeric(&mantissa.replacen('.', "", 1)) && mantissa.bytes().any(|byte| byte.is_ascii_digit());
    let exponent_ok = exponent.is_none_or(|digits_of| digits(without_sign(digits_of)));
    mantissa_ok && exponent_ok
}

/// A date, alone or with a time: four digits, `-`, one or two, `-`, one or two, and anything after.
fn date(text: &str) -> bool {
    let mut parts = text.splitn(3, '-');
    let year = parts.next().unwrap_or("");
    let month = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    let day: String = rest.chars().take_while(char::is_ascii_digit).collect();
    year.len() == 4 && digits(year) && (1..=2).contains(&month.len()) && digits(month) && (1..=2).contains(&day.len())
}

/// What YAML may read a value written plain as, where it is not a text.
fn other_type(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    if text.is_empty() || text == "~" || lower == "null" {
        Some("nothing (null)")
    } else if ["yes", "no", "true", "false", "on", "off"].contains(&lower.as_str()) {
        Some("a boolean")
    } else if whole_number(text) || other_number(text) {
        Some("a number")
    } else if date(text) {
        Some("a date")
    } else if text == "=" || text == "<<" {
        Some("a value of another type")
    } else {
        None
    }
}

/// A list or a table that is being read.
enum Open {
    List(Vec<Node>, usize),
    /// Its entries, its line, the key waiting for its value, with its line.
    Table(Vec<(String, Node)>, usize, Option<(String, usize)>),
}

/// Builds the values of a file from the events of the library, and notes each fault with its line.
#[derive(Default)]
struct Builder {
    open: Vec<Open>,
    top: Option<Node>,
    documents: usize,
    faults: Vec<(usize, String)>,
}

fn tag_text(tag: &Tag) -> String {
    format!("{}{}", tag.handle, tag.suffix)
}

impl Builder {
    fn refuse_anchor_and_tag(&mut self, line: usize, anchor: usize, tag: &Option<Tag>) {
        if anchor > 0 {
            self.faults
                .push((line, "an anchor (`&`) is not read; write the value out".to_string()));
        }
        if let Some(tag) = tag {
            self.faults.push((
                line,
                format!("a tag (`{}`) is not read; only plain values are", tag_text(tag)),
            ));
        }
    }

    /// Opens a list or a table, unless it is nested too deep.
    fn start(&mut self, line: usize, anchor: usize, tag: &Option<Tag>, open: Open) -> Result<(), (usize, String)> {
        if self.open.len() >= DEEPEST {
            return Err((line, format!("it is nested deeper than {} levels", DEEPEST)));
        }
        self.refuse_anchor_and_tag(line, anchor, tag);
        self.open.push(open);
        Ok(())
    }

    fn key_expected(&self) -> bool {
        matches!(self.open.last(), Some(Open::Table(_, _, None)))
    }

    /// Puts a value where it belongs: the top, an item of a list, a key, or the value of a key.
    fn place(&mut self, node: Node) {
        let Some(open) = self.open.last_mut() else {
            self.top = Some(node);
            return;
        };
        match open {
            Open::List(items, _) => items.push(node),
            Open::Table(entries, _, waiting) => match waiting.take() {
                // A list or a table under a key starts on the line of its key.
                Some((key, key_line)) => {
                    let mut node = node;
                    if matches!(node.value, Value::List(_) | Value::Table(_)) {
                        node.line = node.line.min(key_line);
                    }
                    entries.push((key, node));
                }
                None => {
                    let key = match node.value {
                        Value::Plain(text) | Value::Quoted(text) => text,
                        Value::List(_) | Value::Table(_) => {
                            *waiting = Some((String::new(), node.line));
                            self.faults
                                .push((node.line, "a key is a list or a table; a key is a text".to_string()));
                            return;
                        }
                    };
                    if entries.iter().any(|(name, _)| *name == key) {
                        self.faults
                            .push((node.line, format!("the key `{}` is written twice", key)));
                    }
                    *waiting = Some((key, node.line));
                }
            },
        }
    }

    /// The line of a scalar: an empty value written plain stands on the line of its key.
    fn scalar_line(&self, value: &str, style: TScalarStyle, line: usize) -> usize {
        if value.is_empty() && style == TScalarStyle::Plain {
            if let Some(Open::Table(_, _, Some((_, key_line)))) = self.open.last() {
                return *key_line;
            }
        }
        line
    }

    /// Takes one event. `Ok(false)` where the stream ends.
    fn event(&mut self, event: Event, line: usize) -> Result<bool, (usize, String)> {
        match event {
            Event::StreamEnd => return Ok(false),
            Event::DocumentStart => {
                self.documents += 1;
                if self.documents > 1 {
                    return Err((line, "the file holds more than one document; it is one".to_string()));
                }
            }
            Event::Scalar(value, style, anchor, tag) => {
                let line = self.scalar_line(&value, style, line);
                self.refuse_anchor_and_tag(line, anchor, &tag);
                let value = if style == TScalarStyle::Plain {
                    if value == "<<" && self.key_expected() {
                        self.faults
                            .push((line, "a merge key (`<<`) is not read; write the keys out".to_string()));
                    }
                    Value::Plain(value)
                } else {
                    Value::Quoted(value)
                };
                self.place(Node { value, line });
            }
            Event::Alias(_) => {
                self.faults
                    .push((line, "an alias (`*`) is not read; write the value out".to_string()));
                self.place(Node {
                    value: Value::Quoted(String::new()),
                    line,
                });
            }
            Event::SequenceStart(anchor, tag) => self.start(line, anchor, &tag, Open::List(Vec::new(), line))?,
            Event::MappingStart(anchor, tag) => self.start(line, anchor, &tag, Open::Table(Vec::new(), line, None))?,
            Event::SequenceEnd | Event::MappingEnd => {
                let node = match self.open.pop() {
                    Some(Open::List(items, line)) => Node {
                        value: Value::List(items),
                        line,
                    },
                    Some(Open::Table(entries, line, _)) => Node {
                        value: Value::Table(entries),
                        line,
                    },
                    None => return Err((line, "the library gave an end with no start".to_string())),
                };
                self.place(node);
            }
            Event::StreamStart | Event::DocumentEnd | Event::Nothing => {}
        }
        Ok(true)
    }
}

/// Reads a text into its top value, or the faults found, each with its line.
fn build(text: &str) -> Result<Option<Node>, Vec<(usize, String)>> {
    let mut builder = Builder::default();
    let mut parser = Parser::new_from_str(text);
    loop {
        match parser.next_token() {
            Ok((event, mark)) => match builder.event(event, mark.line()) {
                Ok(true) => {}
                Ok(false) => break,
                Err(fault) => {
                    builder.faults.push(fault);
                    return Err(builder.faults);
                }
            },
            Err(error) => {
                builder
                    .faults
                    .push((error.marker().line(), format!("it is not YAML: {}", error.info())));
                return Err(builder.faults);
            }
        }
    }
    if builder.faults.is_empty() {
        Ok(builder.top)
    } else {
        Err(builder.faults)
    }
}

/// Reads the file at `path`. Its top is a table.
pub fn load(path: &Path) -> Result<Node, LoadError> {
    let name = path.display().to_string();
    let bytes = std::fs::read(path).map_err(|error| LoadError {
        message: format!("{}: it could not be read: {}", name, error),
    })?;
    let text = String::from_utf8(bytes).map_err(|_| LoadError {
        message: format!("{}: it is not UTF-8", name),
    })?;
    load_str(&name, &text)
}

/// Reads `text` as the file `name`, which only names it in a message.
pub fn load_str(name: &str, text: &str) -> Result<Node, LoadError> {
    let refused = |words: String| LoadError {
        message: format!("{}: {}", name, words),
    };
    let built = panic::catch_unwind(AssertUnwindSafe(|| build(text)))
        .map_err(|_| refused("the YAML library could not read it".to_string()))?;
    match built {
        Ok(Some(top)) => match top.value {
            Value::Table(_) => Ok(top),
            _ => Err(refused(format!("line {}: its top is not a table", top.line))),
        },
        Ok(None) => Err(refused("it is empty; its top is a table".to_string())),
        Err(faults) => {
            let words: Vec<String> = faults
                .iter()
                .map(|(line, words)| format!("line {}: {}", line, words))
                .collect();
            Err(refused(words.join("; ")))
        }
    }
}

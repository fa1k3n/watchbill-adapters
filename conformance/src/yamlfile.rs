//! The one loader of YAML of the runner, with the rules of `wb`'s (`src/yamlfile.rs` and
//! `src/bounded.rs` of fa1k3n/watchbill).
//!
//! A file is read only where it is a plain file, never through a link, and only up to `TEXT_CAP`.
//! Before it is parsed, a text is refused where it holds a tab, a character YAML does not allow, a
//! line break of one version of YAML alone (U+0085, U+2028, U+2029), a `%YAML` directive of a
//! version other than 1, or a document end (`...`) before the document.
//! It builds only plain values: texts, whole numbers, lists and tables.
//! A key written twice, an empty key, a tag, an anchor, an alias, a merge key (`<<`), a date no
//! calendar has, and a nesting deeper than `DEEPEST` are refused, with the line.
//! A value is held to the type its field asks for. Where a text is asked for and a value written
//! plain may be read as something else (`yes`, `1.0`, a date), it is refused, and quotes are asked for.
//! A fault is a `LoadError`, whose message names the file and the line, and is never a panic.

use std::fmt;
use std::fs;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;

use yaml_rust2::parser::{Event, Parser, Tag};
use yaml_rust2::scanner::TScalarStyle;

/// The deepest a list or a table may be nested, as in `wb`.
pub const DEEPEST: usize = 100;

/// The most a file is read, as `wb`'s `TEXT_CAP`.
pub const TEXT_CAP: u64 = 1024 * 1024;

/// `O_NONBLOCK`, as `wb` writes it out: the same on every architecture Enterprise Linux 9 and
/// Fedora are built for. A FIFO opens at once, and is then found not to be a plain file.
const O_NONBLOCK: i32 = 0o4000;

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
            Value::Plain(text) => match reading(text) {
                Reading::Text => Ok(text),
                read => Err(format!(
                    "line {}: `{}` written plain may be read as {}; put a text in quotes",
                    self.line,
                    text,
                    read.words()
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
            if let Reading::Whole(number) = reading(text) {
                return Ok(number);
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

/// What a value written plain may be read as, by YAML 1.1 or by YAML 1.2, as `wb`'s `reading()` says.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reading {
    /// Nothing that any version reads as another type: a text.
    Text,
    /// A whole number that every version reads alike.
    Whole(i64),
    /// A whole number too large to be held.
    Large,
    Nothing,
    Boolean,
    /// A fraction, an exponent, a base, a leading zero, an underscore, base sixty, infinity.
    Number,
    Date,
    /// The value tag of YAML 1.1 (`=`).
    Other,
}

impl Reading {
    fn words(&self) -> &'static str {
        match self {
            Reading::Text => "a text",
            Reading::Whole(_) => "a whole number",
            Reading::Large => "a whole number too large to be read",
            Reading::Nothing => "nothing (null)",
            Reading::Boolean => "a boolean",
            Reading::Number => "a number",
            Reading::Date => "a date",
            Reading::Other => "a value of another type",
        }
    }
}

// Each test below is a pattern of YAML 1.1 (its specification, and the resolver of PyYAML where
// that is wider) or of the core schema of YAML 1.2, as `wb` writes it.

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// Whether `text` is not empty and each of its characters is `allowed`.
fn all(text: &str, allowed: impl Fn(char) -> bool) -> bool {
    !text.is_empty() && text.chars().all(allowed)
}

fn unsigned(text: &str) -> &str {
    text.strip_prefix(['+', '-']).unwrap_or(text)
}

/// `0`, or a digit 1 to 9 and digits, with a sign or not: what every version reads as the same whole number.
fn whole(text: &str) -> Option<Reading> {
    let digits = unsigned(text);
    if !all(digits, is_digit) || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    Some(match text.parse::<i64>() {
        Ok(number) => Reading::Whole(number),
        Err(_) => Reading::Large,
    })
}

/// A whole number in another form: base 2, 8 or 16, a leading zero, underscores.
fn other_integer(text: &str) -> bool {
    let rest = unsigned(text);
    let base = |prefix: &str, digit: fn(char) -> bool| {
        rest.strip_prefix(prefix)
            .is_some_and(|digits| all(digits, |c| digit(c) || c == '_'))
    };
    base("0b", |c| c == '0' || c == '1')
        || base("0o", |c| ('0'..='7').contains(&c))
        || base("0x", |c| c.is_ascii_hexdigit())
        || (rest.starts_with(|c: char| c.is_ascii_digit()) && all(rest, |c| is_digit(c) || c == '_'))
}

/// A fraction or an exponent: `1.5`, `1.`, `.5`, `1e3`, `1.5e-3`, `+.inf`, `.NaN`.
fn float(text: &str) -> bool {
    let rest = unsigned(text);
    if [".inf", ".nan"].contains(&rest.to_ascii_lowercase().as_str()) {
        return true;
    }
    let (mantissa, exponent) = match rest.find(['e', 'E']) {
        Some(at) => (&rest[..at], Some(&rest[at + 1..])),
        None => (rest, None),
    };
    let mantissa_ok = match mantissa.split_once('.') {
        Some((whole, fraction)) => {
            !(whole.is_empty() && fraction.is_empty())
                && whole.chars().chain(fraction.chars()).all(|c| is_digit(c) || c == '_')
                && whole.chars().chain(fraction.chars()).any(is_digit)
        }
        None => exponent.is_some() && all(mantissa, is_digit),
    };
    let exponent_ok = match exponent {
        None => mantissa.contains('.'),
        Some(digits) => all(unsigned(digits), is_digit),
    };
    mantissa_ok && exponent_ok
}

/// A number in base sixty (1.1): `12:30`, `1:20:30`, `190:20:30.15`.
fn base_sixty(text: &str) -> bool {
    let mut parts = unsigned(text).split(':');
    let first = parts.next().unwrap_or("");
    if !first.starts_with(|c: char| c.is_ascii_digit()) || !all(first, |c| is_digit(c) || c == '_') {
        return false;
    }
    let rest: Vec<&str> = parts.collect();
    let Some((last, middle)) = rest.split_last() else {
        return false;
    };
    let sixty = |part: &str| match part.len() {
        1 => all(part, is_digit),
        2 => part.starts_with(|c: char| ('0'..='5').contains(&c)) && all(part, is_digit),
        _ => false,
    };
    let last = match last.split_once('.') {
        Some((part, fraction)) => {
            if !fraction.chars().all(|c| is_digit(c) || c == '_') {
                return false;
            }
            part
        }
        None => last,
    };
    middle.iter().all(|part| sixty(part)) && sixty(last)
}

/// Takes `low` to `high` digits from the front of `text`.
fn take_digits(text: &str, low: usize, high: usize) -> Option<(u32, &str)> {
    let count = text.chars().take(high).take_while(char::is_ascii_digit).count();
    if count < low {
        return None;
    }
    Some((text[..count].parse().ok()?, &text[count..]))
}

/// A date of 1.1, alone or with a time: the year, the month, the day, and whether the time is one.
fn timestamp(text: &str) -> Option<(u32, u32, u32, bool)> {
    let (year, rest) = take_digits(text, 4, 4)?;
    let (month, rest) = take_digits(rest.strip_prefix('-')?, 1, 2)?;
    let (day, rest) = take_digits(rest.strip_prefix('-')?, 1, 2)?;
    if rest.is_empty() {
        return Some((year, month, day, true));
    }
    let rest = match rest.strip_prefix(['T', 't']) {
        Some(after) => after,
        None => {
            let after = rest.trim_start_matches([' ', '\t']);
            if after.len() == rest.len() {
                return None;
            }
            after
        }
    };
    let (hour, rest) = take_digits(rest, 1, 2)?;
    let (minute, rest) = take_digits(rest.strip_prefix(':')?, 2, 2)?;
    let (second, rest) = take_digits(rest.strip_prefix(':')?, 2, 2)?;
    let rest = match rest.strip_prefix('.') {
        Some(after) => after.trim_start_matches(|c: char| c.is_ascii_digit()),
        None => rest,
    };
    let zone = rest.trim_start_matches([' ', '\t']);
    let zone_ok = if zone.is_empty() {
        rest.is_empty()
    } else if zone == "Z" {
        true
    } else {
        match zone.strip_prefix(['+', '-']).and_then(|after| take_digits(after, 1, 2)) {
            Some((_, "")) => true,
            Some((_, minutes)) => minutes
                .strip_prefix(':')
                .and_then(|after| take_digits(after, 2, 2))
                .is_some_and(|(_, end)| end.is_empty()),
            None => false,
        }
    };
    if !zone_ok {
        return None;
    }
    Some((year, month, day, hour <= 23 && minute <= 59 && second <= 59))
}

fn real_date(year: u32, month: u32, day: u32) -> bool {
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    year >= 1 && (1..=days).contains(&day)
}

/// What a value written plain may be read as.
fn reading(text: &str) -> Reading {
    // `y` and `n` are left out, as `wb` leaves them out: PyYAML and YAML 1.2 read them as texts.
    let words = ["yes", "no", "true", "false", "on", "off"];
    if text.is_empty() || text == "~" || text.eq_ignore_ascii_case("null") {
        Reading::Nothing
    } else if words.iter().any(|word| text.eq_ignore_ascii_case(word)) {
        Reading::Boolean
    } else if let Some(number) = whole(text) {
        number
    } else if other_integer(text) || float(text) || base_sixty(text) {
        Reading::Number
    } else if timestamp(text).is_some() {
        Reading::Date
    } else if text == "=" {
        Reading::Other
    } else {
        Reading::Text
    }
}

/// Whether a character may stand in a YAML file: tab, line breaks, and the printable characters.
fn printable(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{85}' | ' '..='~' | '\u{a0}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}')
        || c >= '\u{10000}'
}

/// Whether a character is a line break in YAML 1.1 and not in YAML 1.2, where it is part of a text.
fn break_of_one_version(c: char) -> bool {
    matches!(c, '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// The lines of a text, as the library counts them: CR LF, CR and LF each end one.
fn lines(text: &str) -> Vec<&str> {
    let mut all = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(['\r', '\n']) {
        all.push(&rest[..at]);
        let width = if rest[at..].starts_with("\r\n") { 2 } else { 1 };
        rest = &rest[at + width..];
    }
    all.push(rest);
    all
}

/// The version a `%YAML` directive on this line names, where it names one that is not 1.
fn other_version(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("%YAML")?;
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let version = rest.split_whitespace().next().unwrap_or("");
    let one = version.strip_prefix("1.").is_some_and(|minor| all(minor, is_digit));
    (!one).then_some(version)
}

/// The first fault of a text that is found before it is parsed, with its line.
fn before_parsing(text: &str) -> Option<(usize, String)> {
    let mut before_document = true;
    for (index, line) in lines(text).into_iter().enumerate() {
        let number = index + 1;
        if before_document {
            let first = line.trim_start_matches([' ', '\t']);
            if first == "..." || first.starts_with("... ") || first.starts_with("...\t") {
                return Some((
                    number,
                    "a document end (`...`) stands before the document; one document is read".to_string(),
                ));
            }
            before_document = first.is_empty() || first.starts_with('#') || first.starts_with('%');
        }
        if let Some(c) = line.chars().find(|c| !printable(*c)) {
            return Some((
                number,
                format!("it holds the character U+{:04X}, which YAML does not allow", c as u32),
            ));
        }
        if line.contains('\t') {
            return Some((
                number,
                "it holds a tab, which is not read: indent and separate with spaces, and write `\\t` in double quotes for a tab in a text".to_string(),
            ));
        }
        if let Some(c) = line.chars().find(|c| break_of_one_version(*c)) {
            return Some((
                number,
                format!(
                    "it holds the character U+{:04X}, which YAML 1.1 reads as a line break and YAML 1.2 does not",
                    c as u32
                ),
            ));
        }
        if let Some(version) = other_version(line) {
            return Some((number, format!("YAML version `{}` is not read; version 1 is", version)));
        }
    }
    None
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

fn nested_too_deep() -> String {
    format!("it is nested too deep to be read (more than {} levels)", DEEPEST)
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
            return Err((line, nested_too_deep()));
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
                        Value::Plain(text) if text.is_empty() => {
                            *waiting = Some((String::new(), node.line));
                            self.faults
                                .push((node.line, "a key is empty here; a key is a text".to_string()));
                            return;
                        }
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
                    let key_expected = self.key_expected();
                    if value == "<<" {
                        let words = if key_expected {
                            "a merge key (`<<`) is not read; write the keys out"
                        } else {
                            "`<<` written plain is a merge key in YAML 1.1; put the value in quotes"
                        };
                        self.faults.push((line, words.to_string()));
                    }
                    if !key_expected {
                        if let Some((year, month, day, time_ok)) = timestamp(&value) {
                            if !real_date(year, month, day) || !time_ok {
                                self.faults.push((
                                    line,
                                    format!(
                                        "`{}` written plain is a date in YAML 1.1, and no such date is; put the value in quotes",
                                        value
                                    ),
                                ));
                            }
                        }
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
    // Events are taken one by one, so a deep nesting does not deepen the stack.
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
                let words = match error.info() {
                    "recursion limit exceeded" => nested_too_deep(),
                    info => format!("it is not YAML: {}", info),
                };
                builder.faults.push((error.marker().line(), words));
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

/// The bytes of the plain file at `path`, read through the cap, or why not, as `wb`'s
/// `bounded::read_plain`. The path is never followed as a link, and it is the open file that is
/// looked at again, so a file swapped for a FIFO between the look and the open makes nothing wait.
fn read_plain(path: &Path) -> Result<Vec<u8>, String> {
    let words = |error: std::io::Error| match error.kind() {
        std::io::ErrorKind::NotFound => "it is not there".to_string(),
        _ => {
            let said = error.to_string();
            match said.find(" (os error") {
                Some(at) => said[..at].to_string(),
                None => said,
            }
        }
    };
    let not_plain = || "it is not a plain file".to_string();
    if !fs::symlink_metadata(path).map_err(words)?.file_type().is_file() {
        return Err(not_plain());
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path)
        .map_err(words)?;
    let opened = file.metadata().map_err(words)?;
    if !opened.file_type().is_file() {
        return Err(not_plain());
    }
    let too_big = || format!("it is over {} MiB", TEXT_CAP / (1024 * 1024));
    if opened.len() > TEXT_CAP {
        return Err(too_big());
    }
    let mut bytes = Vec::new();
    file.take(TEXT_CAP + 1).read_to_end(&mut bytes).map_err(words)?;
    if bytes.len() as u64 > TEXT_CAP {
        return Err(too_big());
    }
    Ok(bytes)
}

/// Reads the file at `path`, a plain file of `TEXT_CAP` bytes or fewer. Its top is a table.
pub fn load(path: &Path) -> Result<Node, LoadError> {
    let name = path.display().to_string();
    let bytes = read_plain(path).map_err(|reason| LoadError {
        message: format!("{}: it cannot be read ({})", name, reason),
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
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if let Some((line, words)) = before_parsing(text) {
        return Err(refused(format!("line {}: {}", line, words)));
    }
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

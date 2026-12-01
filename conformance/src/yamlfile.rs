//! The one loader of YAML of the runner, with the rules of `wb`'s (`src/yamlfile.rs` of fa1k3n/watchbill).
//!
//! It builds only plain values: texts, whole numbers, lists and tables.
//! A key written twice, a tag, an anchor, an alias and a merge key (`<<`) are refused, with the line.
//! A value is held to the type its field asks for. Where a text is asked for and a value written
//! plain may be read as something else (`yes`, `1.0`, a date), it is refused, and quotes are asked for.
//! A fault is a `LoadError`, whose message names the file and the line, and is never a panic.

use std::fmt;
use std::path::Path;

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
        todo!("yamlfile::Node::get {key}")
    }

    /// The value as a text. A value written plain that YAML may read as another type is refused,
    /// and the reason asks for quotes.
    pub fn text(&self) -> Result<&str, String> {
        todo!("yamlfile::Node::text")
    }

    /// The value as a whole number, written plain.
    pub fn whole(&self) -> Result<i64, String> {
        todo!("yamlfile::Node::whole")
    }

    /// The value as a list.
    pub fn list(&self) -> Result<&[Node], String> {
        todo!("yamlfile::Node::list")
    }

    /// The value as a table, its keys in the order of the file.
    pub fn table(&self) -> Result<&[(String, Node)], String> {
        todo!("yamlfile::Node::table")
    }
}

/// Reads the file at `path`. Its top is a table.
pub fn load(path: &Path) -> Result<Node, LoadError> {
    todo!("yamlfile::load {}", path.display())
}

/// Reads `text` as the file `name`, which only names it in a message.
pub fn load_str(name: &str, text: &str) -> Result<Node, LoadError> {
    todo!("yamlfile::load_str {name} {}", text.len())
}

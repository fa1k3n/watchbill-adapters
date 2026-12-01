//! An adapter file, read with the loader and held to the form of `docs/adapters.md`.
//!
//! A file not in its form is refused, with every fault named: each operation missing of a kind it
//! names, each operation of a kind it does not name, an interface the suites do not read.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::interface::Kind;

/// An adapter in its form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    pub path: PathBuf,
    pub name: String,
    /// `implements: interface:`, as written (`1.0`).
    pub interface: String,
    /// `implements: kinds:`, in the order of the file.
    pub kinds: Vec<Kind>,
    pub tools: Vec<String>,
    /// `values:`, each name with the example the file gives.
    pub values: Vec<(String, String)>,
    /// The file's `errors`, shared by every operation.
    pub errors: Vec<ErrorEntry>,
    /// Each operation by its name, in the order of the file.
    pub operations: Vec<(String, Operation)>,
}

impl Adapter {
    /// The operation `name`, where the file has it.
    pub fn operation(&self, name: &str) -> Option<&Operation> {
        todo!("Adapter::operation {name}")
    }
}

/// An operation of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    /// The lists of words, run in turn. A single list in the file is one list here.
    pub run: Vec<Vec<String>>,
    /// What `wb` gives on standard input (`description`), where the file says it.
    pub stdin: Option<String>,
    /// The `jq` program that turns the tool's answer into `wb`'s word.
    pub result: Option<String>,
    /// The operation's own `errors`, tried before the file's.
    pub errors: Vec<ErrorEntry>,
}

/// An entry of `errors`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorEntry {
    /// An exit status, a pattern of the tool's standard error, or both, and the word.
    Match {
        exit: Option<i64>,
        output: Option<String>,
        word: String,
    },
    /// `otherwise: <word>`: matches every failure.
    Otherwise(String),
}

/// A fault of a file's form: what it is about, where it is about a kind or an operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormFault {
    pub kind: Option<Kind>,
    pub operation: Option<String>,
    pub message: String,
}

/// A file that is refused, with each of its faults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub path: PathBuf,
    pub faults: Vec<FormFault>,
}

impl fmt::Display for Refusal {
    /// One line to each fault, each naming the file.
    fn fmt(&self, _formatter: &mut fmt::Formatter) -> fmt::Result {
        todo!("Refusal::fmt {}", self.path.display())
    }
}

/// Reads the adapter file at `path` and holds it to its form.
pub fn load(path: &Path) -> Result<Adapter, Refusal> {
    todo!("adapter::load {}", path.display())
}

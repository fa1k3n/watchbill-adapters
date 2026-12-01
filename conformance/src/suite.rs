//! The suites: one list of cases to each kind, the same for every adapter of the kind.
//!
//! Each operation has its good answers, with the word `wb` expects, and a case for each error word.
//! The recording of a tool is made for these cases: their inputs are fixed here.

use crate::adapter::Adapter;
use crate::interface::{ErrorWord, Kind};
use crate::recording::Recordings;

/// What `wb` expects of a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// This answer, word for word.
    Word(&'static str),
    /// Any answer in the shape of the operation (an address, which only the tool knows).
    Shape,
    /// This error word.
    Error(ErrorWord),
}

/// A case of a suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub kind: Kind,
    pub operation: &'static str,
    /// Its name in a line of `conform`: `good`, `one`, `none`, `green`, `red`, `pending`, or the error word.
    pub name: &'static str,
    /// `wb`'s placeholders, each with its value.
    pub given: Vec<(&'static str, &'static str)>,
    /// What `wb` gives on standard input: the description for `draft_change`, else nothing.
    pub stdin: &'static str,
    pub expect: Expect,
}

/// The cases of `kind`, in the order of its operations.
pub fn cases(kind: Kind) -> Vec<Case> {
    todo!("suite::cases {kind:?}")
}

/// Runs `case` on `adapter`. A failure says what it gave, and what `wb` expects.
pub fn run_case(adapter: &Adapter, recordings: &Recordings, case: &Case) -> Result<(), String> {
    todo!(
        "suite::run_case {} {} {}",
        adapter.name,
        recordings.recordings.len(),
        case.name
    )
}

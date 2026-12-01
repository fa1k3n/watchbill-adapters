//! Running an operation of an adapter against the recorded answers of its tool.
//!
//! The placeholders of each list of words are filled, each as one word: `wb`'s own from the case,
//! the adapter's values from the recording of the list's tool. The list is looked up in that
//! recording. Where several lists run, they run in turn and their outputs are joined. A list that
//! fails ends the operation, and its failure is mapped by `errors`, the operation's own first.
//! Where every list succeeds, `result` is run with `jq` on the joined output. The answer is what is
//! left, without its trailing line ends.

use std::fmt;

use crate::adapter::Adapter;
use crate::interface::ErrorWord;
use crate::recording::Recordings;

/// What an operation ends with: an answer, or an error word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Answer(String),
    Error(ErrorWord),
}

/// Why an operation could not be run: a fault of the adapter or of the recording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The adapter has no such operation.
    NoOperation { operation: String },
    /// No recording of the tool a list starts with.
    NoRecording { tool: String },
    /// The recording holds no answer to this list of words with this standard input.
    NotRecorded { argv: Vec<String>, stdin: String },
    /// A placeholder that neither the case nor the recording gives.
    NoValue { name: String },
    /// `jq` could not be run, or refused the program or its input, with what it said.
    Jq { message: String },
}

impl fmt::Display for Fault {
    fn fmt(&self, _formatter: &mut fmt::Formatter) -> fmt::Result {
        todo!("Fault::fmt {self:?}")
    }
}

/// Fills the placeholders of one word from `given`, each as one word. A placeholder is `{name}`,
/// `name` made of lower-case letters, digits and `_`.
pub fn fill(word: &str, given: &[(&str, &str)]) -> Result<String, Fault> {
    todo!("run::fill {word} {given:?}")
}

/// Runs `jq` with the program `program` on `input`, with no shell, and gives its output as text
/// (`jq -r`).
pub fn run_jq(program: &str, input: &str) -> Result<String, Fault> {
    todo!("run::run_jq {program} {input}")
}

/// What a failure of the tool in `operation` ends with: the first entry of the operation's own
/// `errors`, then of the file's, that matches its exit status and standard error. An error word
/// is an error; any other word of an operation's own `errors` is its answer.
pub fn word_of_failure(adapter: &Adapter, operation: &str, exit: i64, stderr: &str) -> Outcome {
    todo!("run::word_of_failure {} {operation} {exit} {stderr}", adapter.name)
}

/// Runs `operation` of `adapter` with `wb`'s placeholders `given` and the standard input `stdin`,
/// against `recordings`.
pub fn run_operation(
    adapter: &Adapter,
    operation: &str,
    given: &[(&str, &str)],
    stdin: &str,
    recordings: &Recordings,
) -> Result<Outcome, Fault> {
    todo!(
        "run::run_operation {} {operation} {given:?} {stdin} {}",
        adapter.name,
        recordings.recordings.len()
    )
}

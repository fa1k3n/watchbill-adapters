//! The suites: one list of cases to each kind, the same for every adapter of the kind.
//!
//! Each operation has its good answers, with the word `wb` expects, and a case for each error word.
//! The recording of a tool is made for these cases: their inputs are fixed here.

use crate::adapter::Adapter;
use crate::interface::{self, ErrorWord, Kind};
use crate::recording::Recordings;
use crate::run::{self, Outcome};

/// What `wb` expects of a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// This answer, word for word.
    Word(&'static str),
    /// The answer the recording names for the case, which only the tool knows.
    Recorded,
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
    /// What `wb` gives on standard input: the description for `draft_change`, else nothing.
    pub stdin: &'static str,
    pub expect: Expect,
}

/// The description `wb` gives `draft_change` in its cases.
const DESCRIPTION: &str = "The description of the new change.\n";

/// The input of the case of each error word: the issue or change of that number, or the branch of
/// that name.
fn error_input(word: ErrorWord, placeholder: &str) -> &'static str {
    let (number, branch) = match word {
        ErrorWord::NotFound => ("2", "not-found"),
        ErrorWord::NoAccess => ("3", "no-access"),
        ErrorWord::NotSignedIn => ("4", "not-signed-in"),
        ErrorWord::Unreachable => ("5", "unreachable"),
        ErrorWord::RateLimited => ("6", "rate-limited"),
        ErrorWord::Refused => ("7", "refused"),
    };
    if placeholder == "branch" {
        branch
    } else {
        number
    }
}

/// The good cases of `operation`: each name, the value of its placeholder, and what wb expects.
fn good_cases(operation: &str) -> Vec<(&'static str, &'static str, Expect)> {
    match operation {
        "issue_text" => vec![("good", "1", Expect::Recorded)],
        "change_text" => vec![("good", "1", Expect::Recorded)],
        "issue_address" | "change_address" => vec![("good", "1", Expect::Shape)],
        "change_of_branch" => vec![
            ("one", "with-change", Expect::Recorded),
            ("none", "without-change", Expect::Word("")),
        ],
        "draft_change" => vec![("good", "new-change", Expect::Shape)],
        "change_checks" => vec![
            ("green", "1", Expect::Word("green")),
            ("red", "8", Expect::Word("red")),
            ("pending", "9", Expect::Word("pending")),
        ],
        _ => Vec::new(),
    }
}

/// The cases of `kind`, in the order of its operations.
pub fn cases(kind: Kind) -> Vec<Case> {
    let mut all = Vec::new();
    for &operation in kind.operations() {
        let placeholder = interface::gives(operation)[0];
        let stdin = if interface::stdin_of(operation).is_some() {
            DESCRIPTION
        } else {
            ""
        };
        let _ = placeholder;
        let case = |name, expect| Case {
            kind,
            operation,
            name,
            stdin,
            expect,
        };
        for (name, _, expect) in good_cases(operation) {
            all.push(case(name, expect));
        }
        for word in ErrorWord::ALL {
            all.push(case(word.word(), Expect::Error(word)));
        }
    }
    all
}

/// What `wb` expects, in words for a message.
fn expected(case: &Case) -> String {
    match case.expect {
        Expect::Word(word) => format!("wb expects {:?}", word),
        // Stub of the test commit: the answers the suite fixed before.
        Expect::Recorded => format!(
            "wb expects {:?}",
            match case.operation {
                "issue_text" => "The text of issue 1.",
                "change_text" => "The text of change 1.",
                _ => "1",
            }
        ),
        Expect::Shape => format!("wb expects {}", interface::shape(case.operation)),
        Expect::Error(word) => format!("wb expects the error word {}", word.word()),
    }
}

/// Runs `case` on `adapter`. A failure says what it gave, and what `wb` expects.
pub fn run_case(adapter: &Adapter, recordings: &Recordings, case: &Case) -> Result<(), String> {
    // Stub of the test commit: the inputs the suite fixed before.
    let placeholder = interface::gives(case.operation)[0];
    let (value, recorded) = match ErrorWord::from_word(case.name) {
        Some(word) => (error_input(word, placeholder), ""),
        None => good_cases(case.operation)
            .into_iter()
            .find(|(name, _, _)| *name == case.name)
            .map(|(_, value, _)| {
                let recorded = match case.operation {
                    "issue_text" => "The text of issue 1.",
                    "change_text" => "The text of change 1.",
                    _ => "1",
                };
                (value, recorded)
            })
            .unwrap_or_default(),
    };
    let given = [(placeholder, value)];
    let outcome = run::run_operation(adapter, case.operation, &given, case.stdin, recordings)
        .map_err(|fault| format!("{}; {}", fault, expected(case)))?;
    let gave = match &outcome {
        Outcome::Answer(answer) => {
            let in_shape = interface::in_shape(case.operation, answer);
            let passes = match case.expect {
                Expect::Word(word) => in_shape && answer == word,
                Expect::Recorded => in_shape && answer == recorded,
                Expect::Shape => in_shape,
                Expect::Error(_) => false,
            };
            if passes {
                return Ok(());
            }
            if in_shape {
                format!("it gave {:?}", answer)
            } else {
                format!(
                    "it gave {:?}, which is not in the shape of {} ({})",
                    answer,
                    case.operation,
                    interface::shape(case.operation)
                )
            }
        }
        Outcome::Error(word) => {
            if case.expect == Expect::Error(*word) {
                return Ok(());
            }
            format!("it gave the error word {}", word.word())
        }
    };
    Err(format!("{}; {}", gave, expected(case)))
}

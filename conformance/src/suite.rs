//! The suites: one list of cases to each kind, the same for every adapter of the kind.
//!
//! Each operation has its good answers, with what `wb` expects, and a case for each error word.
//! The suite holds the cases, what `wb` expects of each, and the shapes. The input of each case,
//! and the answer where only the tool knows it, are named by the recording of the tool, in its
//! `cases:`, so a recording is made from the tool against a project of its own.

use crate::adapter::Adapter;
use crate::interface::{self, ErrorWord, Kind};
use crate::recording::{Input, Recording, Recordings};
use crate::run::{self, Fault, Outcome};

/// What `wb` expects of a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// This answer, word for word.
    Word(&'static str),
    /// The answer the recording names for the case, which only the tool knows: the text of an issue
    /// or a change, or the number of the change of a branch.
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
    /// Its name in a line of `conform`, and in `cases:` of a recording: `good`, `one`, `none`,
    /// `green`, `red`, `pending`, or the error word.
    pub name: &'static str,
    /// What `wb` gives on standard input: the description for `draft_change`, else nothing.
    pub stdin: &'static str,
    pub expect: Expect,
}

/// The description `wb` gives `draft_change` in its cases.
pub const DESCRIPTION: &str = "The description of the new change.\n";

/// The good cases of `operation`: each name, and what `wb` expects.
fn good_cases(operation: &str) -> Vec<(&'static str, Expect)> {
    match operation {
        "issue_text" | "change_text" => vec![("good", Expect::Recorded)],
        "issue_address" | "change_address" | "draft_change" => vec![("good", Expect::Shape)],
        "change_of_branch" => vec![("one", Expect::Recorded), ("none", Expect::Word(""))],
        "change_checks" => vec![
            ("green", Expect::Word("green")),
            ("red", Expect::Word("red")),
            ("pending", Expect::Word("pending")),
        ],
        _ => Vec::new(),
    }
}

/// The cases of `kind`, in the order of its operations.
pub fn cases(kind: Kind) -> Vec<Case> {
    let mut all = Vec::new();
    for &operation in kind.operations() {
        let stdin = if interface::stdin_of(operation).is_some() {
            DESCRIPTION
        } else {
            ""
        };
        let case = |name, expect| Case {
            kind,
            operation,
            name,
            stdin,
            expect,
        };
        for (name, expect) in good_cases(operation) {
            all.push(case(name, expect));
        }
        for word in ErrorWord::ALL {
            all.push(case(word.word(), Expect::Error(word)));
        }
    }
    all
}

/// The case `name` of `operation`, where the suites have it.
pub fn case(operation: &str, name: &str) -> Option<Case> {
    let kind = interface::kind_of(operation)?;
    cases(kind)
        .into_iter()
        .find(|case| case.operation == operation && case.name == name)
}

/// What `wb` expects, in words for a message.
fn expected(case: &Case, input: Option<&Input>) -> String {
    match case.expect {
        Expect::Word(word) => format!("wb expects {:?}", word),
        Expect::Recorded => match input.and_then(|input| input.answer.as_deref()) {
            Some(answer) => format!("wb expects {:?}", answer),
            None => "wb expects the answer the recording names".to_string(),
        },
        Expect::Shape => format!("wb expects {}", interface::shape(case.operation)),
        Expect::Error(word) => format!("wb expects the error word {}", word.word()),
    }
}

/// The tool an operation of `adapter` starts with, in its first list.
pub fn tool_of<'a>(adapter: &'a Adapter, operation: &str) -> Option<&'a str> {
    adapter
        .operation(operation)?
        .run
        .first()
        .and_then(|list| list.first())
        .map(String::as_str)
}

/// The reason the recording of the tool of `case` says the tool cannot give it, where it does: the
/// case is skipped, not run.
pub fn skipped<'a>(adapter: &Adapter, recordings: &'a Recordings, case: &Case) -> Option<&'a str> {
    let tool = tool_of(adapter, case.operation)?;
    recordings.of(tool)?.cannot(case.operation, case.name)
}

/// A call of the recording that a case of `cannot:` would start: the words of a list of the
/// operation, with the value `wb` gives left open, and a value that no case of `cases:` has. The
/// words of the first such call, where there is one.
pub fn call_of_cannot(adapter: &Adapter, recording: &Recording, operation: &str) -> Option<String> {
    let lists = &adapter.operation(operation)?.run;
    let placeholder = format!("{{{}}}", interface::gives(operation)[0]);
    let values: Vec<(&str, &str)> = recording
        .values
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    for call in &recording.calls {
        for list in lists.iter().filter(|list| list.len() == call.argv.len()) {
            let mut open = None;
            let same = list.iter().zip(&call.argv).all(|(word, said)| {
                if *word == placeholder {
                    open = Some(said.as_str());
                    true
                } else {
                    run::fill(word, &values).is_ok_and(|filled| filled == *said)
                }
            });
            let recorded = recording
                .cases
                .iter()
                .any(|input| input.operation == operation && Some(input.value.as_str()) == open);
            if same && !recorded {
                return Some(call.argv.join(" "));
            }
        }
    }
    None
}

/// Runs `case` on `adapter`, with the input the recording of the tool of its operation's first list
/// names for it. A failure says what it gave, and what `wb` expects.
pub fn run_case(adapter: &Adapter, recordings: &Recordings, case: &Case) -> Result<(), String> {
    let fail = |fault: Fault| format!("{}; {}", fault, expected(case, None));
    let operation = adapter.operation(case.operation).ok_or_else(|| {
        fail(Fault::NoOperation {
            operation: case.operation.to_string(),
        })
    })?;
    let tool = operation
        .run
        .first()
        .and_then(|list| list.first())
        .map(String::as_str)
        .unwrap_or_default();
    let recording = recordings
        .of(tool)
        .ok_or_else(|| fail(Fault::NoRecording { tool: tool.to_string() }))?;
    let input = recording.input(case.operation, case.name).ok_or_else(|| {
        format!(
            "the recording of {} names no input for the case {} {} in its `cases`; {}",
            tool,
            case.operation,
            case.name,
            expected(case, None)
        )
    })?;
    // wb's placeholder, then the values of the case's own, which win over the recording's.
    let placeholder = interface::gives(case.operation)[0];
    let mut given = vec![(placeholder, input.value.as_str())];
    given.extend(input.values.iter().map(|(name, value)| (name.as_str(), value.as_str())));
    let outcome = run::run_operation(adapter, case.operation, &given, case.stdin, recordings)
        .map_err(|fault| format!("{}; {}", fault, expected(case, Some(input))))?;
    let gave = match &outcome {
        Outcome::Answer(answer) => {
            let in_shape = interface::in_shape(case.operation, answer);
            let passes = match case.expect {
                Expect::Word(word) => in_shape && answer == word,
                Expect::Recorded => in_shape && input.answer.as_deref() == Some(answer.as_str()),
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
    Err(format!("{}; {}", gave, expected(case, Some(input))))
}

//! Running an operation of an adapter against the recorded answers of its tool.
//!
//! The placeholders of each list of words are filled, each as one word: `wb`'s own from the case,
//! the adapter's values from the recording of the list's tool. The list is looked up in that
//! recording. Where several lists run, they run in turn and their outputs are joined. A list that
//! fails ends the operation, and its failure is mapped by `errors`, the operation's own first.
//! Where every list succeeds, `result` is run with `jq` on the joined output. The answer is what is
//! left, without its trailing line ends.

use std::fmt;
use std::io::{Read, Write};
use std::process::{Command, Stdio};

use crate::adapter::{Adapter, ErrorEntry, Operation};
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
    /// One line.
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fault::NoOperation { operation } => write!(formatter, "the adapter has no operation {}", operation),
            Fault::NoRecording { tool } => write!(formatter, "there is no recording of the tool {}", tool),
            Fault::NotRecorded { argv, stdin } if stdin.is_empty() => {
                write!(formatter, "the recording holds no answer to `{}`", shown(argv))
            }
            Fault::NotRecorded { argv, stdin } => write!(
                formatter,
                "the recording holds no answer to `{}` with {:?} on standard input",
                shown(argv),
                stdin
            ),
            Fault::NoValue { name } => write!(formatter, "nothing gives the placeholder {{{}}}", name),
            Fault::Jq { message } => write!(
                formatter,
                "jq: {}",
                message.split_whitespace().collect::<Vec<_>>().join(" ")
            ),
        }
    }
}

/// A list of words as one line: each word as it is where it is plain, and in quotes where it is
/// empty or holds white space, a control character, a quote, a backslash or a backtick.
fn shown(argv: &[String]) -> String {
    argv.iter()
        .map(|word| {
            let plain = !word.is_empty()
                && !word
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\\' | '`'));
            if plain {
                word.clone()
            } else {
                format!("{:?}", word)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether `name` may be the name of a placeholder: lower-case letters, digits and `_`.
pub fn placeholder_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// The parts of a word: each text between placeholders, and each placeholder's name.
fn parts(word: &str) -> Vec<(bool, &str)> {
    let mut all = Vec::new();
    let mut text_from = 0;
    let mut at = 0;
    while let Some(found) = word[at..].find('{') {
        let open = at + found;
        let inside = &word[open + 1..];
        match inside.find('}') {
            Some(length) if placeholder_name(&inside[..length]) => {
                if open > text_from {
                    all.push((false, &word[text_from..open]));
                }
                all.push((true, &inside[..length]));
                at = open + length + 2;
                text_from = at;
            }
            _ => at = open + 1,
        }
    }
    if text_from < word.len() {
        all.push((false, &word[text_from..]));
    }
    all
}

/// The names of the placeholders of a word, in its order.
pub fn placeholders(word: &str) -> Vec<&str> {
    parts(word)
        .into_iter()
        .filter(|(placeholder, _)| *placeholder)
        .map(|(_, name)| name)
        .collect()
}

/// Fills the placeholders of one word from `given`, each as one word. A placeholder is `{name}`,
/// `name` made of lower-case letters, digits and `_`.
pub fn fill(word: &str, given: &[(&str, &str)]) -> Result<String, Fault> {
    let mut filled = String::new();
    for (placeholder, part) in parts(word) {
        if !placeholder {
            filled.push_str(part);
            continue;
        }
        match given.iter().find(|(name, _)| *name == part) {
            Some((_, value)) => filled.push_str(value),
            None => return Err(Fault::NoValue { name: part.to_string() }),
        }
    }
    Ok(filled)
}

/// Runs `jq` with the program `program` on `input`, with no shell, and gives its output as text
/// (`jq -r`). jq is given no environment but `PATH`, to find it: so it reads no `~/.jq`, and `env`
/// and `$ENV` give the program nothing of the host, and a recorded answer gives one word everywhere.
pub fn run_jq(program: &str, input: &str) -> Result<String, Fault> {
    let jq_fault = |message: String| Fault::Jq { message };
    let mut command = Command::new("jq");
    command.env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    let mut child = command
        .arg("-r")
        .arg(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| jq_fault(format!("it could not be started: {}", error)))?;
    let mut stdin = child.stdin.take();
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    // The input is written while the output is read, so neither waits on the other.
    let (output, errors) = std::thread::scope(|scope| {
        scope.spawn(|| {
            if let Some(mut pipe) = stdin.take() {
                let _ = pipe.write_all(input.as_bytes());
            }
        });
        let errors = scope.spawn(|| {
            let mut text = Vec::new();
            if let Some(pipe) = stderr.as_mut() {
                let _ = pipe.read_to_end(&mut text);
            }
            text
        });
        let mut output = Vec::new();
        if let Some(pipe) = stdout.as_mut() {
            let _ = pipe.read_to_end(&mut output);
        }
        (output, errors.join().unwrap_or_default())
    });
    let status = child
        .wait()
        .map_err(|error| jq_fault(format!("it could not be waited for: {}", error)))?;
    if !status.success() {
        let said = String::from_utf8_lossy(&errors).trim().to_string();
        let said = if said.is_empty() {
            format!("it ended with {}", status)
        } else {
            said
        };
        return Err(jq_fault(said));
    }
    String::from_utf8(output).map_err(|_| jq_fault("its output is not UTF-8".to_string()))
}

/// Whether an entry of `errors` matches a failure with this exit status and standard error.
fn matches<'a>(entry: &'a ErrorEntry, exit: i64, stderr: &str) -> Option<&'a str> {
    match entry {
        ErrorEntry::Otherwise(word) => Some(word),
        ErrorEntry::Match {
            exit: wanted,
            output,
            word,
        } => {
            let exit_matches = wanted.is_none_or(|wanted| wanted == exit);
            let output_matches = output
                .as_deref()
                .is_none_or(|pattern| pattern.split('|').any(|alternative| stderr.contains(alternative)));
            (exit_matches && output_matches).then_some(word.as_str())
        }
    }
}

/// What a failure of the tool in `operation` ends with: the first entry of the operation's own
/// `errors`, then of the file's, that matches its exit status and standard error. An error word
/// is an error; any other word of an operation's own `errors` is its answer.
pub fn word_of_failure(adapter: &Adapter, operation: &str, exit: i64, stderr: &str) -> Outcome {
    let own = adapter
        .operation(operation)
        .map(|operation| operation.errors.as_slice())
        .unwrap_or_default();
    word_of_failure_in(adapter, own, exit, stderr)
}

/// Like `word_of_failure`, for an operation whose own `errors` are `own`.
fn word_of_failure_in(adapter: &Adapter, own: &[ErrorEntry], exit: i64, stderr: &str) -> Outcome {
    let word = own
        .iter()
        .chain(adapter.errors.iter())
        .find_map(|entry| matches(entry, exit, stderr));
    match word {
        Some(word) => match ErrorWord::from_word(word) {
            Some(error) => Outcome::Error(error),
            None => Outcome::Answer(word.to_string()),
        },
        // A file in its form ends its errors with `otherwise`, so this is not reached.
        None => Outcome::Error(ErrorWord::Refused),
    }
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
    let Some(the_operation) = adapter.operation(operation) else {
        return Err(Fault::NoOperation {
            operation: operation.to_string(),
        });
    };
    let stdin = if the_operation.stdin.is_some() { stdin } else { "" };
    run_lists(adapter, the_operation, given, stdin, None, recordings)
}

/// Runs the lists of `the_operation`, which is an operation of the file or the `signed_in` of a tool,
/// for the case `case` where there is one: a call recorded for another case does not answer it.
pub fn run_lists(
    adapter: &Adapter,
    the_operation: &Operation,
    given: &[(&str, &str)],
    stdin: &str,
    case: Option<&str>,
    recordings: &Recordings,
) -> Result<Outcome, Fault> {
    let mut joined = String::new();
    for list in &the_operation.run {
        let tool = list.first().map(String::as_str).unwrap_or_default();
        let Some(recording) = recordings.of(tool) else {
            return Err(Fault::NoRecording { tool: tool.to_string() });
        };
        // wb's own first, then the values the tool was recorded with.
        let mut values: Vec<(&str, &str)> = given.to_vec();
        values.extend(
            recording
                .values
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str())),
        );
        let argv = list
            .iter()
            .map(|word| fill(word, &values))
            .collect::<Result<Vec<String>, Fault>>()?;
        let Some(call) = recording.answer_for(&argv, stdin, case) else {
            return Err(Fault::NotRecorded {
                argv,
                stdin: stdin.to_string(),
            });
        };
        if call.exit != 0 {
            return Ok(word_of_failure_in(
                adapter,
                &the_operation.errors,
                call.exit,
                &call.stderr,
            ));
        }
        joined.push_str(&call.stdout);
    }
    let answer = match &the_operation.result {
        Some(program) => run_jq(program, &joined)?,
        None => joined,
    };
    Ok(Outcome::Answer(answer.trim_end_matches(['\n', '\r']).to_string()))
}

//! The recorded answers of a tool: one file to each tool, `<tool>.yml`, read with the loader.
//!
//! A file holds `calls`, each with the words that were run (`argv`), what was given on standard
//! input (`stdin`), the exit status (`exit`), the standard output (`stdout`) and the standard error
//! (`stderr`), and `values`: the adapter's values the tool was run with. The runner never starts the
//! tool: a call is answered from here, or not at all.
//!
//! It also holds `cases`: for each operation, the input of each case of the suites, as the tool was
//! run for it: the value of `{issue}`, `{change}` or `{branch}`, the answer `wb` expects where only
//! the tool knows it (`text` for `issue_text` and `change_text`, `number` for `change_of_branch` `one`),
//! and `values` of the case's own, which win over the file's. A recording of a tool that no
//! operation starts with may leave `cases` out. A case it leaves out fails when it is run.
//!
//! Last, `cannot`: for an operation, the cases of the six error words the tool cannot give, each
//! with its reason. Such a case is skipped when it is run. It is not in `cases`.

use std::path::Path;

use crate::interface;
use crate::suite::{self, Expect};
use crate::yamlfile::{self, LoadError, Node};

/// One call of the tool, and what it answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub argv: Vec<String>,
    pub stdin: String,
    pub exit: i64,
    pub stdout: String,
    pub stderr: String,
}

/// The input of a case of the suites, as the recording of a tool names it in `cases:`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub operation: String,
    pub case: String,
    /// The value of the placeholder `wb` gives the operation: `{issue}`, `{change}` or `{branch}`.
    pub value: String,
    /// The answer `wb` expects where only the tool knows it.
    pub answer: Option<String>,
    /// The values of the case's own, each with its value.
    pub values: Vec<(String, String)>,
}

/// A case the tool cannot give, as the recording names it in `cannot:`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cannot {
    pub operation: String,
    pub case: String,
    pub reason: String,
}

/// The recorded answers of one tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// The tool, which is the file's name without `.yml`.
    pub tool: String,
    /// The values the tool was run with, each name with its value, in the order of the file.
    pub values: Vec<(String, String)>,
    /// The input of each case, from `cases:`.
    pub cases: Vec<Input>,
    /// The cases the tool cannot give, from `cannot:`.
    pub cannot: Vec<Cannot>,
    pub calls: Vec<Call>,
}

impl Recording {
    /// The input the recording names for the case `case` of `operation`.
    pub fn input(&self, operation: &str, case: &str) -> Option<&Input> {
        self.cases
            .iter()
            .find(|input| input.operation == operation && input.case == case)
    }

    /// The reason the tool cannot give the case `case` of `operation`, where the recording says so.
    pub fn cannot(&self, operation: &str, case: &str) -> Option<&str> {
        self.cannot
            .iter()
            .find(|cannot| cannot.operation == operation && cannot.case == case)
            .map(|cannot| cannot.reason.as_str())
    }

    /// The call run with exactly these words and this standard input, where it was recorded.
    pub fn answer(&self, argv: &[String], stdin: &str) -> Option<&Call> {
        self.calls.iter().find(|call| call.argv == argv && call.stdin == stdin)
    }
}

/// Holds a table to the keys it may have, and to those it needs.
fn keys(node: &Node, allowed: &[&str], needed: &[&str]) -> Result<(), String> {
    let entries = node.table()?;
    if let Some((key, value)) = entries.iter().find(|(key, _)| !allowed.contains(&key.as_str())) {
        return Err(format!(
            "line {}: the key `{}` is not one of a recording",
            value.line, key
        ));
    }
    if let Some(key) = needed.iter().find(|key| node.get(key).is_none()) {
        return Err(format!("line {}: the key `{}` is needed", node.line, key));
    }
    Ok(())
}

fn read_call(node: &Node) -> Result<Call, String> {
    keys(
        node,
        &["argv", "stdin", "exit", "stdout", "stderr"],
        &["argv", "stdin", "exit", "stdout", "stderr"],
    )?;
    let field = |key: &str| {
        node.get(key)
            .ok_or_else(|| format!("line {}: the key `{}` is needed", node.line, key))
    };
    let argv = field("argv")?
        .list()?
        .iter()
        .map(|word| word.text().map(str::to_string))
        .collect::<Result<Vec<String>, String>>()?;
    if argv.is_empty() {
        return Err(format!("line {}: `argv` is empty", node.line));
    }
    Ok(Call {
        argv,
        stdin: field("stdin")?.text()?.to_string(),
        exit: field("exit")?.whole()?,
        stdout: field("stdout")?.text()?.to_string(),
        stderr: field("stderr")?.text()?.to_string(),
    })
}

/// Reads one case of `cases`, with the recording's `values`.
fn read_case(operation: &str, name: &str, node: &Node, values: &[(String, String)]) -> Result<Input, String> {
    let what = format!("the case {} {}", operation, name);
    let Some(case) = suite::case(operation, name) else {
        let names: Vec<&str> = interface::kind_of(operation)
            .map(suite::cases)
            .unwrap_or_default()
            .iter()
            .filter(|case| case.operation == operation)
            .map(|case| case.name)
            .collect();
        return Err(format!(
            "line {}: `cases` names {}, which is not a case of the suites ({})",
            node.line,
            what,
            names.join(", ")
        ));
    };
    let placeholder = interface::gives(operation)[0];
    let answer_key = match case.expect {
        Expect::Recorded if operation == "change_of_branch" => Some("number"),
        Expect::Recorded => Some("text"),
        _ => None,
    };
    let mut allowed = vec![placeholder, "values"];
    allowed.extend(answer_key);
    let entries = node.table().map_err(|reason| format!("{}: {}", what, reason))?;
    if let Some((key, value)) = entries.iter().find(|(key, _)| !allowed.contains(&key.as_str())) {
        return Err(format!(
            "line {}: {}: the key `{}` is not one of the case; it has {}",
            value.line,
            what,
            key,
            allowed.join(", ")
        ));
    }
    let needed = |key: &str, why: &str| {
        node.get(key)
            .ok_or_else(|| format!("line {}: {} needs `{}`, {}", node.line, what, key, why))?
            .text()
            .map(str::to_string)
            .map_err(|reason| format!("{}: `{}`: {}", what, key, reason))
    };
    let value = needed(placeholder, "the value wb gives the operation")?;
    if value.is_empty() {
        return Err(format!("line {}: {}: `{}` is empty", node.line, what, placeholder));
    }
    let answer = match answer_key {
        None => None,
        Some(key) => {
            let answer = needed(key, "the answer wb expects of the tool")?;
            if key == "number" && (answer.is_empty() || !interface::in_shape(operation, &answer)) {
                return Err(format!(
                    "line {}: {}: `number` {:?} is not the number of a change: digits, without a leading zero",
                    node.line, what, answer
                ));
            }
            if key == "text" && answer.ends_with(['\n', '\r']) {
                return Err(format!(
                    "line {}: {}: `text` ends in a line end, which the runner drops from an answer, so it can never pass",
                    node.line, what
                ));
            }
            Some(answer)
        }
    };
    let own = match node.get("values") {
        None => Vec::new(),
        Some(own) => own
            .table()
            .map_err(|reason| format!("{}: `values`: {}", what, reason))?
            .iter()
            .map(|(name, value)| {
                if !values.iter().any(|(known, _)| known == name) {
                    return Err(format!(
                        "line {}: {}: the value `{}` is not one of the recording's `values`",
                        value.line, what, name
                    ));
                }
                value
                    .text()
                    .map(|text| (name.clone(), text.to_string()))
                    .map_err(|reason| format!("{}: the value `{}`: {}", what, name, reason))
            })
            .collect::<Result<_, String>>()?,
    };
    Ok(Input {
        operation: operation.to_string(),
        case: name.to_string(),
        value,
        answer,
        values: own,
    })
}

/// Reads `cases`: for each operation of the interface, its cases by name.
fn read_cases(node: &Node, values: &[(String, String)]) -> Result<Vec<Input>, String> {
    let mut all = Vec::new();
    for (operation, cases) in node.table().map_err(|reason| format!("`cases`: {}", reason))? {
        if interface::kind_of(operation).is_none() {
            return Err(format!(
                "line {}: `cases` names {}, which is not an operation of interface {}",
                cases.line,
                operation,
                interface::INTERFACE
            ));
        }
        let entries = cases
            .table()
            .map_err(|reason| format!("`cases` {}: {}", operation, reason))?;
        for (name, entry) in entries {
            all.push(read_case(operation, name, entry, values)?);
        }
    }
    Ok(all)
}

/// Reads `cannot`: for each operation of the interface, its error-word cases, each with a reason.
fn read_cannot(node: &Node, cases: &[Input]) -> Result<Vec<Cannot>, String> {
    let mut all = Vec::new();
    for (operation, entries) in node.table().map_err(|reason| format!("`cannot`: {}", reason))? {
        let Some(kind) = interface::kind_of(operation) else {
            return Err(format!(
                "line {}: `cannot` names {}, which is not an operation of interface {}",
                entries.line,
                operation,
                interface::INTERFACE
            ));
        };
        let entries = entries
            .table()
            .map_err(|reason| format!("`cannot` {}: {}", operation, reason))?;
        for (name, reason) in entries {
            let what = format!("`cannot` {} {}", operation, name);
            let Some(case) = suite::cases(kind)
                .into_iter()
                .find(|case| case.operation == *operation && case.name == name)
            else {
                return Err(format!("line {}: {} is not a case of the suites", reason.line, what));
            };
            if !matches!(case.expect, Expect::Error(_)) {
                return Err(format!(
                    "line {}: {}: only the cases of an error word may be listed, and {} is not an error word",
                    reason.line, what, name
                ));
            }
            if cases
                .iter()
                .any(|input| input.operation == *operation && input.case == *name)
            {
                return Err(format!(
                    "line {}: {}: the case is in `cases` too, and a case is in `cannot` or in `cases`, not both",
                    reason.line, what
                ));
            }
            let text = reason
                .text()
                .map_err(|why| format!("{}: the reason is not a text: {}", what, why))?;
            if text.trim().is_empty() {
                return Err(format!("line {}: {}: the reason is empty", reason.line, what));
            }
            if text.chars().any(char::is_control) {
                return Err(format!(
                    "line {}: {}: the reason holds a control character, as a line break or a tab, and is to be one line of plain text",
                    reason.line, what
                ));
            }
            all.push(Cannot {
                operation: operation.clone(),
                case: name.clone(),
                reason: text.to_string(),
            });
        }
    }
    Ok(all)
}

fn read(top: &Node, tool: String) -> Result<Recording, String> {
    keys(top, &["values", "cases", "cannot", "calls"], &["calls"])?;
    let values = match top.get("values") {
        None => Vec::new(),
        Some(values) => values
            .table()?
            .iter()
            .map(|(name, value)| value.text().map(|text| (name.clone(), text.to_string())))
            .collect::<Result<_, String>>()?,
    };
    let cases = match top.get("cases") {
        None => Vec::new(),
        Some(cases) => read_cases(cases, &values)?,
    };
    let cannot = match top.get("cannot") {
        None => Vec::new(),
        Some(cannot) => read_cannot(cannot, &cases)?,
    };
    let mut calls: Vec<Call> = Vec::new();
    for node in top.get("calls").map(Node::list).transpose()?.unwrap_or_default() {
        let call = read_call(node)?;
        if calls
            .iter()
            .any(|other| other.argv == call.argv && other.stdin == call.stdin)
        {
            return Err(format!(
                "line {}: the call `{}` is recorded twice with the same standard input",
                node.line,
                call.argv.join(" ")
            ));
        }
        calls.push(call);
    }
    Ok(Recording {
        tool,
        values,
        cases,
        cannot,
        calls,
    })
}

/// Reads the recording at `path`.
pub fn load(path: &Path) -> Result<Recording, LoadError> {
    let top = yamlfile::load(path)?;
    let tool = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    read(&top, tool).map_err(|reason| LoadError {
        message: format!("{}: {}", path.display(), reason),
    })
}

/// The recordings of a folder, each found by its tool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recordings {
    pub recordings: Vec<Recording>,
}

impl Recordings {
    /// Reads every `*.yml` of `folder`.
    pub fn load(folder: &Path) -> Result<Recordings, LoadError> {
        let entries = std::fs::read_dir(folder).map_err(|error| LoadError {
            message: format!("{}: the folder could not be read: {}", folder.display(), error),
        })?;
        let mut paths: Vec<_> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_file() && path.extension().is_some_and(|ending| ending == "yml"))
            .collect();
        paths.sort();
        let recordings = paths
            .iter()
            .map(|path| load(path))
            .collect::<Result<Vec<_>, LoadError>>()?;
        Ok(Recordings { recordings })
    }

    /// The recording of `tool`, where the folder has one.
    pub fn of(&self, tool: &str) -> Option<&Recording> {
        self.recordings.iter().find(|recording| recording.tool == tool)
    }
}

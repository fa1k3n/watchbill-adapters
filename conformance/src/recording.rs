//! The recorded answers of a tool: one file to each tool, `<tool>.yml`, read with the loader.
//!
//! A file holds `calls`, each with the words that were run (`argv`), what was given on standard
//! input (`stdin`), the exit status (`exit`), the standard output (`stdout`) and the standard error
//! (`stderr`), and `values`: the adapter's values the tool was run with. The runner never starts the
//! tool: a call is answered from here, or not at all.

use std::path::Path;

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

/// The recorded answers of one tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// The tool, which is the file's name without `.yml`.
    pub tool: String,
    /// The values the tool was run with, each name with its value, in the order of the file.
    pub values: Vec<(String, String)>,
    /// The input of each case, from `cases:`.
    pub cases: Vec<Input>,
    pub calls: Vec<Call>,
}

impl Recording {
    /// The input the recording names for the case `case` of `operation`.
    pub fn input(&self, operation: &str, case: &str) -> Option<&Input> {
        let _ = (operation, case);
        todo!("the stub of the test commit")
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

fn read(top: &Node, tool: String) -> Result<Recording, String> {
    keys(top, &["values", "cases", "calls"], &["calls"])?;
    let values = match top.get("values") {
        None => Vec::new(),
        Some(values) => values
            .table()?
            .iter()
            .map(|(name, value)| value.text().map(|text| (name.clone(), text.to_string())))
            .collect::<Result<_, String>>()?,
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
        cases: Vec::new(),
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

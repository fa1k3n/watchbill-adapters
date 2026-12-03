//! An adapter file, read with the loader and held to the form of `docs/adapters.md`.
//!
//! A file not in its form is refused, with every fault named: each operation missing of a kind it
//! names, each operation of a kind it does not name, an interface the suites do not read.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::interface::{self, ErrorWord, Kind, INTERFACE};
use crate::run;
use crate::yamlfile::{self, Node};

/// An adapter in its form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    pub path: PathBuf,
    pub name: String,
    /// `implements: interface:`, as written (`1.0`).
    pub interface: String,
    /// `implements: kinds:`, in the order of the file.
    pub kinds: Vec<Kind>,
    /// `tools:`, each tool in the order of the file.
    pub tools: Vec<Tool>,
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
        self.operations
            .iter()
            .find(|(operation, _)| operation == name)
            .map(|(_, operation)| operation)
    }
}

/// A tool of the file's `tools` table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    pub name: String,
    /// How a person signs in to it, as text. `wb` shows it and never runs it.
    pub sign_in: Option<String>,
    /// The operation that says whether the person is signed in: `run` and `errors`, no `result`.
    pub signed_in: Option<Operation>,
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
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        for (number, fault) in self.faults.iter().enumerate() {
            if number > 0 {
                writeln!(formatter)?;
            }
            write!(formatter, "{}: {}", self.path.display(), fault.message)?;
        }
        Ok(())
    }
}

/// The faults of one file, as they are found.
struct Faults(Vec<FormFault>);

impl Faults {
    fn file(&mut self, message: String) {
        self.push(None, None, message);
    }

    fn push(&mut self, kind: Option<Kind>, operation: Option<&str>, message: String) {
        // A message is one line.
        let message = message.lines().collect::<Vec<_>>().join(" ");
        self.0.push(FormFault {
            kind,
            operation: operation.map(str::to_string),
            message,
        });
    }
}

/// Faults a table for a key it may not have.
fn only(node: &Node, allowed: &[&str], what: &str) -> Vec<String> {
    match node.table() {
        Err(reason) => vec![format!("{}: {}", what, reason)],
        Ok(entries) => entries
            .iter()
            .filter(|(key, _)| !allowed.contains(&key.as_str()))
            .map(|(key, value)| {
                format!(
                    "line {}: the key `{}` is not one of {}; it has {}",
                    value.line,
                    key,
                    what,
                    allowed.join(", ")
                )
            })
            .collect(),
    }
}

/// The text of a key that is needed.
fn needed_text(node: &Node, key: &str, what: &str) -> Result<String, String> {
    match node.get(key) {
        None => Err(format!("line {}: {} needs the key `{}`", node.line, what, key)),
        Some(value) => value
            .text()
            .map(str::to_string)
            .map_err(|reason| format!("`{}`: {}", key, reason)),
    }
}

/// A list of texts.
fn texts(node: &Node, key: &str) -> Result<Vec<String>, String> {
    node.list()
        .map_err(|reason| format!("`{}`: {}", key, reason))?
        .iter()
        .map(|item| item.text().map(str::to_string))
        .collect::<Result<Vec<_>, String>>()
        .map_err(|reason| format!("`{}`: {}", key, reason))
}

/// Whether a name is in the form of the page: one or two parts, `/` between, each of letters,
/// digits, `.`, `_` and `-`, not starting with `.` or `-`.
fn name_in_form(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    parts.len() <= 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with(['.', '-'])
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        })
}

/// Whether the interface is major.minor: digits, a point, digits.
fn major_minor(text: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    text.split_once('.')
        .is_some_and(|(major, minor)| digits(major) && digits(minor))
}

/// Reads a list of `errors`. `word_ok` says whether a word may stand in it, and else why not.
fn read_errors(node: &Node, word_ok: &dyn Fn(&str) -> Result<(), String>) -> Result<Vec<ErrorEntry>, Vec<String>> {
    let items = node.list().map_err(|reason| vec![format!("`errors`: {}", reason)])?;
    let mut entries = Vec::new();
    let mut faults = Vec::new();
    for (number, item) in items.iter().enumerate() {
        let entry = if item.get("otherwise").is_some() {
            faults.extend(only(item, &["otherwise"], "an entry `otherwise` of `errors`"));
            if number + 1 != items.len() {
                faults.push(format!("line {}: `otherwise` is the last entry of `errors`", item.line));
            }
            match needed_text(item, "otherwise", "an entry of `errors`") {
                Ok(word) => ErrorEntry::Otherwise(word),
                Err(reason) => {
                    faults.push(reason);
                    continue;
                }
            }
        } else {
            faults.extend(only(item, &["exit", "output", "word"], "an entry of `errors`"));
            if item.table().is_err() {
                continue;
            }
            let exit = match item.get("exit").map(Node::whole).transpose() {
                Ok(exit) => exit,
                Err(reason) => {
                    faults.push(format!("`exit` is a whole number: {}", reason));
                    None
                }
            };
            let output = match item.get("output").map(Node::text).transpose() {
                Ok(output) => output.map(str::to_string),
                Err(reason) => {
                    faults.push(format!("`output`: {}", reason));
                    None
                }
            };
            if item.get("exit").is_none() && item.get("output").is_none() {
                faults.push(format!(
                    "line {}: an entry of `errors` gives `exit`, `output` or both",
                    item.line
                ));
            }
            if let Some(pattern) = &output {
                if pattern.split('|').any(str::is_empty) {
                    faults.push(format!(
                        "line {}: the pattern {:?} has an empty alternative, which matches every failure",
                        item.line, pattern
                    ));
                }
            }
            match needed_text(item, "word", "an entry of `errors`") {
                Ok(word) => ErrorEntry::Match { exit, output, word },
                Err(reason) => {
                    faults.push(reason);
                    continue;
                }
            }
        };
        let word = match &entry {
            ErrorEntry::Otherwise(word) | ErrorEntry::Match { word, .. } => word,
        };
        if let Err(reason) = word_ok(word) {
            faults.push(format!("line {}: {}", item.line, reason));
        }
        entries.push(entry);
    }
    if faults.is_empty() {
        Ok(entries)
    } else {
        Err(faults)
    }
}

fn error_word(word: &str) -> Result<(), String> {
    match ErrorWord::from_word(word) {
        Some(_) => Ok(()),
        None => Err(format!(
            "`{}` is not an error word; they are {}",
            word,
            ErrorWord::ALL.map(ErrorWord::word).join(", ")
        )),
    }
}

/// The lists of words of `run`: one list, or a list of lists.
fn read_run(node: &Node) -> Result<Vec<Vec<String>>, String> {
    let items = node
        .list()
        .map_err(|reason| format!("`run` is a list of words: {}", reason))?;
    if items.is_empty() {
        return Err(format!("line {}: `run` is empty", node.line));
    }
    let lists: Vec<&Node> = if items.iter().all(|item| item.list().is_ok()) {
        items.iter().collect()
    } else if items.iter().any(|item| item.list().is_ok()) {
        return Err(format!(
            "line {}: `run` is a list of words, or a list of lists of words, not both",
            node.line
        ));
    } else {
        vec![node]
    };
    lists
        .into_iter()
        .map(|list| {
            let words = texts(list, "run")?;
            if words.is_empty() {
                return Err(format!("line {}: a list of `run` is empty", list.line));
            }
            Ok(words)
        })
        .collect()
}

/// What the file says of the tools and values, for the operations to be held to.
struct Context<'a> {
    /// The names of the tools, where the table was read: a table that was not read is faulted once.
    tools: Option<&'a [&'a str]>,
    values: &'a [(String, String)],
}

/// Reads one operation of a kind the file names, or the `signed_in` of a tool, noting its faults.
/// The `signed_in` of a tool has `run` and `errors` alone: it answers by its exit status.
fn read_operation(
    name: &str,
    kind: Option<Kind>,
    what: String,
    node: &Node,
    context: &Context,
    faults: &mut Faults,
) -> Option<Operation> {
    let before = faults.0.len();
    let mut fault = |message: String| faults.push(kind, Some(name), format!("{}: {}", what, message));
    let allowed: &[&str] = if kind.is_some() {
        &["run", "stdin", "result", "errors"]
    } else {
        &["run", "errors"]
    };
    let own = if kind.is_some() {
        "an operation"
    } else {
        "a `signed_in`"
    };
    for reason in only(node, allowed, own) {
        fault(reason);
    }
    if node.table().is_err() {
        return None;
    }
    let run = match node.get("run") {
        None => {
            fault(format!("line {}: it needs the key `run`", node.line));
            Vec::new()
        }
        Some(run) => read_run(run).unwrap_or_else(|reason| {
            fault(reason);
            Vec::new()
        }),
    };
    for list in &run {
        if let Some(tools) = context.tools.filter(|tools| !tools.contains(&list[0].as_str())) {
            fault(format!(
                "the list `{}` starts with `{}`, which is not one of its tools ({})",
                list.join(" "),
                list[0],
                tools.join(", ")
            ));
        }
        for word in list {
            for placeholder in run::placeholders(word) {
                let of_wb = interface::gives(name).contains(&placeholder);
                let a_value = context.values.iter().any(|(value, _)| value == placeholder);
                if !of_wb && !a_value {
                    fault(format!(
                        "the placeholder {{{}}} is neither one wb gives it ({}) nor one of the values",
                        placeholder,
                        interface::gives(name).join(", ")
                    ));
                }
            }
        }
    }
    let stdin = match node.get("stdin").map(Node::text).transpose() {
        Err(reason) => {
            fault(format!("`stdin`: {}", reason));
            None
        }
        Ok(None) => None,
        Ok(Some(given)) => {
            match interface::stdin_of(name) {
                None => fault(format!("`stdin`: wb gives {} nothing on standard input", name)),
                Some(gives) if gives != given => fault(format!(
                    "`stdin`: wb gives {} `{}` on standard input, not `{}`",
                    name, gives, given
                )),
                Some(_) => {}
            }
            Some(given.to_string())
        }
    };
    if node.get("stdin").is_none() {
        if let Some(gives) = interface::stdin_of(name) {
            fault(format!(
                "it needs `stdin: {}`: wb gives {} the {} on standard input",
                gives, name, gives
            ));
        }
    }
    let result = match node.get("result").map(Node::text).transpose() {
        Err(reason) => {
            fault(format!("`result` is one text, a jq program: {}", reason));
            None
        }
        // jq reads a first word that starts with `-` as an option, so the program would not be what the file says.
        Ok(Some(program)) if program.starts_with('-') => {
            fault(format!(
                "`result` {:?} starts with `-`, which jq reads as an option and not as the program",
                program
            ));
            None
        }
        Ok(result) => result.map(str::to_string),
    };
    let word_ok = |word: &str| {
        if ErrorWord::from_word(word).is_some() || interface::in_shape(name, word) {
            Ok(())
        } else {
            Err(format!(
                "`{}` is neither an error word nor an answer of {} ({})",
                word,
                name,
                interface::shape(name)
            ))
        }
    };
    let errors = match node.get("errors") {
        None => Vec::new(),
        Some(errors) => read_errors(errors, &word_ok).unwrap_or_else(|reasons| {
            for reason in reasons {
                fault(reason);
            }
            Vec::new()
        }),
    };
    (faults.0.len() == before).then_some(Operation {
        run,
        stdin,
        result,
        errors,
    })
}

/// Reads one tool of the `tools` table: its `sign_in`, and its `signed_in` where it has one.
fn read_tool(name: &str, node: &Node, context: &Context, faults: &mut Faults) -> Option<Tool> {
    let what = format!("the tool `{}`", name);
    let before = faults.0.len();
    for reason in only(node, &["sign_in", "signed_in"], "a tool") {
        faults.file(format!("{}: {}", what, reason));
    }
    if node.table().is_err() {
        return None;
    }
    let sign_in = match node.get("sign_in").map(Node::text).transpose() {
        Err(reason) => {
            faults.file(format!("{}: `sign_in` is one line of text: {}", what, reason));
            None
        }
        Ok(Some(text)) if text.trim().is_empty() || text.chars().any(char::is_control) => {
            faults.file(format!(
                "{}: `sign_in` is one line of text, not blank and with no line break or tab",
                what
            ));
            None
        }
        Ok(sign_in) => sign_in.map(str::to_string),
    };
    let signed_in = node.get("signed_in").and_then(|signed_in| {
        let label = format!("the `signed_in` of the tool `{}`", name);
        read_operation("signed_in", None, label, signed_in, context, faults)
    });
    if signed_in.is_some() && node.get("sign_in").is_none() {
        faults.file(format!(
            "{}: it has `signed_in` and no `sign_in`; say how a person signs in to it",
            what
        ));
    }
    (faults.0.len() == before).then(|| Tool {
        name: name.to_string(),
        sign_in,
        signed_in,
    })
}

/// Holds the top of a file to the form, and gives the adapter or every fault.
fn read(path: &Path, top: &Node) -> Result<Adapter, Vec<FormFault>> {
    let mut faults = Faults(Vec::new());

    // The interface first: where the suites do not read it, nothing else of the file is read.
    let implements = top.get("implements");
    let interface = match implements {
        None => {
            faults.file("it needs the key `implements`, with `interface` and `kinds`".to_string());
            None
        }
        Some(implements) => match needed_text(implements, "interface", "`implements`") {
            Err(reason) => {
                faults.file(format!(
                    "`implements`: {}; the interface is major.minor in quotes (\"{}\")",
                    reason, INTERFACE
                ));
                None
            }
            Ok(interface) if !major_minor(&interface) => {
                faults.file(format!(
                    "the interface {:?} is not major.minor in quotes (\"{}\")",
                    interface, INTERFACE
                ));
                None
            }
            Ok(interface) if interface != INTERFACE => {
                return Err(vec![FormFault {
                    kind: None,
                    operation: None,
                    message: format!(
                        "it is written to interface {}, and the suites read interface {} alone",
                        interface, INTERFACE
                    ),
                }]);
            }
            Ok(interface) => Some(interface),
        },
    };

    for reason in only(
        top,
        &["name", "implements", "tools", "values", "errors", "operations"],
        "an adapter",
    ) {
        faults.file(reason);
    }
    let name = match needed_text(top, "name", "an adapter") {
        Ok(name) if name_in_form(&name) => Some(name),
        Ok(name) => {
            faults.file(format!(
                "the name {:?} is not in the form: letters, digits, `.`, `_` and `-`, one `/` at most",
                name
            ));
            None
        }
        Err(reason) => {
            faults.file(reason);
            None
        }
    };

    let mut kinds = Vec::new();
    if let Some(implements) = implements {
        for reason in only(implements, &["interface", "kinds"], "`implements`") {
            faults.file(reason);
        }
        match implements.get("kinds") {
            None => faults.file(format!("line {}: `implements` needs the key `kinds`", implements.line)),
            Some(node) => match texts(node, "kinds") {
                Err(reason) => faults.file(format!("{}; `kinds` is a list", reason)),
                Ok(words) => {
                    for word in words {
                        match Kind::from_name(&word) {
                            None => faults.file(format!(
                                "the kind `{}` is not one of interface {} ({})",
                                word,
                                INTERFACE,
                                Kind::ALL.map(Kind::name).join(", ")
                            )),
                            Some(kind) if kinds.contains(&kind) => {
                                faults.file(format!("the kind `{}` is named twice", word))
                            }
                            Some(kind) => kinds.push(kind),
                        }
                    }
                }
            },
        }
    }

    let values: Vec<(String, String)> = match top.get("values").map(Node::table).transpose() {
        Err(reason) => {
            faults.file(format!("`values`: {}", reason));
            Vec::new()
        }
        Ok(None) => Vec::new(),
        Ok(Some(entries)) => entries
            .iter()
            .filter_map(|(name, value)| {
                if interface::PLACEHOLDERS.contains(&name.as_str()) {
                    faults.file(format!(
                        "line {}: the value `{}` has the name of a placeholder wb gives; a value is named otherwise",
                        value.line, name
                    ));
                    return None;
                }
                if !run::placeholder_name(name) {
                    faults.file(format!(
                        "line {}: the value `{}` is not named as a placeholder is: lower-case letters, digits and `_`",
                        value.line, name
                    ));
                    return None;
                }
                match value.text() {
                    Ok(text) => Some((name.clone(), text.to_string())),
                    Err(reason) => {
                        faults.file(format!("the value `{}`: {}", name, reason));
                        None
                    }
                }
            })
            .collect(),
    };

    // The tools, with their `sign_in` and `signed_in`, which need the values to be read.
    let mut tools_read = true;
    let tool_nodes: Vec<(String, &Node)> = match top.get("tools") {
        None => {
            faults.file("it needs the key `tools`".to_string());
            Vec::new()
        }
        Some(node) => match node.table() {
            Ok(entries) => entries.iter().map(|(name, node)| (name.clone(), node)).collect(),
            Err(reason) => {
                tools_read = false;
                faults.file(format!(
                    "`tools` is a table with an entry for each tool (`gh: {{sign_in: gh auth login}}`), not a list of words: {}",
                    reason
                ));
                Vec::new()
            }
        },
    };
    let tool_names: Vec<&str> = tool_nodes.iter().map(|(name, _)| name.as_str()).collect();
    let context = Context {
        tools: tools_read.then_some(tool_names.as_slice()),
        values: &values,
    };
    let tools: Vec<Tool> = tool_nodes
        .iter()
        .filter_map(|(name, node)| read_tool(name, node, &context, &mut faults))
        .collect();

    let errors = match top.get("errors") {
        None => {
            faults.file("it needs the key `errors`, ending with `otherwise`".to_string());
            Vec::new()
        }
        Some(node) => match read_errors(node, &error_word) {
            Ok(errors) => {
                if !matches!(errors.last(), Some(ErrorEntry::Otherwise(_))) {
                    faults.file("its `errors` end with `otherwise`".to_string());
                }
                errors
            }
            Err(reasons) => {
                for reason in reasons {
                    faults.file(reason);
                }
                Vec::new()
            }
        },
    };

    let mut operations = Vec::new();
    match top.get("operations").map(Node::table).transpose() {
        Err(reason) => faults.file(format!("`operations`: {}", reason)),
        Ok(None) => faults.file("it needs the key `operations`".to_string()),
        Ok(Some(entries)) => {
            for (name, node) in entries {
                match interface::kind_of(name) {
                    None => faults.push(
                        None,
                        Some(name),
                        format!(
                            "line {}: {} is not an operation of interface {}; an adapter adds no operation of its own",
                            node.line, name, INTERFACE
                        ),
                    ),
                    Some(kind) if !kinds.contains(&kind) => faults.push(
                        Some(kind),
                        Some(name),
                        format!(
                            "line {}: {} is an operation of the kind {}, which it does not name in `kinds`",
                            node.line,
                            name,
                            kind.name()
                        ),
                    ),
                    Some(kind) => {
                        if let Some(operation) = read_operation(
                            name,
                            Some(kind),
                            format!("the operation {}", name),
                            node,
                            &context,
                            &mut faults,
                        ) {
                            operations.push((name.clone(), operation));
                        }
                    }
                }
            }
            for kind in &kinds {
                for operation in kind.operations() {
                    if !entries.iter().any(|(name, _)| name == operation) {
                        faults.push(
                            Some(*kind),
                            Some(operation),
                            format!(
                                "it names the kind {} and has no {}; a kind is implemented whole",
                                kind.name(),
                                operation
                            ),
                        );
                    }
                }
            }
        }
    }

    match (faults.0.is_empty(), name, interface) {
        (true, Some(name), Some(interface)) => Ok(Adapter {
            path: path.to_path_buf(),
            name,
            interface,
            kinds,
            tools,
            values,
            errors,
            operations,
        }),
        _ => Err(faults.0),
    }
}

/// Reads the adapter file at `path` and holds it to its form.
pub fn load(path: &Path) -> Result<Adapter, Refusal> {
    let refusal = |faults| Refusal {
        path: path.to_path_buf(),
        faults,
    };
    let top = yamlfile::load(path).map_err(|error| {
        // The loader names the file itself; the line of the refusal names it once.
        let prefix = format!("{}: ", path.display());
        let message = error
            .message
            .strip_prefix(&prefix)
            .unwrap_or(&error.message)
            .to_string();
        refusal(vec![FormFault {
            kind: None,
            operation: None,
            message,
        }])
    })?;
    read(path, &top).map_err(refusal)
}

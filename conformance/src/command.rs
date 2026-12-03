//! The command `conform [--recordings <folder>] [<adapter file>...]`.
//!
//! It runs the suite of each kind each file names, and prints one line to each case:
//! `ok <file> <kind> <operation> <case>`, or
//! `FAILED <file> <kind> <operation> <case>: <what it gave, and what wb expects>`.
//! A file not in its form gives one line to each fault, `load` in place of the case, and `-` in
//! place of a kind or an operation the fault is not about.
//! With no file, it takes every `adapters/*.yml` under `cwd`, and none is not a failure. Those are
//! the package's adapters, and a name with `/` is refused among them; a file given by hand may have
//! any name in its form.
//! The recordings are those of `--recordings`, or of `conformance/recordings/` under `cwd`.
//! After the kinds, each tool with a `signed_in` has three lines of it, `ok <file> <tool> signed_in signed_in`,
//! `ok <file> <tool> signed_in not_signed_in` and `ok <file> <tool> signed_in unreachable`.
//! A tool the recording has calls of that has no `sign_in` gives
//! `FAILED <file> <tool> sign_in check: <what is wrong>`.
//! A case the recording of the tool lists in `cannot:` is not run: its line is
//! `skipped <file> <kind> <operation> <case>: <reason>`, it is not a failure, and the last line
//! counts the cases skipped, like `skipped 14 cases`, where there were any.
//! Exit 0 where every case passes, 1 where one fails, 2 where it is used wrongly.

use std::io::Write;
use std::path::Path;

use crate::adapter;
use crate::interface::Kind;
use crate::recording::Recordings;
use crate::suite;

const USAGE: &str = "usage: conform [--recordings <folder>] [<adapter file>...]";

/// What the command was asked to do.
struct Asked {
    recordings: Option<String>,
    files: Vec<String>,
}

fn parse(args: &[String]) -> Result<Asked, String> {
    let mut asked = Asked {
        recordings: None,
        files: Vec::new(),
    };
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == "--recordings" {
            match words.next() {
                Some(folder) => asked.recordings = Some(folder.clone()),
                None => return Err("--recordings needs a folder".to_string()),
            }
        } else if word.starts_with('-') && word.len() > 1 {
            return Err(format!("{} is not a flag of conform", word));
        } else {
            asked.files.push(word.clone());
        }
    }
    Ok(asked)
}

/// Every `adapters/*.yml` under `cwd`, by name, as paths relative to it.
fn adapters_of_checkout(cwd: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(cwd.join("adapters")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".yml"))
        .collect();
    names.sort();
    names.into_iter().map(|name| format!("adapters/{}", name)).collect()
}

/// What running one file gave.
struct Ran {
    lines: Vec<String>,
    passed: bool,
    skipped: usize,
}

/// The lines of one file, and whether none of them failed. `of_package` where the file is one
/// of `adapters/` that `conform` took itself.
fn run_file(file: &str, cwd: &Path, recordings: &Recordings, of_package: bool) -> Result<Ran, String> {
    let loaded = adapter::load(&cwd.join(file)).and_then(|adapter| {
        if of_package && adapter.name.contains('/') {
            return Err(adapter::Refusal {
                path: adapter.path.clone(),
                faults: vec![adapter::FormFault {
                    kind: None,
                    operation: None,
                    message: format!(
                        "the name {:?} has a `/`, and the adapters of the package have names without one",
                        adapter.name
                    ),
                }],
            });
        }
        Ok(adapter)
    });
    let adapter = match loaded {
        Ok(adapter) => adapter,
        Err(refusal) => {
            let lines = refusal
                .faults
                .iter()
                .map(|fault| {
                    format!(
                        "FAILED {} {} {} load: {}",
                        file,
                        fault.kind.map_or("-", Kind::name),
                        fault.operation.as_deref().unwrap_or("-"),
                        fault.message
                    )
                })
                .collect();
            return Ok(Ran {
                lines,
                passed: false,
                skipped: 0,
            });
        }
    };
    let mut lines = Vec::new();
    let mut passed = true;
    let mut skipped = 0;
    for kind in Kind::ALL.into_iter().filter(|kind| adapter.kinds.contains(kind)) {
        for case in suite::cases(kind) {
            let head = format!("{} {} {} {}", file, kind.name(), case.operation, case.name);
            if let Some(reason) = suite::skipped(&adapter, recordings, &case) {
                skipped += 1;
                lines.push(format!("skipped {}: {}", head, reason));
                continue;
            }
            match suite::run_case(&adapter, recordings, &case) {
                Ok(()) => lines.push(format!("ok {}", head)),
                Err(what) => {
                    passed = false;
                    lines.push(format!("FAILED {}: {}", head, what));
                }
            }
        }
    }
    // The `signed_in` of each tool, after the kinds, tool by tool in the order of the file.
    for tool in &adapter.tools {
        if let Some(what) = suite::sign_in_check(recordings, tool) {
            passed = false;
            lines.push(format!("FAILED {} {} sign_in check: {}", file, tool.name, what));
        }
        if tool.signed_in.is_none() {
            continue;
        }
        for (name, _) in suite::SIGNED_IN_CASES {
            let head = format!("{} {} {} {}", file, tool.name, suite::SIGNED_IN, name);
            match suite::run_signed_in_case(&adapter, recordings, tool, name) {
                Ok(()) => lines.push(format!("ok {}", head)),
                Err(what) => {
                    passed = false;
                    lines.push(format!("FAILED {}: {}", head, what));
                }
            }
        }
    }
    Ok(Ran { lines, passed, skipped })
}

/// Runs the command with `args`, the words after its name, in the folder `cwd`, and gives its exit status.
pub fn main(args: &[String], cwd: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let wrongly = |err: &mut dyn Write, reason: String| {
        let _ = writeln!(err, "conform: {}\n{}", reason, USAGE);
        2
    };
    let asked = match parse(args) {
        Ok(asked) => asked,
        Err(reason) => return wrongly(err, reason),
    };
    let of_package = asked.files.is_empty();
    let files = if of_package {
        adapters_of_checkout(cwd)
    } else {
        asked.files
    };
    if let Some(file) = files.iter().find(|file| !cwd.join(file).is_file()) {
        return wrongly(err, format!("{} is not a file", file));
    }
    let folder = match &asked.recordings {
        Some(folder) => {
            if !cwd.join(folder).is_dir() {
                return wrongly(err, format!("{} is not a folder", folder));
            }
            Some(cwd.join(folder))
        }
        // Where the checkout has no recordings yet, every case of a tool fails as not recorded.
        None => Some(cwd.join("conformance").join("recordings")).filter(|folder| folder.is_dir()),
    };
    let recordings = match folder {
        None => Recordings::default(),
        Some(folder) => match Recordings::load(&folder) {
            Ok(recordings) => recordings,
            Err(error) => return wrongly(err, format!("a recording is refused: {}", error)),
        },
    };
    let mut passed = true;
    let mut skipped = 0;
    for file in &files {
        let ran = match run_file(file, cwd, &recordings, of_package) {
            Ok(ran) => ran,
            Err(error) => return wrongly(err, format!("a recording is refused: {}", error)),
        };
        passed &= ran.passed;
        skipped += ran.skipped;
        for line in ran.lines {
            if writeln!(out, "{}", line).is_err() {
                return 2;
            }
        }
    }
    let count = format!("skipped {} case{}", skipped, if skipped == 1 { "" } else { "s" });
    if skipped > 0 && writeln!(out, "{}", count).is_err() {
        return 2;
    }
    if passed {
        0
    } else {
        1
    }
}

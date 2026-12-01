//! The command `conform [--recordings <folder>] [<adapter file>...]`.
//!
//! It runs the suite of each kind each file names, and prints one line to each case:
//! `ok <file> <kind> <operation> <case>`, or
//! `FAILED <file> <kind> <operation> <case>: <what it gave, and what wb expects>`.
//! A file not in its form gives one line to each fault, `load` in place of the case, and `-` in
//! place of a kind or an operation the fault is not about.
//! With no file, it takes every `adapters/*.yml` under `cwd`, and none is not a failure.
//! The recordings are those of `--recordings`, or of `conformance/recordings/` under `cwd`.
//! Exit 0 where every case passes, 1 where one fails, 2 where it is used wrongly.

use std::io::Write;
use std::path::Path;

/// Runs the command with `args`, the words after its name, in the folder `cwd`, and gives its exit status.
pub fn main(args: &[String], cwd: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let _ = (out, err);
    todo!("command::main {args:?} {}", cwd.display())
}

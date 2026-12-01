//! `conform <adapter file>...`: runs the suite of each kind each file names, one line to each case.

use std::io;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cwd = std::env::current_dir().unwrap_or_default();
    let status = conformance::command::main(&args, &cwd, &mut io::stdout(), &mut io::stderr());
    std::process::exit(status);
}

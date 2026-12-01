//! What the tests share: a folder of their own, the fixtures, and the command `conform`.

// Each test file uses a part of this module.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A folder of a test's own under the temporary folder, removed when it is dropped.
pub struct Folder {
    pub path: PathBuf,
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn folder(name: &str) -> Folder {
    let number = NEXT.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("conformance-{}-{}-{}", name, std::process::id(), number));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("the folder could not be made");
    Folder { path }
}

impl Folder {
    /// Writes `text` to `name` under the folder, making the folders between, and gives its path.
    pub fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the folder could not be made");
        }
        fs::write(&path, text).expect("the file could not be written");
        path
    }
}

/// The folder of the crate, `conformance/`.
pub fn crate_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder of the fixtures.
pub fn fixtures() -> PathBuf {
    crate_folder().join("fixtures")
}

/// The adapter fixture `name`, as a path.
pub fn adapter_fixture(name: &str) -> PathBuf {
    fixtures().join("adapters").join(name)
}

/// The text of the adapter that passes the three suites.
pub fn good_adapter() -> String {
    fs::read_to_string(adapter_fixture("good.yml")).expect("the good adapter could not be read")
}

/// The text of the recording of the tool `fixture`.
pub fn fixture_recording() -> String {
    fs::read_to_string(fixtures().join("recordings").join("fixture.yml")).expect("the recording could not be read")
}

/// `text` with `old`, which it holds once, changed to `new`.
pub fn with(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "the text holds {:?} not once", old);
    text.replacen(old, new, 1)
}

/// What `conform` did: its exit status, and its lines of standard output and of standard error.
pub struct Ran {
    pub status: i32,
    pub lines: Vec<String>,
    pub errors: String,
}

/// Runs `conform` with `args` in the folder `cwd`, with the environment of the test.
pub fn conform(cwd: &Path, args: &[&str]) -> Ran {
    conform_with(cwd, args, &[])
}

/// Runs `conform` with `args` in the folder `cwd`, with the variables `env` set as well.
pub fn conform_with(cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Ran {
    let mut command = Command::new(env!("CARGO_BIN_EXE_conform"));
    command.args(args).current_dir(cwd);
    for (name, value) in env {
        command.env(name, value);
    }
    let output = command.output().expect("conform could not be run");
    Ran {
        status: output.status.code().unwrap_or(-1),
        lines: String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
        errors: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Runs `conform` in the crate's folder on the adapter fixture `name`, with the fixtures' recordings.
pub fn conform_fixture(name: &str) -> Ran {
    let file = format!("fixtures/adapters/{}", name);
    conform(&crate_folder(), &["--recordings", "fixtures/recordings", &file])
}

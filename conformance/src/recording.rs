//! The recorded answers of a tool: one file to each tool, `<tool>.yml`, read with the loader.
//!
//! A file holds `calls`, each with the words that were run (`argv`), what was given on standard
//! input (`stdin`), the exit status (`exit`), the standard output (`stdout`) and the standard error
//! (`stderr`), and `values`: the adapter's values the tool was run with. The runner never starts the
//! tool: a call is answered from here, or not at all.

use std::path::Path;

use crate::yamlfile::LoadError;

/// One call of the tool, and what it answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub argv: Vec<String>,
    pub stdin: String,
    pub exit: i64,
    pub stdout: String,
    pub stderr: String,
}

/// The recorded answers of one tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// The tool, which is the file's name without `.yml`.
    pub tool: String,
    /// The values the tool was run with, each name with its value, in the order of the file.
    pub values: Vec<(String, String)>,
    pub calls: Vec<Call>,
}

impl Recording {
    /// The call run with exactly these words and this standard input, where it was recorded.
    pub fn answer(&self, argv: &[String], stdin: &str) -> Option<&Call> {
        todo!("Recording::answer {argv:?} {stdin}")
    }
}

/// Reads the recording at `path`.
pub fn load(path: &Path) -> Result<Recording, LoadError> {
    todo!("recording::load {}", path.display())
}

/// The recordings of a folder, each found by its tool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recordings {
    pub recordings: Vec<Recording>,
}

impl Recordings {
    /// Reads every `*.yml` of `folder`.
    pub fn load(folder: &Path) -> Result<Recordings, LoadError> {
        todo!("Recordings::load {}", folder.display())
    }

    /// The recording of `tool`, where the folder has one.
    pub fn of(&self, tool: &str) -> Option<&Recording> {
        todo!("Recordings::of {tool}")
    }
}

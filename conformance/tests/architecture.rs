//! The model of the architecture names the code as it is (fa1k3n/watchbill#575, #41).
//!
//! Each component of `docs/architecture/*.c4` names its files under `paths`.
//! Each file it names is there, no file is named twice, and each file of the code is named by one component.
//!
//! The code is: every `*.rs` under `conformance/src/`, every `adapters/*.yml`, `conformance/record-*.py`,
//! `packaging/*.sh` and `packaging/watchbill-adapters.spec`.
//! Tests, fixtures, recordings, `packaging/test/` and the workflows are not required, but a component may name them.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The root of the repository, the folder above `conformance/`.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The model without its `//` line comments and `/* … */` block comments. A quote opens a text, where `//` is text.
fn without_comments(model: &str) -> String {
    let mut out = String::new();
    let mut chars = model.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            out.push(c);
            if c == q {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
            out.push(c);
        } else if c == '/' && chars.peek() == Some(&'/') {
            while chars.peek().is_some_and(|n| *n != '\n') {
                chars.next();
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut last = ' ';
            for n in chars.by_ref() {
                if last == '*' && n == '/' {
                    break;
                }
                last = n;
            }
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// The files each component of a model names, from every `paths ['…', …]` outside a comment.
fn named_paths(model: &str) -> Vec<String> {
    let model = without_comments(model);
    let mut found = Vec::new();
    let mut rest = model.as_str();
    while let Some(at) = rest.find("paths [") {
        let after = &rest[at + "paths [".len()..];
        let end = after.find(']').unwrap_or(after.len());
        for part in after[..end].split(',') {
            let part = part.trim();
            if let Some(path) = part.strip_prefix('\'').and_then(|p| p.strip_suffix('\'')) {
                found.push(path.to_string());
            }
        }
        rest = &after[end..];
    }
    found
}

/// The text of every `docs/architecture/*.c4`, in the order of their names.
fn model_text(root: &Path) -> String {
    let folder = root.join("docs/architecture");
    let mut names: Vec<_> = fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("{}: {}", folder.display(), err))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "c4"))
        .collect();
    names.sort();
    assert!(!names.is_empty(), "{} holds no .c4 file", folder.display());
    let mut text = String::new();
    for name in names {
        text.push_str(&fs::read_to_string(&name).unwrap());
        text.push('\n');
    }
    text
}

/// The files of a folder, as paths from the root, that have the extension, and below it when `deep`.
fn files_in(root: &Path, folder: &str, deep: bool, wanted: &dyn Fn(&str) -> bool, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join(folder)) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let relative = format!("{}/{}", folder, name);
        if path.is_dir() {
            if deep {
                files_in(root, &relative, deep, wanted, out);
            }
        } else if wanted(&name) {
            out.push(relative);
        }
    }
}

/// Every file of the code of this repository, as a path from the root.
fn files_of_code(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    files_in(root, "conformance/src", true, &|n| n.ends_with(".rs"), &mut out);
    files_in(root, "adapters", false, &|n| n.ends_with(".yml"), &mut out);
    files_in(
        root,
        "conformance",
        false,
        &|n| n.starts_with("record-") && n.ends_with(".py"),
        &mut out,
    );
    files_in(
        root,
        "packaging",
        false,
        &|n| n.ends_with(".sh") || n == "watchbill-adapters.spec",
        &mut out,
    );
    out.sort();
    out
}

/// What is wrong between a model and the files: a file of the code no component names, a file named twice, a path
/// named that is not there, a path that is absolute or holds `..`.
fn faults(model: &str, files: &[String], exists: impl Fn(&str) -> bool) -> Vec<String> {
    let named = named_paths(model);
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for path in &named {
        *count.entry(path.as_str()).or_default() += 1;
    }
    let mut faults = Vec::new();
    for file in files {
        if !count.contains_key(file.as_str()) {
            faults.push(format!("{} belongs to no component", file));
        }
    }
    for (path, times) in &count {
        if *times > 1 {
            faults.push(format!("{} is named by {} components", path, times));
        }
        if path.starts_with('/') || path.split('/').any(|part| part == "..") {
            faults.push(format!("{} is not a path inside the repository", path));
        } else if !exists(path) {
            faults.push(format!("{} is named, and is not there", path));
        }
    }
    faults
}

#[test]
fn test_the_model_names_every_file_of_the_code_once_and_nothing_that_is_not_there() {
    let root = root();
    let faults = faults(&model_text(root), &files_of_code(root), |path| {
        root.join(path).is_file()
    });
    assert!(
        faults.is_empty(),
        "docs/architecture/ and the code differ:\n{}",
        faults.join("\n")
    );
}

#[test]
fn test_the_project_config_is_there_and_names_the_project_adapters() {
    let file = root().join("docs/architecture/likec4.config.json");
    let text = fs::read_to_string(&file).unwrap_or_else(|err| panic!("{}: {}", file.display(), err));
    assert!(
        text.contains("\"name\": \"adapters\""),
        "{} does not name the project adapters",
        file.display()
    );
}

#[test]
fn test_a_file_left_out_named_twice_or_gone_is_found() {
    let model = "a = component 'A' {\n  metadata {\n    paths ['adapters/a.yml', 'adapters/gone.yml']\n  }\n}\n\
                 b = component 'B' {\n  metadata {\n    paths ['adapters/a.yml']\n  }\n}\n";
    let files = ["adapters/a.yml".to_string(), "adapters/new.yml".to_string()];
    let found = faults(model, &files, |path| path != "adapters/gone.yml");
    assert_eq!(
        found,
        vec![
            "adapters/new.yml belongs to no component".to_string(),
            "adapters/a.yml is named by 2 components".to_string(),
            "adapters/gone.yml is named, and is not there".to_string(),
        ]
    );
}

#[test]
fn test_a_path_in_a_comment_is_not_named() {
    let model = "// old: paths ['adapters/old.yml']\n\
                 /* paths ['adapters/block.yml'] */\n\
                 a = component 'A' {\n  metadata {\n    paths ['adapters/a.yml'] // paths ['adapters/tail.yml']\n  }\n}\n\
                 /* a block\n   over lines, paths ['adapters/lines.yml']\n*/\n";
    assert_eq!(named_paths(model), vec!["adapters/a.yml".to_string()]);
}

#[test]
fn test_an_absolute_path_or_one_with_a_dotdot_is_a_fault() {
    let model = "a = component 'A' {\n  metadata {\n    paths ['/etc/hostname', 'adapters/../adapters/a.yml', '../x.yml']\n  }\n}\n";
    let files = [];
    let found = faults(model, &files, |_| true);
    assert_eq!(
        found,
        vec![
            "../x.yml is not a path inside the repository".to_string(),
            "/etc/hostname is not a path inside the repository".to_string(),
            "adapters/../adapters/a.yml is not a path inside the repository".to_string(),
        ]
    );
}

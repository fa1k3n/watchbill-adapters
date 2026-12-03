//! The command `conform`, run on the fixtures: one line to each case, `ok` or `FAILED` with the
//! file, the kind, the operation, the case, what it gave and what `wb` expects; exit 0, 1 or 2.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{conform, conform_fixture, conform_with, crate_folder, fixture_recording, good_adapter};
use conformance::interface::Kind;
use conformance::suite;

/// The lines `conform` prints for `file` where every case passes.
fn all_ok(file: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for kind in Kind::ALL {
        for case in suite::cases(kind) {
            lines.push(format!("ok {} {} {} {}", file, kind.name(), case.operation, case.name));
        }
    }
    // The cases of the tool's `signed_in`, after those of the kinds.
    lines.push(format!("ok {} fixture signed_in signed_in", file));
    lines.push(format!("ok {} fixture signed_in not_signed_in", file));
    lines.push(format!("ok {} fixture signed_in unreachable", file));
    lines
}

/// The lines that start with `prefix`.
fn starting<'a>(lines: &'a [String], prefix: &str) -> Vec<&'a String> {
    lines.iter().filter(|line| line.starts_with(prefix)).collect()
}

#[test]
fn test_conform_passes_the_good_adapter_on_the_three_suites() {
    let ran = conform_fixture("good.yml");
    assert_eq!(ran.lines, all_ok("fixtures/adapters/good.yml"), "{}", ran.errors);
    assert_eq!(ran.lines.len(), 56);
    assert_eq!(ran.status, 0, "{}", ran.errors);
}

#[test]
fn test_conform_names_each_operation_missing() {
    let ran = conform_fixture("missing-operation.yml");
    assert_eq!(ran.status, 1);
    let file = "fixtures/adapters/missing-operation.yml";
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    assert!(
        ran.lines[0].starts_with(&format!("FAILED {} change draft_change load: ", file)),
        "{:?}",
        ran.lines
    );
}

#[test]
fn test_conform_names_an_operation_of_a_kind_not_named() {
    let ran = conform_fixture("operation-of-kind-not-named.yml");
    assert_eq!(ran.status, 1);
    let file = "fixtures/adapters/operation-of-kind-not-named.yml";
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    assert!(
        ran.lines[0].starts_with(&format!("FAILED {} ci change_checks load: ", file)),
        "{:?}",
        ran.lines
    );
}

#[test]
fn test_conform_names_an_interface_not_read() {
    let ran = conform_fixture("interface-not-read.yml");
    assert_eq!(ran.status, 1);
    let file = "fixtures/adapters/interface-not-read.yml";
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    let line = &ran.lines[0];
    assert!(line.starts_with(&format!("FAILED {} - - load: ", file)), "{}", line);
    assert!(line.contains("2.0") && line.contains("1.0"), "{}", line);
}

#[test]
fn test_conform_names_a_word_not_in_the_shape() {
    let ran = conform_fixture("word-out-of-shape.yml");
    assert_eq!(ran.status, 1);
    let file = "fixtures/adapters/word-out-of-shape.yml";
    let green = format!("FAILED {} ci change_checks green: ", file);
    let failed = starting(&ran.lines, "FAILED");
    assert_eq!(failed.len(), 3, "{:?}", failed);
    assert!(failed[0].starts_with(&green), "{:?}", failed);
    assert!(failed[0].contains("\"passing\""), "{}", failed[0]);
    assert!(
        failed[1].starts_with(&format!("FAILED {} ci change_checks red: ", file)),
        "{:?}",
        failed
    );
    assert!(failed[1].contains("\"failing\""), "{}", failed[1]);
    assert!(failed[2].contains(" ci change_checks skipped: "), "{}", failed[2]);
    assert!(failed[2].contains("\"skipped\""), "{}", failed[2]);
    assert_eq!(starting(&ran.lines, "ok ").len(), 53);
}

#[test]
fn test_conform_names_a_wrong_error_word() {
    let ran = conform_fixture("wrong-error-word.yml");
    assert_eq!(ran.status, 1);
    let file = "fixtures/adapters/wrong-error-word.yml";
    let failed = starting(&ran.lines, "FAILED");
    assert_eq!(failed.len(), 7, "{:?}", failed);
    for line in &failed {
        assert!(line.contains(" not_found: "), "{}", line);
        assert!(line.contains("no_access"), "{}", line);
    }
    assert!(failed[0].starts_with(&format!("FAILED {} tracker issue_text not_found: ", file)));
    assert_eq!(starting(&ran.lines, "ok ").len(), 49);
}

#[test]
fn test_conform_names_a_command_the_recording_does_not_hold() {
    let ran = conform_fixture("command-not-recorded.yml");
    assert_eq!(ran.status, 1);
    let file = "fixtures/adapters/command-not-recorded.yml";
    let failed = starting(&ran.lines, "FAILED");
    assert_eq!(failed.len(), 7, "{:?}", failed);
    let good = format!("FAILED {} tracker issue_text good: ", file);
    assert!(failed[0].starts_with(&good), "{:?}", failed);
    assert!(
        failed[0].contains("fixture issue read 1 --project example/project --field text"),
        "{}",
        failed[0]
    );
    assert!(failed.iter().all(|line| line.contains(" tracker issue_text ")));
    assert_eq!(starting(&ran.lines, "ok ").len(), 49);
}

#[test]
fn test_conform_runs_every_file_and_fails_where_one_fails() {
    let ran = conform(
        &crate_folder(),
        &[
            "--recordings",
            "fixtures/recordings",
            "fixtures/adapters/good.yml",
            "fixtures/adapters/missing-operation.yml",
        ],
    );
    assert_eq!(ran.status, 1);
    assert_eq!(ran.lines.len(), 57, "{:?}", ran.lines);
    assert_eq!(ran.lines[..56], all_ok("fixtures/adapters/good.yml")[..]);
    assert!(ran.lines[56].starts_with("FAILED fixtures/adapters/missing-operation.yml change draft_change load: "));
}

/// A checkout with `adapters/` holding the good adapter as `fixture.yml`, and the recording of
/// its tool in `conformance/recordings/`.
fn checkout() -> common::Folder {
    let folder = common::folder("checkout");
    folder.write("adapters/fixture.yml", &good_adapter());
    folder.write("conformance/recordings/fixture.yml", &fixture_recording());
    folder
}

#[test]
fn test_conform_with_no_file_takes_every_adapter_of_the_checkout() {
    let folder = checkout();
    folder.write("adapters/README", "not an adapter\n");
    let ran = conform(&folder.path, &[]);
    assert_eq!(ran.lines, all_ok("adapters/fixture.yml"), "{}", ran.errors);
    assert_eq!(ran.status, 0);
}

#[test]
fn test_conform_with_no_adapter_in_the_checkout_is_not_a_failure() {
    let folder = common::folder("checkout");
    let ran = conform(&folder.path, &[]);
    assert_eq!((ran.status, ran.lines.len()), (0, 0), "{}", ran.errors);
    fs::create_dir_all(folder.path.join("adapters")).unwrap();
    let ran = conform(&folder.path, &[]);
    assert_eq!((ran.status, ran.lines.len()), (0, 0), "{}", ran.errors);
}

#[test]
fn test_two_recordings_with_different_inputs_both_pass() {
    for recordings in ["fixtures/recordings", "fixtures/other-recordings"] {
        let ran = conform(
            &crate_folder(),
            &["--recordings", recordings, "fixtures/adapters/good.yml"],
        );
        assert_eq!(
            ran.lines,
            all_ok("fixtures/adapters/good.yml"),
            "{}: {}",
            recordings,
            ran.errors
        );
        assert_eq!(ran.status, 0, "{}", recordings);
    }
}

#[test]
fn test_conform_refuses_a_name_with_a_slash_among_the_adapters_of_the_package() {
    let folder = checkout();
    folder.write(
        "adapters/fixture.yml",
        &common::with(&good_adapter(), "name: fixture", "name: myteam/fixture"),
    );
    let ran = conform(&folder.path, &[]);
    assert_eq!(ran.status, 1, "{}", ran.errors);
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    let line = &ran.lines[0];
    assert!(line.starts_with("FAILED adapters/fixture.yml - - load: "), "{}", line);
    assert!(line.contains("myteam/fixture") && line.contains('/'), "{}", line);
    // A file given by hand may have any name in its form.
    let ran = conform(&folder.path, &["adapters/fixture.yml"]);
    assert_eq!(ran.lines, all_ok("adapters/fixture.yml"), "{}", ran.errors);
    assert_eq!(ran.status, 0);
}

#[test]
fn test_conform_used_wrongly_exits_2() {
    let folder = checkout();
    for args in [
        vec!["--nonsense"],
        vec!["--recordings"],
        vec!["adapters/absent.yml"],
        vec!["--recordings", "absent", "adapters/fixture.yml"],
    ] {
        let ran = conform(&folder.path, &args);
        assert_eq!(ran.status, 2, "{:?}", args);
        assert!(ran.lines.is_empty(), "{:?}: {:?}", args, ran.lines);
        assert!(!ran.errors.is_empty(), "{:?}", args);
        assert!(!ran.errors.contains("panicked"), "{}", ran.errors);
    }
}

/// The folder of `program` on the path of the test.
fn find(program: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("there is no PATH");
    std::env::split_paths(&path)
        .map(|folder| folder.join(program))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("{} is not on the path", program))
}

fn executable(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn test_conform_starts_no_program_but_jq() {
    let folder = checkout();
    let bin = folder.path.join("bin");
    fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(find("jq"), bin.join("jq")).unwrap();
    let started = folder.path.join("started");
    // A tool named as the adapter's, and a shell, each of which leaves a mark when it is started.
    for name in ["fixture", "sh", "bash"] {
        executable(
            &bin.join(name),
            &format!("#!{}\necho {} >> {}\n", find("sh").display(), name, started.display()),
        );
    }
    let path = bin.display().to_string();
    let ran = conform_with(&folder.path, &[], &[("PATH", path.as_str())]);
    assert_eq!(ran.lines, all_ok("adapters/fixture.yml"), "{}", ran.errors);
    assert!(
        !started.exists(),
        "{}",
        fs::read_to_string(&started).unwrap_or_default()
    );
}

#[test]
fn test_the_runner_reaches_no_network_and_starts_only_jq() {
    let mut sources = Vec::new();
    for entry in fs::read_dir(crate_folder().join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ending| ending == "rs") {
            sources.push((path.clone(), fs::read_to_string(&path).unwrap()));
        }
    }
    let mut started = 0;
    for (path, text) in &sources {
        for word in ["std::net", "TcpStream", "UdpSocket", "ToSocketAddrs"] {
            assert!(!text.contains(word), "{} names {}", path.display(), word);
        }
        started += text.matches("Command::new(").count();
        assert_eq!(
            text.matches("Command::new(").count(),
            text.matches("Command::new(\"jq\")").count(),
            "{} starts a program that is not jq",
            path.display()
        );
    }
    assert_eq!(started, 1, "jq is started from one place");
}

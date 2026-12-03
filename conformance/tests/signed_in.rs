//! The three cases of `signed_in` that the suite has for each tool that has one, and the check that
//! each tool of an adapter that a recording records calls of has `sign_in`. Run through the command.
//!
//! A line of these cases names the tool where a line of a kind names the kind:
//! `ok <file> <tool> signed_in signed_in`, `ok <file> <tool> signed_in not_signed_in`, and
//! `ok <file> <tool> signed_in unreachable`.
//! They come after the cases of the kinds, tool by tool in the order of the table.
//! A failed check of `sign_in` is `FAILED <file> <tool> sign_in check: <what is wrong>`.
//! A call of a recording may carry `case:`, and then answers that case alone, as the same words are
//! run signed in, signed out and with a host that cannot be reached.

mod common;

use common::{conform, conform_fixture, crate_folder, fixture_recording, good_adapter, with, Folder};

const FILE: &str = "adapters/fixture.yml";
const SIGNED_IN: &str = "ok adapters/fixture.yml fixture signed_in signed_in";
const NOT_SIGNED_IN: &str = "ok adapters/fixture.yml fixture signed_in not_signed_in";
const UNREACHABLE: &str = "ok adapters/fixture.yml fixture signed_in unreachable";
const CALL_SIGNED_IN: &str = "  - argv: [fixture, auth, status, --project, example/project]
    case: signed_in
    stdin: \"\"
    exit: 0
";
const TOOLS: &str = "tools:
  fixture:
    sign_in: fixture login
    signed_in:
      run: [fixture, auth, status, --project, \"{project}\"]
      errors:
        - output: \"cannot connect\"
          word: unreachable
        - exit: 2
          word: not_signed_in
  jq: {}
";
const OWN_ERRORS: &str =
    "      errors:\n        - output: \"cannot connect\"\n          word: unreachable\n        - exit: 2\n          word: not_signed_in\n";
const UNREACHABLE_ENTRY: &str = "        - output: \"cannot connect\"\n          word: unreachable\n";

/// A folder with the adapter `adapter` and the recording `recording`, and `conform` run on it.
fn run(adapter: &str, recording: &str) -> (common::Ran, Folder) {
    let folder = common::folder("signed-in");
    folder.write(FILE, adapter);
    folder.write("recordings/fixture.yml", recording);
    let ran = conform(&folder.path, &["--recordings", "recordings", FILE]);
    (ran, folder)
}

fn failed(ran: &common::Ran) -> Vec<&String> {
    ran.lines.iter().filter(|line| line.starts_with("FAILED")).collect()
}

#[test]
fn test_the_three_cases_of_signed_in_come_after_those_of_the_kinds_and_pass() {
    let ran = conform_fixture("good.yml");
    assert_eq!(ran.status, 0, "{}", ran.errors);
    let n = ran.lines.len();
    assert_eq!(n, 56);
    assert_eq!(
        ran.lines[n - 3..],
        [
            "ok fixtures/adapters/good.yml fixture signed_in signed_in",
            "ok fixtures/adapters/good.yml fixture signed_in not_signed_in",
            "ok fixtures/adapters/good.yml fixture signed_in unreachable",
        ]
    );
}

#[test]
fn test_jq_has_no_cases_and_needs_no_recording() {
    let ran = conform_fixture("good.yml");
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert!(ran.lines.iter().all(|line| !line.contains(" jq ")), "{:?}", ran.lines);
}

#[test]
fn test_signed_in_expects_success_which_is_exit_status_0() {
    let recording = with(
        &fixture_recording(),
        CALL_SIGNED_IN,
        &CALL_SIGNED_IN.replace("exit: 0", "exit: 1"),
    );
    let (ran, _folder) = run(&good_adapter(), &recording);
    assert_eq!(ran.status, 1, "{}", ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} fixture signed_in signed_in: ", FILE)),
        "{}",
        failed[0]
    );
    assert!(ran.lines.contains(&NOT_SIGNED_IN.to_string()), "{:?}", ran.lines);
}

#[test]
fn test_a_good_status_is_success_whatever_the_tool_printed() {
    // No `result` turns the text into anything else.
    let recording = with(
        &fixture_recording(),
        "stdout: \"Signed in to fixture.example as someone.\\n\"",
        "stdout: \"not signed in\\n\"",
    );
    let (ran, _folder) = run(&good_adapter(), &recording);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert!(ran.lines.contains(&SIGNED_IN.to_string()), "{:?}", ran.lines);
}

#[test]
fn test_not_signed_in_expects_that_error_word() {
    let adapter = with(
        &good_adapter(),
        OWN_ERRORS,
        "      errors:\n        - exit: 2\n          word: unreachable\n",
    );
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 1, "{}", ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} fixture signed_in not_signed_in: ", FILE)),
        "{}",
        failed[0]
    );
    assert!(
        failed[0].contains("unreachable") && failed[0].contains("not_signed_in"),
        "{}",
        failed[0]
    );
    assert!(ran.lines.contains(&SIGNED_IN.to_string()), "{:?}", ran.lines);
}

#[test]
fn test_an_unreachable_host_read_as_signed_out_fails_its_case() {
    // The tool exits alike signed out and unreached: an exit status alone cannot tell the two apart.
    let adapter = with(&good_adapter(), UNREACHABLE_ENTRY, "");
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 1, "{:?} {}", ran.lines, ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} fixture signed_in unreachable: ", FILE)),
        "{}",
        failed[0]
    );
    assert!(
        failed[0].contains("not_signed_in") && failed[0].contains("wb expects the error word unreachable"),
        "{}",
        failed[0]
    );
    assert!(ran.lines.contains(&SIGNED_IN.to_string()), "{:?}", ran.lines);
    assert!(ran.lines.contains(&NOT_SIGNED_IN.to_string()), "{:?}", ran.lines);
}

#[test]
fn test_unreachable_does_not_pass_on_success() {
    let recording = with(
        &fixture_recording(),
        "    case: unreachable\n    stdin: \"\"\n    exit: 2\n",
        "    case: unreachable\n    stdin: \"\"\n    exit: 0\n",
    );
    let (ran, _folder) = run(&good_adapter(), &recording);
    assert_eq!(ran.status, 1, "{:?} {}", ran.lines, ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(failed[0].contains("signed_in unreachable: "), "{}", failed[0]);
    assert!(failed[0].contains("success"), "{}", failed[0]);
}

#[test]
fn test_the_tools_own_errors_are_tried_before_the_files() {
    // Exit 2 is mapped by the tool's own `errors` only: the file maps 4, and otherwise `refused`.
    let adapter = with(&good_adapter(), OWN_ERRORS, "");
    let (ran, _folder) = run(&adapter, &fixture_recording());
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(
        failed[0].contains("signed_in not_signed_in: ") && failed[0].contains("refused"),
        "{}",
        failed[0]
    );
    // The file's own entry for these words answers the unreachable case.
    assert!(ran.lines.contains(&UNREACHABLE.to_string()), "{:?}", ran.lines);
}

#[test]
fn test_a_case_of_signed_in_is_answered_by_the_call_recorded_for_it() {
    // The same words are recorded three times, once for each case, and the answers differ.
    let recording = fixture_recording();
    assert_eq!(
        recording
            .matches("argv: [fixture, auth, status, --project, example/project]")
            .count(),
        3
    );
    let ran = conform(
        &crate_folder(),
        &["--recordings", "fixtures/recordings", "fixtures/adapters/good.yml"],
    );
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
}

#[test]
fn test_a_recording_without_the_cases_of_signed_in_fails_all_three() {
    let recording = with(
        &fixture_recording(),
        "  signed_in:\n    signed_in: {}\n    not_signed_in: {}\n    unreachable: {}\n",
        "",
    );
    let (ran, _folder) = run(&good_adapter(), &recording);
    assert_eq!(ran.status, 1, "{}", ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 3, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} fixture signed_in signed_in: ", FILE)),
        "{}",
        failed[0]
    );
    assert!(
        failed[1].starts_with(&format!("FAILED {} fixture signed_in not_signed_in: ", FILE)),
        "{}",
        failed[1]
    );
    assert!(
        failed[2].starts_with(&format!("FAILED {} fixture signed_in unreachable: ", FILE)),
        "{}",
        failed[2]
    );
    assert!(failed[0].contains("names no input"), "{}", failed[0]);
}

#[test]
fn test_a_call_of_signed_in_that_is_not_recorded_fails_naming_it() {
    let recording = with(
        &fixture_recording(),
        CALL_SIGNED_IN,
        "  - argv: [fixture, auth, who]\n    case: signed_in\n    stdin: \"\"\n    exit: 0\n",
    );
    let (ran, _folder) = run(&good_adapter(), &recording);
    assert_eq!(ran.status, 1, "{}", ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(failed[0].contains("fixture signed_in signed_in: "), "{}", failed[0]);
    assert!(
        failed[0].contains("fixture auth status --project example/project"),
        "{}",
        failed[0]
    );
}

#[test]
fn test_a_tool_with_no_signed_in_has_no_cases_of_it() {
    let adapter = with(
        &good_adapter(),
        &format!(
            "    signed_in:\n      run: [fixture, auth, status, --project, \"{{project}}\"]\n{}",
            OWN_ERRORS
        ),
        "",
    );
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.len(), 53, "{:?}", ran.lines);
    assert!(
        ran.lines.iter().all(|line| !line.contains("signed_in signed_in")),
        "{:?}",
        ran.lines
    );
}

#[test]
fn test_a_tool_the_recording_has_calls_of_must_have_sign_in() {
    let adapter = with(&good_adapter(), TOOLS, "tools:\n  fixture: {}\n  jq: {}\n");
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 1, "{}", ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} fixture sign_in check: ", FILE)),
        "{}",
        failed[0]
    );
}

#[test]
fn test_a_tool_with_no_recorded_call_and_no_signed_in_needs_no_sign_in() {
    // `other` has no recording at all, and no operation starts with it.
    let adapter = with(&good_adapter(), "  jq: {}\n", "  other: {}\n  jq: {}\n");
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.len(), 56, "{:?}", ran.lines);
}

#[test]
fn test_a_tool_with_signed_in_and_no_recording_fails_its_cases() {
    let adapter = with(
        &good_adapter(),
        "  jq: {}\n",
        "  other:\n    sign_in: other login\n    signed_in:\n      run: [other, auth, status]\n  jq: {}\n",
    );
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 1, "{}", ran.errors);
    let failed = failed(&ran);
    assert_eq!(failed.len(), 3, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} other signed_in signed_in: ", FILE)),
        "{}",
        failed[0]
    );
    // The cases of each tool follow the order of the table.
    let mine = ran.lines.iter().position(|line| line == SIGNED_IN).unwrap();
    let other = ran.lines.iter().position(|line| line.contains(" other ")).unwrap();
    assert!(mine < other, "{:?}", ran.lines);
}

#[test]
fn test_the_old_list_of_tools_is_refused_through_conform_naming_its_line() {
    let adapter = with(&good_adapter(), TOOLS, "tools: [fixture, jq]\n");
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 1, "{}", ran.errors);
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    assert!(
        ran.lines[0].starts_with(&format!("FAILED {} - - load: ", FILE)),
        "{}",
        ran.lines[0]
    );
    assert!(ran.lines[0].contains("line 8"), "{}", ran.lines[0]);
}

#[test]
fn test_signed_in_without_sign_in_is_refused_through_conform() {
    let adapter = with(&good_adapter(), "    sign_in: fixture login\n", "");
    let (ran, _folder) = run(&adapter, &fixture_recording());
    assert_eq!(ran.status, 1, "{}", ran.errors);
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    assert!(
        ran.lines[0].starts_with(&format!("FAILED {} - - load: ", FILE)),
        "{}",
        ran.lines[0]
    );
}

#[test]
fn test_the_cases_of_signed_in_are_not_skipped_and_not_counted() {
    // `cannot:` holds error words of the operations of the kinds. These three are always run.
    let ran = conform(
        &crate_folder(),
        &[
            "--recordings",
            "fixtures/cannot-recordings",
            "fixtures/adapters/good.yml",
        ],
    );
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 14 cases"));
    for case in ["signed_in", "not_signed_in", "unreachable"] {
        let line = format!("ok fixtures/adapters/good.yml fixture signed_in {}", case);
        assert!(ran.lines.contains(&line), "{:?}", ran.lines);
    }
}

#[test]
fn test_the_adapters_of_the_package_pass_the_three_cases_of_signed_in() {
    let checkout = crate_folder().join("..");
    let ran = conform(&checkout, &[]);
    for (file, tool) in [("adapters/github.yml", "gh"), ("adapters/gitlab.yml", "glab")] {
        for case in ["signed_in", "not_signed_in", "unreachable"] {
            let line = format!("ok {} {} signed_in {}", file, tool, case);
            assert!(
                ran.lines.contains(&line),
                "no line {:?}: {:?} {}",
                line,
                failed(&ran),
                ran.errors
            );
        }
    }
    assert_eq!(ran.status, 0, "{:?} {}", failed(&ran), ran.errors);
}

// The words of a timeout, written here as test data. They are not recordings of the repository.
// Each is as YAML holds it between double quotes.

/// `conform` on the adapter `adapter` of the package, against its tool's recording with `stderr` in
/// the place of the standard error of the unreachable case of `signed_in`.
fn run_timed_out(adapter: &str, tool: &str, stderr: &str) -> common::Ran {
    let checkout = crate_folder().join("..");
    let read = |path: std::path::PathBuf| std::fs::read_to_string(&path).expect("the file could not be read");
    let file = format!("adapters/{}.yml", adapter);
    let recording = read(crate_folder().join(format!("recordings/{}.yml", tool)));
    let mark = "    case: unreachable\n";
    assert_eq!(recording.matches(mark).count(), 1);
    let call = recording.find(mark).unwrap();
    let start = call + recording[call..].find("    stderr: ").unwrap();
    let end = start + recording[start..].find('\n').unwrap();
    let made = format!("{}    stderr: \"{}\"{}", &recording[..start], stderr, &recording[end..]);
    let folder = common::folder("timeout");
    folder.write(&file, &read(checkout.join(&file)));
    folder.write(&format!("recordings/{}.yml", tool), &made);
    conform(&folder.path, &["--recordings", "recordings", &file])
}

fn assert_unreachable(adapter: &str, tool: &str, stderr: &str) {
    let ran = run_timed_out(adapter, tool, stderr);
    let line = format!("ok adapters/{}.yml {} signed_in unreachable", adapter, tool);
    assert!(
        ran.lines.contains(&line),
        "no line {:?}: {:?} {}",
        line,
        failed(&ran),
        ran.errors
    );
    assert_eq!(ran.status, 0, "{:?} {}", failed(&ran), ran.errors);
}

#[test]
fn test_gh_giving_up_on_a_silent_host_is_unreachable() {
    assert_unreachable(
        "github",
        "gh",
        r#"github.com\n  X Timeout trying to log in to github.com account example (/tmp/gh-config/hosts.yml)\n  - Active account: true\n  - Error: Get \"https://api.github.com/\": context deadline exceeded\n"#,
    );
}

#[test]
fn test_glab_running_out_of_time_on_a_silent_host_is_unreachable() {
    assert_unreachable(
        "gitlab",
        "glab",
        r#"gitlab.com\n  x gitlab.com: API call failed: context deadline exceeded\n"#,
    );
}

#[test]
fn test_glab_exceeding_the_clients_timeout_is_unreachable() {
    assert_unreachable(
        "gitlab",
        "glab",
        r#"gitlab.com\n  x gitlab.com: API call failed: Get \"https://gitlab.com/api/v4/user\": net/http: request canceled while waiting for connection (Client.Timeout exceeded while awaiting headers)\n"#,
    );
}

#[test]
fn test_glab_timing_out_in_the_tls_handshake_is_unreachable() {
    assert_unreachable(
        "gitlab",
        "glab",
        r#"gitlab.com\n  x gitlab.com: API call failed: Get \"https://gitlab.com/api/v4/user\": net/http: TLS handshake timeout\n"#,
    );
}

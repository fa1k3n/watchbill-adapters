//! A recording names the cases its tool cannot give, in `cannot:`. Those cases are skipped, not
//! failed, and `conform` says which, and how many. Run through the command, as the person runs it.

mod common;

use std::fs;

use common::{conform, crate_folder, fixture_recording, fixtures, good_adapter, with, Folder};
use conformance::interface::Kind;
use conformance::suite;

const FILE: &str = "adapters/good.yml";
const NO_ACCESS: &str = "The tool answers not found for a project the account cannot see.";
const LIMIT: &str = "The limit cannot be used up on purpose.";

fn cannot_recording() -> String {
    fs::read_to_string(fixtures().join("cannot-recordings").join("fixture.yml"))
        .expect("the recording could not be read")
}

/// A folder with the good adapter and the recording `text`, and what `conform` did on them.
fn run(text: &str) -> (common::Ran, Folder) {
    let folder = common::folder("cannot");
    folder.write(FILE, &good_adapter());
    folder.write("recordings/fixture.yml", text);
    let ran = conform(&folder.path, &["--recordings", "recordings", FILE]);
    (ran, folder)
}

/// The lines `conform` prints for the cases, where `no_access` and `rate_limited` are skipped.
fn expected_lines() -> Vec<String> {
    let mut lines = Vec::new();
    for kind in Kind::ALL {
        for case in suite::cases(kind) {
            let head = format!("{} {} {} {}", FILE, kind.name(), case.operation, case.name);
            lines.push(match case.name {
                "no_access" => format!("skipped {}: {}", head, NO_ACCESS),
                "rate_limited" => format!("skipped {}: {}", head, LIMIT),
                _ => format!("ok {}", head),
            });
        }
    }
    // The cases of the tool's `signed_in`, after those of the kinds.
    lines.push(format!("ok {} fixture signed_in signed_in", FILE));
    lines.push(format!("ok {} fixture signed_in not_signed_in", FILE));
    lines.push(format!("ok {} fixture signed_in unreachable", FILE));
    lines
}

/// The recording of the fixtures with `extra` lines added to the `cases:` of `issue_text`.
fn with_issue_text_cases(extra: &str) -> String {
    with(
        &cannot_recording(),
        "  issue_text:\n    good: {issue: \"1\", text: \"The text of issue 1.\"}\n",
        &format!(
            "  issue_text:\n    good: {{issue: \"1\", text: \"The text of issue 1.\"}}\n{}",
            extra
        ),
    )
}

/// The two reasons of one operation, as the fixture writes them.
fn reasons(operation: &str) -> String {
    format!(
        "  {}:\n    no_access: \"{}\"\n    rate_limited: \"{}\"\n",
        operation, NO_ACCESS, LIMIT
    )
}

/// Asserts that the recording was refused by `cannot:`, not by an unknown key, and that the
/// message names each of `named`.
fn refused(text: &str, named: &[&str]) -> String {
    let (ran, _folder) = run(text);
    assert_eq!(ran.status, 2, "{:?} {}", ran.lines, ran.errors);
    assert!(ran.errors.contains("fixture.yml"), "{}", ran.errors);
    assert!(
        !ran.errors.contains("the key `cannot` is not one of a recording"),
        "`cannot` is not read: {}",
        ran.errors
    );
    for name in named {
        assert!(
            ran.errors.contains(name),
            "the message lacks {:?}: {}",
            name,
            ran.errors
        );
    }
    ran.errors
}

#[test]
fn test_a_recording_with_cannot_passes_with_those_cases_skipped() {
    let (ran, _folder) = run(&cannot_recording());
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    let expected = expected_lines();
    assert_eq!(expected.len(), 56);
    // The count is the last line, so the cases come before it.
    assert_eq!(&ran.lines[..56], &expected[..], "{}", ran.errors);
    let skipped = ran.lines.iter().filter(|line| line.starts_with("skipped ")).count();
    assert_eq!(skipped, 14 + 1, "14 cases and the count: {:?}", ran.lines);
    assert!(
        ran.lines.iter().all(|line| !line.starts_with("FAILED")),
        "{:?}",
        ran.lines
    );
}

#[test]
fn test_the_skipped_line_names_file_kind_operation_case_and_reason() {
    let (ran, _folder) = run(&cannot_recording());
    let line = format!("skipped {} tracker issue_text no_access: {}", FILE, NO_ACCESS);
    assert!(ran.lines.contains(&line), "{:?} {}", ran.lines, ran.errors);
    let line = format!("skipped {} ci change_checks rate_limited: {}", FILE, LIMIT);
    assert!(ran.lines.contains(&line), "{:?} {}", ran.lines, ran.errors);
}

#[test]
fn test_conform_ends_with_the_count_of_the_cases_it_skipped() {
    let (ran, _folder) = run(&cannot_recording());
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 14 cases"));
    assert_eq!(ran.lines.len(), 56 + 1, "{:?}", ran.lines);
}

#[test]
fn test_the_count_of_one_case_is_skipped_1_case() {
    // The full recording of the fixtures, with one case moved from `cases:` to `cannot:`.
    let text = fixture_recording();
    let line = "    rate_limited: {issue: \"6\"}\n";
    assert!(text.contains(line));
    let text = text.replacen(line, "", 1);
    // The call that the case would have used is left out too, as a recording made without it has none.
    let call = "  - argv: [fixture, issue, show, \"6\", --project, example/project, --field, text]
    stdin: \"\"
    exit: 1
    stdout: \"\"
    stderr: \"fixture: too many requests; try again later\\n\"
";
    let text = with(&text, call, "");
    let text = with(
        &text,
        "\ncalls:\n",
        "\ncannot:\n  issue_text:\n    rate_limited: \"The limit cannot be used up on purpose.\"\n\ncalls:\n",
    );
    let (ran, _folder) = run(&text);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 1 case"));
    assert_eq!(ran.lines.len(), 56 + 1, "{:?}", ran.lines);
}

#[test]
fn test_a_run_that_skips_nothing_prints_no_count() {
    let ran = conform(
        &crate_folder(),
        &["--recordings", "fixtures/recordings", "fixtures/adapters/good.yml"],
    );
    assert_eq!(ran.status, 0, "{}", ran.errors);
    assert_eq!(ran.lines.len(), 56, "{:?}", ran.lines);
    assert!(ran.lines.iter().all(|line| line.starts_with("ok ")), "{:?}", ran.lines);
}

#[test]
fn test_a_case_neither_recorded_nor_listed_still_fails() {
    // `rate_limited` of `issue_text` is no longer listed, and is not in `cases:` either.
    let text = with(
        &cannot_recording(),
        &reasons("issue_text"),
        &format!("  issue_text:\n    no_access: \"{}\"\n", NO_ACCESS),
    );
    let (ran, _folder) = run(&text);
    assert_eq!(ran.status, 1, "{:?} {}", ran.lines, ran.errors);
    let failed: Vec<&String> = ran.lines.iter().filter(|line| line.starts_with("FAILED")).collect();
    assert_eq!(failed.len(), 1, "{:?}", failed);
    assert!(
        failed[0].starts_with(&format!("FAILED {} tracker issue_text rate_limited: ", FILE)),
        "{}",
        failed[0]
    );
    assert!(failed[0].contains("cases"), "{}", failed[0]);
    assert!(ran
        .lines
        .iter()
        .any(|line| line.starts_with("skipped ") && line.contains("issue_text no_access")));
}

#[test]
fn test_a_case_in_cannot_and_in_cases_is_refused() {
    refused(
        &with_issue_text_cases("    no_access: {issue: \"3\"}\n"),
        &["issue_text", "no_access", "cannot", "cases"],
    );
}

/// Asserts that the recording is not refused, and that the cases of `cannot:` are skipped.
fn skipped_not_refused(text: &str) {
    let (ran, _folder) = run(text);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines[..56], expected_lines()[..], "{}", ran.errors);
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 14 cases"));
}

/// `text` with `from` replaced by `to` in the part of it that starts at `start` and ends at `end`.
fn within(text: &str, start: &str, end: &str, from: &str, to: &str) -> String {
    let at = text.find(start).expect("no start");
    let to_end = at + text[at..].find(end).expect("no end");
    let part = text[at..to_end].replace(from, to);
    format!("{}{}{}", &text[..at], part, &text[to_end..])
}

// No sound check can be made that a call is recorded for a case of `cannot:` (a case there has no
// input), so none is made. Each recording below is good, and is not refused. The first two were
// green before the check was taken out, as the check did not see them, and stay as the guard.
#[test]
fn test_a_call_against_another_project_is_not_refused() {
    let call = "  - argv: [fixture, issue, show, \"3\", --project, example/private, --field, text]
    stdin: \"\"
    exit: 1
    stdout: \"\"
    stderr: \"fixture: permission denied for example/private\\n\"
";
    skipped_not_refused(&with(&cannot_recording(), "calls:\n", &format!("calls:\n{}", call)));
}

#[test]
fn test_a_call_with_the_placeholder_inside_a_word_is_not_refused() {
    let mut text = cannot_recording();
    for number in ["1", "2", "4", "5", "7"] {
        let old = format!(
            "[fixture, issue, show, \"{}\", --project, example/project, --field, text]",
            number
        );
        let new = format!(
            "[fixture, issue, show, \"n={}\", --project, example/project, --field, text]",
            number
        );
        text = with(&text, &old, &new);
    }
    text = with(
        &text,
        "calls:\n",
        "calls:\n  - argv: [fixture, issue, show, \"n=3\", --project, example/project, --field, text]
    stdin: \"\"
    exit: 1
    stdout: \"\"
    stderr: \"fixture: permission denied\\n\"
",
    );
    let adapter = with(
        &good_adapter(),
        "[fixture, issue, show, \"{issue}\", --project, \"{project}\", --field, text]",
        "[fixture, issue, show, \"n={issue}\", --project, \"{project}\", --field, text]",
    );
    let folder = common::folder("cannot");
    folder.write(FILE, &adapter);
    folder.write("recordings/fixture.yml", &text);
    let ran = conform(&folder.path, &["--recordings", "recordings", FILE]);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 14 cases"));
}

#[test]
fn test_a_list_without_the_placeholder_beside_a_cannot_case_is_not_refused() {
    let adapter = with(
        &good_adapter(),
        "      - [fixture, issue, comments, \"{issue}\", --project, \"{project}\"]\n",
        "      - [fixture, issue, comments, \"{issue}\", --project, \"{project}\"]\n      - [fixture, whoami]\n",
    );
    let text = with(
        &cannot_recording(),
        "  - argv: [fixture, issue, comments, \"1\", --project, example/project]
    stdin: \"\"
    exit: 0
    stdout: \"No comments.\\n\"
    stderr: \"\"
",
        "  - argv: [fixture, issue, comments, \"1\", --project, example/project]
    stdin: \"\"
    exit: 0
    stdout: \"No comments.\\n\"
    stderr: \"\"
  - argv: [fixture, whoami]
    stdin: \"\"
    exit: 0
    stdout: \"someone\\n\"
    stderr: \"\"
",
    );
    let folder = common::folder("cannot");
    folder.write(FILE, &adapter);
    folder.write("recordings/fixture.yml", &text);
    let ran = conform(&folder.path, &["--recordings", "recordings", FILE]);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 14 cases"));
}

#[test]
fn test_two_operations_with_the_same_words_are_not_refused() {
    // `change_address` starts the same words as `issue_address`, on the numbers 11, 12, 14, 15, 17.
    let adapter = with(
        &good_adapter(),
        "run: [fixture, change, show, \"{change}\", --project, \"{project}\"]",
        "run: [fixture, issue, show, \"{change}\", --project, \"{project}\"]",
    );
    let mut text = cannot_recording();
    for number in ["1", "2", "4", "5", "7"] {
        let old = format!("[fixture, change, show, \"{}\", --project, example/project]", number);
        let new = format!("[fixture, issue, show, \"1{}\", --project, example/project]", number);
        text = with(&text, &old, &new);
        text = within(
            &text,
            "  change_address:\n",
            "  change_of_branch:\n",
            &format!("{{change: \"{}\"}}", number),
            &format!("{{change: \"1{}\"}}", number),
        );
    }
    let folder = common::folder("cannot");
    folder.write(FILE, &adapter);
    folder.write("recordings/fixture.yml", &text);
    let ran = conform(&folder.path, &["--recordings", "recordings", FILE]);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines.last().map(String::as_str), Some("skipped 14 cases"));
}

#[test]
fn test_a_reason_with_a_control_character_is_refused() {
    for bad in [
        "line one\\nok adapters/t.yml tracker issue_text forged",
        "a\\tb",
        "a\\rb",
        "a\\x07b",
    ] {
        let text = with(
            &cannot_recording(),
            &reasons("issue_text"),
            &format!(
                "  issue_text:\n    no_access: \"{}\"\n    rate_limited: \"{}\"\n",
                bad, LIMIT
            ),
        );
        refused(&text, &["issue_text", "no_access", "reason"]);
    }
}

#[test]
fn test_an_operation_the_suites_do_not_have_is_refused() {
    let text = with(
        &cannot_recording(),
        &reasons("issue_text"),
        &format!("  issue_texts:\n    no_access: \"x\"\n{}", reasons("issue_text")),
    );
    refused(&text, &["issue_texts", "cannot"]);
}

#[test]
fn test_a_case_the_suites_do_not_have_is_refused() {
    let text = with(
        &cannot_recording(),
        &reasons("issue_text"),
        &format!("{}    forbidden: \"x\"\n", reasons("issue_text")),
    );
    refused(&text, &["issue_text", "forbidden", "cannot"]);
}

#[test]
fn test_a_case_that_is_not_an_error_word_is_refused() {
    // Each is added to `cannot:`, and taken out of `cases:` so the refusal is about the word alone.
    let others: [(&str, &str, &str); 7] = [
        (
            "issue_text",
            "good",
            "    good: {issue: \"1\", text: \"The text of issue 1.\"}\n",
        ),
        (
            "change_of_branch",
            "one",
            "    one: {branch: with-change, number: \"1\"}\n",
        ),
        ("change_of_branch", "none", "    none: {branch: without-change}\n"),
        ("change_checks", "green", "    green: {change: \"1\"}\n"),
        ("change_checks", "red", "    red: {change: \"8\"}\n"),
        ("change_checks", "pending", "    pending: {change: \"9\"}\n"),
        ("change_checks", "skipped", "    skipped: {change: \"10\"}\n"),
    ];
    for (operation, name, line) in others {
        let text = with(&cannot_recording(), line, "");
        let text = with(
            &text,
            &reasons(operation),
            &format!(
                "  {}:\n    {}: \"x\"\n    no_access: \"{}\"\n    rate_limited: \"{}\"\n",
                operation, name, NO_ACCESS, LIMIT
            ),
        );
        refused(&text, &[operation, name, "error word"]);
    }
}

#[test]
fn test_an_empty_reason_is_refused() {
    let text = with(
        &cannot_recording(),
        &reasons("issue_text"),
        &format!("  issue_text:\n    no_access: \"\"\n    rate_limited: \"{}\"\n", LIMIT),
    );
    refused(&text, &["issue_text", "no_access", "reason"]);
}

#[test]
fn test_a_reason_that_is_not_a_text_is_refused() {
    for bad in ["[too, many]", "{a: b}"] {
        let text = with(
            &cannot_recording(),
            &reasons("issue_text"),
            &format!(
                "  issue_text:\n    no_access: {}\n    rate_limited: \"{}\"\n",
                bad, LIMIT
            ),
        );
        let message = refused(&text, &["issue_text", "no_access", "reason"]);
        assert_eq!(
            message.matches("line ").count(),
            1,
            "the line is named once: {}",
            message
        );
    }
}

#[test]
fn test_a_recording_of_a_tool_that_starts_no_operation_may_leave_cases_out() {
    let (_, folder) = run(&cannot_recording());
    folder.write(
        "recordings/other.yml",
        "calls:\n  - argv: [other, show]\n    stdin: \"\"\n    exit: 0\n    stdout: \"x\\n\"\n    stderr: \"\"\n",
    );
    let ran = conform(&folder.path, &["--recordings", "recordings", FILE]);
    assert_eq!(ran.status, 0, "{:?} {}", ran.lines, ran.errors);
    assert_eq!(ran.lines[..56], expected_lines()[..], "{}", ran.errors);
}

#[test]
fn test_the_full_recording_of_the_fixtures_is_kept_without_cannot() {
    assert!(!fixture_recording().contains("cannot:"));
}

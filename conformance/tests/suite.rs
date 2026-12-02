//! The suites: the cases of each kind, the same for every adapter, and what makes a case pass.
//! The input of each case, and the answer only the tool knows, are named by the recording of the tool.

mod common;

use common::{fixture_recording, fixtures, good_adapter, with};
use conformance::adapter::{self, Adapter};
use conformance::interface::{ErrorWord, Kind};
use conformance::recording::Recordings;
use conformance::suite::{self, Case, Expect};

const DESCRIPTION: &str = "The description of the new change.\n";

/// The error words, each with the input the fixture's recording names for its case: issues and
/// changes 2 to 7, and a branch named after the word.
const ERRORS: [(ErrorWord, &str, &str); 6] = [
    (ErrorWord::NotFound, "2", "not-found"),
    (ErrorWord::NoAccess, "3", "no-access"),
    (ErrorWord::NotSignedIn, "4", "not-signed-in"),
    (ErrorWord::Unreachable, "5", "unreachable"),
    (ErrorWord::RateLimited, "6", "rate-limited"),
    (ErrorWord::Refused, "7", "refused"),
];

fn case(kind: Kind, operation: &'static str, name: &'static str, expect: Expect) -> Case {
    let stdin = if operation == "draft_change" { DESCRIPTION } else { "" };
    Case {
        kind,
        operation,
        name,
        stdin,
        expect,
    }
}

/// The good cases of an operation, then one for each error word.
fn cases_of(kind: Kind, operation: &'static str, good: Vec<Case>) -> Vec<Case> {
    let mut all = good;
    for (word, _, _) in ERRORS {
        all.push(case(kind, operation, word.word(), Expect::Error(word)));
    }
    all
}

fn expected(kind: Kind) -> Vec<Case> {
    match kind {
        Kind::Tracker => [
            cases_of(
                kind,
                "issue_text",
                vec![case(kind, "issue_text", "good", Expect::Recorded)],
            ),
            cases_of(
                kind,
                "issue_address",
                vec![case(kind, "issue_address", "good", Expect::Shape)],
            ),
        ]
        .concat(),
        Kind::Change => [
            cases_of(
                kind,
                "change_text",
                vec![case(kind, "change_text", "good", Expect::Recorded)],
            ),
            cases_of(
                kind,
                "change_address",
                vec![case(kind, "change_address", "good", Expect::Shape)],
            ),
            cases_of(
                kind,
                "change_of_branch",
                vec![
                    case(kind, "change_of_branch", "one", Expect::Recorded),
                    case(kind, "change_of_branch", "none", Expect::Word("")),
                ],
            ),
            cases_of(
                kind,
                "draft_change",
                vec![case(kind, "draft_change", "good", Expect::Shape)],
            ),
        ]
        .concat(),
        Kind::Ci => cases_of(
            kind,
            "change_checks",
            vec![
                case(kind, "change_checks", "green", Expect::Word("green")),
                case(kind, "change_checks", "red", Expect::Word("red")),
                case(kind, "change_checks", "pending", Expect::Word("pending")),
                case(kind, "change_checks", "skipped", Expect::Word("green")),
            ],
        ),
    }
}

/// The input the fixture's recording names for each case, and the answer it names where it names one.
fn fixture_input(operation: &str, name: &str) -> (&'static str, Option<&'static str>) {
    let branch = conformance::interface::gives(operation)[0] == "branch";
    if let Some((_, number, branch_name)) = ERRORS.iter().find(|(word, _, _)| word.word() == name) {
        return (if branch { branch_name } else { number }, None);
    }
    match (operation, name) {
        ("issue_text", "good") => ("1", Some("The text of issue 1.")),
        ("change_text", "good") => ("1", Some("The text of change 1.")),
        ("issue_address" | "change_address", "good") => ("1", None),
        ("change_of_branch", "one") => ("with-change", Some("1")),
        ("change_of_branch", "none") => ("without-change", None),
        ("draft_change", "good") => ("new-change", None),
        ("change_checks", "green") => ("1", None),
        ("change_checks", "red") => ("8", None),
        ("change_checks", "pending") => ("9", None),
        ("change_checks", "skipped") => ("10", None),
        _ => panic!("no input for {} {}", operation, name),
    }
}

fn load(adapter_text: &str, recording_text: &str) -> (Adapter, Recordings, common::Folder) {
    let folder = common::folder("suite");
    let path = folder.write("adapter.yml", adapter_text);
    folder.write("recordings/fixture.yml", recording_text);
    let adapter = adapter::load(&path).unwrap_or_else(|refusal| panic!("{}", refusal));
    let recordings = Recordings::load(&folder.path.join("recordings")).unwrap();
    (adapter, recordings, folder)
}

/// The case `name` of `operation`.
fn the_case(kind: Kind, operation: &str, name: &str) -> Case {
    suite::cases(kind)
        .into_iter()
        .find(|case| case.operation == operation && case.name == name)
        .unwrap_or_else(|| panic!("no case {} {}", operation, name))
}

#[test]
fn test_the_cases_of_each_kind_are_those_the_recordings_are_made_for() {
    for kind in Kind::ALL {
        assert_eq!(suite::cases(kind), expected(kind), "{:?}", kind);
    }
    // The inputs the suite fixed before are now the fixture's recording's.
    let recordings = Recordings::load(&fixtures().join("recordings")).unwrap();
    let recording = recordings.of("fixture").unwrap();
    for kind in Kind::ALL {
        for case in suite::cases(kind) {
            let input = recording
                .input(case.operation, case.name)
                .unwrap_or_else(|| panic!("no input for {} {}", case.operation, case.name));
            let (value, answer) = fixture_input(case.operation, case.name);
            assert_eq!(input.value, value, "{} {}", case.operation, case.name);
            assert_eq!(input.answer.as_deref(), answer, "{} {}", case.operation, case.name);
            assert!(input.values.is_empty(), "{} {}", case.operation, case.name);
        }
    }
}

#[test]
fn test_each_operation_of_a_kind_has_a_good_case_and_a_case_for_each_error_word() {
    for kind in Kind::ALL {
        let cases = suite::cases(kind);
        for operation in kind.operations() {
            let of: Vec<&Case> = cases.iter().filter(|case| case.operation == *operation).collect();
            assert!(
                of.iter().any(|case| !matches!(case.expect, Expect::Error(_))),
                "{}",
                operation
            );
            for word in ErrorWord::ALL {
                assert!(
                    of.iter().any(|case| case.expect == Expect::Error(word)),
                    "{} {:?}",
                    operation,
                    word
                );
            }
        }
        assert!(cases.iter().all(|case| case.kind == kind));
    }
}

#[test]
fn test_the_three_suites_have_fifty_three_cases() {
    let all: usize = Kind::ALL.iter().map(|kind| suite::cases(*kind).len()).sum();
    assert_eq!(all, 53);
}

#[test]
fn test_every_case_of_the_good_adapter_passes() {
    let (adapter, recordings, _folder) = load(&good_adapter(), &fixture_recording());
    for kind in Kind::ALL {
        for case in suite::cases(kind) {
            assert_eq!(
                suite::run_case(&adapter, &recordings, &case),
                Ok(()),
                "{} {}",
                case.operation,
                case.name
            );
        }
    }
}

#[test]
fn test_a_text_that_is_not_the_word_wb_expects_fails_saying_both() {
    let recording = with(
        &fixture_recording(),
        "\"The text of issue 1.\\n\"",
        "\"Another text.\\n\"",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Tracker, "issue_text", "good")).unwrap_err();
    assert!(what.contains("Another text."), "{}", what);
    assert!(what.contains("The text of issue 1."), "{}", what);
}

#[test]
fn test_an_answer_out_of_shape_fails_saying_what_it_gave_and_the_shape() {
    let text = with(
        &good_adapter(),
        "elif all(. == \"passing\" or . == \"skipped\") then \"green\"",
        "elif all(. == \"passing\" or . == \"skipped\") then \"passing\"",
    );
    let (adapter, recordings, _folder) = load(&text, &fixture_recording());
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Ci, "change_checks", "green")).unwrap_err();
    assert!(what.contains("\"passing\""), "{}", what);
    assert!(
        what.contains("green") && what.contains("red") && what.contains("pending"),
        "{}",
        what
    );
}

#[test]
fn test_an_answer_for_a_person_out_of_shape_fails() {
    let recording = with(&fixture_recording(), "\"No comments.\\n\"", "\"\"").replace(
        "\"Issue 1 of example/project: The first issue\\nopen\\n\\nThe text of issue 1.\\n\"",
        "\"\"",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    assert!(suite::run_case(&adapter, &recordings, &the_case(Kind::Tracker, "issue_address", "good")).is_err());
}

#[test]
fn test_a_wrong_error_word_fails_saying_both() {
    let text = with(
        &good_adapter(),
        "output: \"no such\"\n    word: not_found",
        "output: \"no such\"\n    word: no_access",
    );
    let (adapter, recordings, _folder) = load(&text, &fixture_recording());
    let what = suite::run_case(
        &adapter,
        &recordings,
        &the_case(Kind::Tracker, "issue_text", "not_found"),
    )
    .unwrap_err();
    assert!(what.contains("no_access") && what.contains("not_found"), "{}", what);
}

#[test]
fn test_an_answer_where_an_error_word_is_expected_fails() {
    let text = with(&good_adapter(), "        word: pending", "        word: refused");
    let (adapter, recordings, _folder) = load(&text, &fixture_recording());
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Ci, "change_checks", "pending")).unwrap_err();
    assert!(what.contains("refused") && what.contains("pending"), "{}", what);
    let recording = with(
        &fixture_recording(),
        "--format, json]\n    stdin: \"\"\n    exit: 1\n    stdout: \"\"\n    stderr: \"fixture: no such change 2\\n\"",
        "--format, json]\n    stdin: \"\"\n    exit: 0\n    stdout: \"[]\\n\"\n    stderr: \"\"",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Ci, "change_checks", "not_found")).unwrap_err();
    assert!(what.contains("pending") && what.contains("not_found"), "{}", what);
}

#[test]
fn test_a_case_the_recording_has_no_answer_for_fails_and_is_not_skipped() {
    let recording = with(
        &fixture_recording(),
        "  - argv: [fixture, checks, \"9\", --project, example/project, --format, json]",
        "  - argv: [fixture, checks, \"90\", --project, example/project, --format, json]",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Ci, "change_checks", "pending")).unwrap_err();
    assert!(
        what.contains("fixture checks 9 --project example/project --format json"),
        "{}",
        what
    );
}

#[test]
fn test_a_result_jq_refuses_fails_the_case() {
    let text = with(&good_adapter(), "result: \".[].number\"", "result: \".[\"");
    let (adapter, recordings, _folder) = load(&text, &fixture_recording());
    assert!(suite::run_case(
        &adapter,
        &recordings,
        &the_case(Kind::Change, "change_of_branch", "one")
    )
    .is_err());
}

#[test]
fn test_a_line_of_what_a_case_gave_is_one_line() {
    let recording = with(
        &fixture_recording(),
        "\"The text of issue 1.\\n\"",
        "\"Two\\nlines.\\n\"",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Tracker, "issue_text", "good")).unwrap_err();
    assert_eq!(what.lines().count(), 1, "{}", what);
}

// The inputs of the cases are the recording's (#3, finding 1 of the review).

/// The text of the recording of `fixture` made with other inputs.
fn other_recording() -> String {
    std::fs::read_to_string(fixtures().join("other-recordings").join("fixture.yml")).unwrap()
}

#[test]
fn test_every_case_passes_on_a_recording_with_other_inputs() {
    let (adapter, recordings, _folder) = load(&good_adapter(), &other_recording());
    for kind in Kind::ALL {
        for case in suite::cases(kind) {
            assert_eq!(
                suite::run_case(&adapter, &recordings, &case),
                Ok(()),
                "{} {}",
                case.operation,
                case.name
            );
        }
    }
}

#[test]
fn test_the_answer_wb_expects_where_only_the_tool_knows_it_is_the_recordings() {
    let recording = with(
        &fixture_recording(),
        "good: {issue: \"1\", text: \"The text of issue 1.\"}",
        "good: {issue: \"1\", text: \"Another text.\"}",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(&adapter, &recordings, &the_case(Kind::Tracker, "issue_text", "good")).unwrap_err();
    assert!(
        what.contains("\"The text of issue 1.\"") && what.contains("\"Another text.\""),
        "{}",
        what
    );
    let recording = with(
        &fixture_recording(),
        "one: {branch: with-change, number: \"1\"}",
        "one: {branch: with-change, number: \"2\"}",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(
        &adapter,
        &recordings,
        &the_case(Kind::Change, "change_of_branch", "one"),
    )
    .unwrap_err();
    assert!(what.contains("\"1\"") && what.contains("\"2\""), "{}", what);
}

#[test]
fn test_a_case_the_recording_names_no_input_for_fails_naming_it() {
    let recording = with(
        &fixture_recording(),
        "    good: {issue: \"1\", text: \"The text of issue 1.\"}\n    not_found: {issue: \"2\"}\n",
        "    good: {issue: \"1\", text: \"The text of issue 1.\"}\n",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let what = suite::run_case(
        &adapter,
        &recordings,
        &the_case(Kind::Tracker, "issue_text", "not_found"),
    )
    .unwrap_err();
    assert!(
        what.contains("issue_text") && what.contains("not_found") && what.contains("cases"),
        "{}",
        what
    );
    assert_eq!(what.lines().count(), 1, "{}", what);
    let good = the_case(Kind::Tracker, "issue_text", "good");
    assert_eq!(suite::run_case(&adapter, &recordings, &good), Ok(()));
}

#[test]
fn test_a_case_runs_with_the_values_of_its_own() {
    let recording = with(
        &other_recording(),
        "    no_access: {issue: \"12\", values: {project: example/private}}\n    not_signed_in: {issue: \"13\"}\n    unreachable: {issue: \"14\"}\n    rate_limited: {issue: \"15\"}\n    refused: {issue: \"16\"}\n  issue_address:",
        "    no_access: {issue: \"12\"}\n    not_signed_in: {issue: \"13\"}\n    unreachable: {issue: \"14\"}\n    rate_limited: {issue: \"15\"}\n    refused: {issue: \"16\"}\n  issue_address:",
    );
    let (adapter, recordings, _folder) = load(&good_adapter(), &recording);
    let case = the_case(Kind::Tracker, "issue_text", "no_access");
    // Without its own values, issue 12 of the recording's project is read, which is no case of no_access.
    let what = suite::run_case(&adapter, &recordings, &case).unwrap_err();
    assert!(what.contains("no_access"), "{}", what);
    let (adapter, recordings, _folder) = load(&good_adapter(), &other_recording());
    assert_eq!(suite::run_case(&adapter, &recordings, &case), Ok(()));
}

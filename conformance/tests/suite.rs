//! The suites: the cases of each kind, the same for every adapter, and what makes a case pass.

mod common;

use common::{fixture_recording, good_adapter, with};
use conformance::adapter::{self, Adapter};
use conformance::interface::{ErrorWord, Kind};
use conformance::recording::Recordings;
use conformance::suite::{self, Case, Expect};

const DESCRIPTION: &str = "The description of the new change.\n";

/// The error words, each with the input of its case: issues and changes 2 to 7, and a branch named
/// after the word.
const ERRORS: [(ErrorWord, &str, &str); 6] = [
    (ErrorWord::NotFound, "2", "not-found"),
    (ErrorWord::NoAccess, "3", "no-access"),
    (ErrorWord::NotSignedIn, "4", "not-signed-in"),
    (ErrorWord::Unreachable, "5", "unreachable"),
    (ErrorWord::RateLimited, "6", "rate-limited"),
    (ErrorWord::Refused, "7", "refused"),
];

fn case(
    kind: Kind,
    operation: &'static str,
    name: &'static str,
    given: (&'static str, &'static str),
    expect: Expect,
) -> Case {
    let stdin = if operation == "draft_change" { DESCRIPTION } else { "" };
    Case {
        kind,
        operation,
        name,
        given: vec![given],
        stdin,
        expect,
    }
}

/// The good cases of an operation, then one for each error word.
fn cases_of(kind: Kind, operation: &'static str, good: Vec<Case>) -> Vec<Case> {
    let placeholder = conformance::interface::gives(operation)[0];
    let mut all = good;
    for (word, number, branch) in ERRORS {
        let value = if placeholder == "branch" { branch } else { number };
        all.push(case(
            kind,
            operation,
            word.word(),
            (placeholder, value),
            Expect::Error(word),
        ));
    }
    all
}

fn expected(kind: Kind) -> Vec<Case> {
    match kind {
        Kind::Tracker => [
            cases_of(
                kind,
                "issue_text",
                vec![case(
                    kind,
                    "issue_text",
                    "good",
                    ("issue", "1"),
                    Expect::Word("The text of issue 1."),
                )],
            ),
            cases_of(
                kind,
                "issue_address",
                vec![case(kind, "issue_address", "good", ("issue", "1"), Expect::Shape)],
            ),
        ]
        .concat(),
        Kind::Change => [
            cases_of(
                kind,
                "change_text",
                vec![case(
                    kind,
                    "change_text",
                    "good",
                    ("change", "1"),
                    Expect::Word("The text of change 1."),
                )],
            ),
            cases_of(
                kind,
                "change_address",
                vec![case(kind, "change_address", "good", ("change", "1"), Expect::Shape)],
            ),
            cases_of(
                kind,
                "change_of_branch",
                vec![
                    case(
                        kind,
                        "change_of_branch",
                        "one",
                        ("branch", "with-change"),
                        Expect::Word("1"),
                    ),
                    case(
                        kind,
                        "change_of_branch",
                        "none",
                        ("branch", "without-change"),
                        Expect::Word(""),
                    ),
                ],
            ),
            cases_of(
                kind,
                "draft_change",
                vec![case(
                    kind,
                    "draft_change",
                    "good",
                    ("branch", "new-change"),
                    Expect::Shape,
                )],
            ),
        ]
        .concat(),
        Kind::Ci => cases_of(
            kind,
            "change_checks",
            vec![
                case(kind, "change_checks", "green", ("change", "1"), Expect::Word("green")),
                case(kind, "change_checks", "red", ("change", "8"), Expect::Word("red")),
                case(
                    kind,
                    "change_checks",
                    "pending",
                    ("change", "9"),
                    Expect::Word("pending"),
                ),
            ],
        ),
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
fn test_the_three_suites_have_fifty_two_cases() {
    let all: usize = Kind::ALL.iter().map(|kind| suite::cases(*kind).len()).sum();
    assert_eq!(all, 52);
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
        "elif all(. == \"passing\") then \"green\"",
        "elif all(. == \"passing\") then \"passing\"",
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

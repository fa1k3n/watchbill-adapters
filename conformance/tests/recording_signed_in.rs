//! The cases of `signed_in`, which belongs to a tool and not to a kind, and the calls that answer
//! one case alone, as the same words are run signed in and signed out.

mod common;

use common::with;
use conformance::recording::{self, Recording};

const ONE_CALL: &str = "values:
  project: example/project
calls:
  - argv: [fixture, auth, status, --project, example/project]
    stdin: \"\"
    exit: 0
    stdout: \"Signed in.\\n\"
    stderr: \"\"
";

fn load(text: &str) -> Result<Recording, String> {
    let folder = common::folder("recording");
    let path = folder.write("fixture.yml", text);
    recording::load(&path).map_err(|error| error.to_string())
}

fn refused(text: &str) -> String {
    let message = load(text).expect_err("the recording was read");
    assert!(message.contains("fixture.yml"), "{}", message);
    message
}

fn with_cases(entries: &str) -> String {
    format!("{}cases:\n{}", ONE_CALL, entries)
}

#[test]
fn test_the_cases_of_signed_in_are_read() {
    let text = with_cases("  signed_in:\n    signed_in: {}\n    not_signed_in: {}\n    unreachable: {}\n");
    let recording = load(&text).unwrap();
    assert_eq!(recording.cases.len(), 3);
    for case in ["signed_in", "not_signed_in", "unreachable"] {
        assert!(recording.input("signed_in", case).is_some(), "{}", case);
    }
}

#[test]
fn test_a_case_of_signed_in_may_carry_values_of_its_own_and_nothing_else() {
    for case in ["not_signed_in", "unreachable"] {
        let entry = format!("  signed_in:\n    {}: {{values: {{project: example/other}}}}\n", case);
        assert!(load(&with_cases(&entry)).is_ok(), "{}", case);
    }
    for (entries, named) in [
        ("  signed_in:\n    signed_in: {issue: \"1\"}\n", "issue"),
        ("  signed_in:\n    signed_in: {text: \"A text.\"}\n", "text"),
        ("  signed_in:\n    green: {}\n", "green"),
        ("  signed_in:\n    refused: {}\n", "refused"),
        ("  signed_in:\n    not_found: {}\n", "not_found"),
        ("  signed_in:\n    unreachable: {change: \"1\"}\n", "change"),
        ("  signed_in:\n    signed_in: {values: {owner: x}}\n", "owner"),
    ] {
        let message = refused(&with_cases(entries));
        assert!(message.contains(named), "{:?}: {}", entries, message);
    }
}

#[test]
fn test_a_call_may_name_the_case_it_answers() {
    for case in ["signed_in", "not_signed_in", "unreachable"] {
        let text = with(ONE_CALL, "    exit: 0\n", &format!("    exit: 0\n    case: {}\n", case));
        assert!(load(&text).is_ok(), "{}", case);
    }
    let message = refused(&with(ONE_CALL, "    exit: 0\n", "    exit: 0\n    case: 3\n"));
    assert!(message.contains("case"), "{}", message);
}

#[test]
fn test_the_same_words_recorded_for_each_case_are_not_recorded_twice() {
    let call = ONE_CALL.split("calls:\n").nth(1).unwrap();
    let first = call.replace("    exit: 0\n", "    exit: 0\n    case: signed_in\n");
    let second = call.replace("    exit: 0\n", "    exit: 0\n    case: not_signed_in\n");
    let third = call.replace("    exit: 0\n", "    exit: 0\n    case: unreachable\n");
    assert!(load(&format!("calls:\n{}{}{}", first, second, third)).is_ok());
    refused(&format!("calls:\n{}{}", third, third));
    // The same words and the same case twice, or once for every case and once for one, are refused.
    let message = refused(&format!("calls:\n{}{}", first, first));
    assert!(message.contains("fixture auth status"), "{}", message);
    refused(&format!("calls:\n{}{}", first, call));
}

#[test]
fn test_a_call_naming_a_case_that_is_not_one_of_signed_in_is_refused_naming_line_and_name() {
    for name in ["not-signed-in", "good", "signed_out", "refused", "rate_limited"] {
        let text = with(ONE_CALL, "    exit: 0\n", &format!("    exit: 0\n    case: {}\n", name));
        let message = refused(&text);
        assert!(message.contains(name), "{}: {}", name, message);
        assert!(message.contains("line 7"), "{}: {}", name, message);
        assert!(message.contains("signed_in"), "{}: {}", name, message);
    }
}

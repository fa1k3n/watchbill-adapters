//! Running an operation: its placeholders filled, its lists looked up in the recording, `result`
//! run with `jq`, and a failure mapped by `errors`, the operation's own first.

mod common;

use common::{fixture_recording, good_adapter, with};
use conformance::adapter::{self, Adapter};
use conformance::interface::ErrorWord;
use conformance::recording::Recordings;
use conformance::run::{self, Fault, Outcome};

const DESCRIPTION: &str = "The description of the new change.\n";

/// An adapter and the recordings of its tool, from texts.
struct Setup {
    adapter: Adapter,
    recordings: Recordings,
    _folder: common::Folder,
}

fn setup(adapter_text: &str, recording_text: &str) -> Setup {
    let folder = common::folder("run");
    let path = folder.write("adapter.yml", adapter_text);
    folder.write("recordings/fixture.yml", recording_text);
    let adapter = adapter::load(&path).unwrap_or_else(|refusal| panic!("{}", refusal));
    let recordings = Recordings::load(&folder.path.join("recordings")).unwrap();
    Setup {
        adapter,
        recordings,
        _folder: folder,
    }
}

fn good() -> Setup {
    setup(&good_adapter(), &fixture_recording())
}

impl Setup {
    fn run(&self, operation: &str, given: &[(&str, &str)], stdin: &str) -> Result<Outcome, Fault> {
        run::run_operation(&self.adapter, operation, given, stdin, &self.recordings)
    }
}

fn answer(text: &str) -> Result<Outcome, Fault> {
    Ok(Outcome::Answer(text.to_string()))
}

fn error(word: ErrorWord) -> Result<Outcome, Fault> {
    Ok(Outcome::Error(word))
}

fn words(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

// Placeholders.

#[test]
fn test_a_placeholder_is_filled_as_one_word() {
    assert_eq!(run::fill("{branch}", &[("branch", "two words")]).unwrap(), "two words");
    assert_eq!(
        run::fill("{branch}", &[("branch", "a;b $(c) *")]).unwrap(),
        "a;b $(c) *"
    );
}

#[test]
fn test_a_placeholder_inside_a_word_is_filled_in_it() {
    assert_eq!(
        run::fill("--head={branch}", &[("branch", "topic")]).unwrap(),
        "--head=topic"
    );
    let given = [("project", "example/project"), ("change", "1")];
    assert_eq!(run::fill("{project}#{change}", &given).unwrap(), "example/project#1");
}

#[test]
fn test_a_value_is_not_read_again_for_placeholders() {
    assert_eq!(
        run::fill("{branch}", &[("branch", "{issue}"), ("issue", "1")]).unwrap(),
        "{issue}"
    );
}

#[test]
fn test_a_word_without_a_placeholder_is_kept_as_it_is() {
    for word in [".[].number", "--project", "{", "}", "{}", "{ .a }", "-"] {
        assert_eq!(run::fill(word, &[("branch", "topic")]).unwrap(), word, "{:?}", word);
    }
}

#[test]
fn test_a_placeholder_with_no_value_fails_naming_it() {
    assert_eq!(
        run::fill("{owner}", &[("branch", "topic")]),
        Err(Fault::NoValue {
            name: "owner".to_string()
        })
    );
}

// Running against the recording.

#[test]
fn test_an_operation_gives_the_recorded_output_without_its_line_end() {
    assert_eq!(
        good().run("issue_text", &[("issue", "1")], ""),
        answer("The text of issue 1.")
    );
}

#[test]
fn test_the_values_of_the_adapter_are_filled_from_the_recording_of_its_tool() {
    let setup = setup(
        &good_adapter(),
        &with(
            &fixture_recording(),
            "  project: example/project\n",
            "  project: other/project\n",
        ),
    );
    let ran = setup.run("issue_text", &[("issue", "1")], "");
    assert_eq!(
        ran,
        Err(Fault::NotRecorded {
            argv: words("fixture issue show 1 --project other/project --field text"),
            stdin: String::new(),
        })
    );
}

#[test]
fn test_several_lists_run_in_turn_and_their_outputs_are_joined() {
    let expected = "Issue 1 of example/project: The first issue\nopen\n\nThe text of issue 1.\nNo comments.";
    assert_eq!(good().run("issue_address", &[("issue", "1")], ""), answer(expected));
}

#[test]
fn test_a_list_that_fails_ends_the_operation() {
    // The second list of issue_address is not recorded for issue 2: it is never looked up.
    assert_eq!(
        good().run("issue_address", &[("issue", "2")], ""),
        error(ErrorWord::NotFound)
    );
}

#[test]
fn test_a_list_of_words_with_no_recorded_answer_fails_naming_it() {
    assert_eq!(
        good().run("issue_text", &[("issue", "99")], ""),
        Err(Fault::NotRecorded {
            argv: words("fixture issue show 99 --project example/project --field text"),
            stdin: String::new(),
        })
    );
    let fault = good().run("issue_text", &[("issue", "99")], "").unwrap_err();
    assert!(fault
        .to_string()
        .contains("fixture issue show 99 --project example/project --field text"));
}

#[test]
fn test_a_tool_with_no_recording_fails_naming_it() {
    let text = with(
        &with(&good_adapter(), "tools: [fixture, jq]", "tools: [fixture, other, jq]"),
        "run: [fixture, issue, show, \"{issue}\"",
        "run: [other, issue, show, \"{issue}\"",
    );
    let setup = setup(&text, &fixture_recording());
    let ran = setup.run("issue_text", &[("issue", "1")], "");
    assert_eq!(
        ran,
        Err(Fault::NoRecording {
            tool: "other".to_string()
        })
    );
    assert!(ran.unwrap_err().to_string().contains("other"));
}

#[test]
fn test_an_operation_the_adapter_does_not_have_fails_naming_it() {
    assert_eq!(
        good().run("issue_close", &[("issue", "1")], ""),
        Err(Fault::NoOperation {
            operation: "issue_close".to_string()
        })
    );
}

#[test]
fn test_standard_input_is_given_to_the_operation() {
    let setup = good();
    assert_eq!(
        setup.run("draft_change", &[("branch", "new-change")], DESCRIPTION),
        answer("https://fixture.example/example/project/changes/10")
    );
    assert_eq!(
        setup.run("draft_change", &[("branch", "new-change")], "Another description.\n"),
        Err(Fault::NotRecorded {
            argv: words("fixture change open --project example/project --branch new-change --draft --description -"),
            stdin: "Another description.\n".to_string(),
        })
    );
}

// result, with jq.

#[test]
fn test_jq_runs_a_program_on_its_input_and_gives_raw_text() {
    assert_eq!(run::run_jq(".a", "{\"a\": \"green\"}").unwrap(), "green\n");
    assert_eq!(
        run::run_jq(".[].number", "[{\"number\": 1}, {\"number\": 2}]").unwrap(),
        "1\n2\n"
    );
    assert_eq!(run::run_jq(".[].number", "[]").unwrap(), "");
}

#[test]
fn test_a_program_or_an_input_that_jq_refuses_fails_with_what_jq_said() {
    match run::run_jq(".[", "[]") {
        Err(Fault::Jq { message }) => assert!(!message.is_empty()),
        other => panic!("{:?}", other),
    }
    assert!(matches!(run::run_jq(".", "not json"), Err(Fault::Jq { .. })));
}

#[test]
fn test_a_program_is_one_word_and_no_shell_reads_it() {
    assert_eq!(
        run::run_jq("\"$(echo x) `y` ; z\"", "null").unwrap(),
        "$(echo x) `y` ; z\n"
    );
}

#[test]
fn test_result_is_run_with_jq_on_the_output() {
    let setup = good();
    assert_eq!(setup.run("change_checks", &[("change", "1")], ""), answer("green"));
    assert_eq!(setup.run("change_checks", &[("change", "8")], ""), answer("red"));
}

#[test]
fn test_a_result_with_no_output_answers_nothing() {
    let setup = good();
    assert_eq!(
        setup.run("change_of_branch", &[("branch", "with-change")], ""),
        answer("1")
    );
    assert_eq!(
        setup.run("change_of_branch", &[("branch", "without-change")], ""),
        answer("")
    );
}

#[test]
fn test_a_result_that_jq_refuses_is_a_fault() {
    let text = with(&good_adapter(), "result: \".[].number\"", "result: \".[\"");
    let setup = setup(&text, &fixture_recording());
    let ran = setup.run("change_of_branch", &[("branch", "with-change")], "");
    assert!(matches!(ran, Err(Fault::Jq { .. })), "{:?}", ran);
}

// errors.

#[test]
fn test_a_failure_is_mapped_by_the_errors_of_the_file() {
    let setup = good();
    let cases = [
        ("2", ErrorWord::NotFound),
        ("3", ErrorWord::NoAccess),
        ("4", ErrorWord::NotSignedIn),
        ("5", ErrorWord::Unreachable),
        ("6", ErrorWord::RateLimited),
        ("7", ErrorWord::Refused),
    ];
    for (issue, word) in cases {
        assert_eq!(
            setup.run("issue_text", &[("issue", issue)], ""),
            error(word),
            "{}",
            issue
        );
    }
}

#[test]
fn test_the_operations_own_errors_are_tried_first_and_may_give_its_answer() {
    let setup = good();
    assert_eq!(setup.run("change_checks", &[("change", "9")], ""), answer("pending"));
    assert_eq!(
        run::word_of_failure(&setup.adapter, "change_checks", 3, "fixture: no checks yet\n"),
        Outcome::Answer("pending".to_string())
    );
    assert_eq!(
        run::word_of_failure(&setup.adapter, "change_text", 3, "fixture: no checks yet\n"),
        Outcome::Error(ErrorWord::Refused)
    );
}

#[test]
fn test_the_first_entry_that_matches_wins() {
    let setup = good();
    // Exit 4 is not_signed_in, whatever the standard error says.
    let outcome = run::word_of_failure(&setup.adapter, "issue_text", 4, "fixture: no such issue 2\n");
    assert_eq!(outcome, Outcome::Error(ErrorWord::NotSignedIn));
}

#[test]
fn test_an_entry_with_exit_and_output_matches_only_both() {
    let setup = good();
    let checks = |exit, stderr| run::word_of_failure(&setup.adapter, "change_checks", exit, stderr);
    assert_eq!(
        checks(3, "fixture: no checks yet\n"),
        Outcome::Answer("pending".to_string())
    );
    assert_eq!(
        checks(1, "fixture: no checks yet\n"),
        Outcome::Error(ErrorWord::Refused)
    );
    assert_eq!(
        checks(3, "fixture: the server said no\n"),
        Outcome::Error(ErrorWord::Refused)
    );
}

#[test]
fn test_an_output_pattern_matches_any_of_its_alternatives_anywhere_in_standard_error() {
    let setup = good();
    let word = |stderr| run::word_of_failure(&setup.adapter, "issue_text", 1, stderr);
    assert_eq!(
        word("fixture: cannot connect to fixture.example\n"),
        Outcome::Error(ErrorWord::Unreachable)
    );
    assert_eq!(
        word("fixture: timed out waiting\n"),
        Outcome::Error(ErrorWord::Unreachable)
    );
    assert_eq!(
        word("first line\nthen: permission denied\n"),
        Outcome::Error(ErrorWord::NoAccess)
    );
}

#[test]
fn test_an_output_pattern_is_matched_against_standard_error_alone() {
    let text = with(
        &fixture_recording(),
        "--field, text]\n    stdin: \"\"\n    exit: 1\n    stdout: \"\"\n    stderr: \"fixture: no such issue 2\\n\"",
        "--field, text]\n    stdin: \"\"\n    exit: 1\n    stdout: \"fixture: no such issue 2\\n\"\n    stderr: \"\"",
    );
    let setup = setup(&good_adapter(), &text);
    assert_eq!(
        setup.run("issue_text", &[("issue", "2")], ""),
        error(ErrorWord::Refused)
    );
}

#[test]
fn test_a_failure_no_entry_matches_gives_otherwise() {
    let setup = good();
    let outcome = run::word_of_failure(&setup.adapter, "issue_text", 2, "something new\n");
    assert_eq!(outcome, Outcome::Error(ErrorWord::Refused));
}

#[test]
fn test_the_output_of_a_failing_call_is_never_the_answer() {
    let text = with(
        &fixture_recording(),
        "issue, show, \"7\", --project, example/project, --field, text]\n    stdin: \"\"\n    exit: 1\n    stdout: \"\"",
        "issue, show, \"7\", --project, example/project, --field, text]\n    stdin: \"\"\n    exit: 1\n    stdout: \"The text.\\n\"",
    );
    let setup = setup(&good_adapter(), &text);
    assert_eq!(
        setup.run("issue_text", &[("issue", "7")], ""),
        error(ErrorWord::Refused)
    );
}

#[test]
fn test_a_later_list_that_fails_ends_the_operation_and_the_first_lists_output_is_not_the_answer() {
    let text = with(
        &fixture_recording(),
        "    exit: 0\n    stdout: \"No comments.\\n\"\n    stderr: \"\"",
        "    exit: 1\n    stdout: \"No comments.\\n\"\n    stderr: \"fixture: no such issue 1\\n\"",
    );
    let setup = setup(&good_adapter(), &text);
    assert_eq!(
        setup.run("issue_address", &[("issue", "1")], ""),
        error(ErrorWord::NotFound)
    );
}

#[test]
fn test_the_answer_is_without_its_trailing_carriage_return_and_line_end() {
    let text = with(
        &fixture_recording(),
        "stdout: \"The text of issue 1.\\n\"",
        "stdout: \"The text of issue 1.\\r\\n\"",
    );
    let setup = setup(&good_adapter(), &text);
    assert_eq!(
        setup.run("issue_text", &[("issue", "1")], ""),
        answer("The text of issue 1.")
    );
}

#[test]
fn test_a_list_of_words_not_recorded_is_said_on_one_line_each_word_not_plain_in_quotes() {
    let fault = Fault::NotRecorded {
        argv: ["fixture", "issue", "show", "a\nb", "two words", ""]
            .map(str::to_string)
            .to_vec(),
        stdin: String::new(),
    };
    let said = fault.to_string();
    assert_eq!(said.lines().count(), 1, "{}", said);
    assert!(
        said.contains("`fixture issue show \"a\\nb\" \"two words\" \"\"`"),
        "{}",
        said
    );
    let fault = Fault::NotRecorded {
        argv: words("fixture change open --description -"),
        stdin: "Two\nlines.\n".to_string(),
    };
    let said = fault.to_string();
    assert_eq!(said.lines().count(), 1, "{}", said);
    assert!(said.contains("`fixture change open --description -`"), "{}", said);
}

#[test]
fn test_jq_is_given_no_environment_but_its_path() {
    assert_eq!(run::run_jq("env | keys | join(\",\")", "null").unwrap(), "PATH\n");
}

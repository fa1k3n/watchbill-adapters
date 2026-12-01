//! The recorded answers of a tool: each call with its words, its standard input, its exit status,
//! its standard output and its standard error, found by its exact words.

mod common;

use common::{fixture_recording, with};
use conformance::recording::{self, Call, Recording, Recordings};

const ONE_CALL: &str = "values:
  project: example/project
calls:
  - argv: [fixture, issue, show, \"1\", --project, example/project]
    stdin: \"\"
    exit: 0
    stdout: \"Issue 1\\n\"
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

fn words(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

#[test]
fn test_a_recording_is_read_with_each_call() {
    let recording = load(ONE_CALL).unwrap();
    assert_eq!(recording.tool, "fixture");
    assert_eq!(
        recording.values,
        vec![("project".to_string(), "example/project".to_string())]
    );
    assert_eq!(
        recording.calls,
        vec![Call {
            argv: words("fixture issue show 1 --project example/project"),
            stdin: String::new(),
            exit: 0,
            stdout: "Issue 1\n".to_string(),
            stderr: String::new(),
        }]
    );
}

#[test]
fn test_the_recording_of_the_fixture_tool_is_read() {
    let recording = load(&fixture_recording()).unwrap();
    assert_eq!(recording.calls.len(), 53);
    assert!(recording.calls.iter().all(|call| call.argv[0] == "fixture"));
}

#[test]
fn test_a_call_is_found_by_its_exact_words() {
    let recording = load(ONE_CALL).unwrap();
    let found = recording.answer(&words("fixture issue show 1 --project example/project"), "");
    assert_eq!(found.unwrap().stdout, "Issue 1\n");
    for other in [
        "fixture issue show 2 --project example/project",
        "fixture issue show 1 --project example/project --comments",
        "fixture issue show 1 --project",
        "fixture issue show 1 --project example/project ",
        "fixture issue  show 1 --project example/project",
    ] {
        assert!(recording.answer(&words(other), "").is_none(), "{:?}", other);
    }
    let one_word = vec!["fixture issue show 1 --project example/project".to_string()];
    assert!(recording.answer(&one_word, "").is_none());
}

#[test]
fn test_a_call_is_found_only_with_its_standard_input() {
    let text = with(ONE_CALL, "stdin: \"\"", "stdin: \"The description.\\n\"");
    let recording = load(&text).unwrap();
    let argv = words("fixture issue show 1 --project example/project");
    assert!(recording.answer(&argv, "The description.\n").is_some());
    assert!(recording.answer(&argv, "").is_none());
    assert!(recording.answer(&argv, "The description.").is_none());
}

#[test]
fn test_a_call_without_each_of_its_keys_is_refused() {
    for key in [
        "    stdin: \"\"\n",
        "    exit: 0\n",
        "    stdout: \"Issue 1\\n\"\n",
        "    stderr: \"\"\n",
    ] {
        refused(&with(ONE_CALL, key, ""));
    }
    refused(&with(
        ONE_CALL,
        "  - argv: [fixture, issue, show, \"1\", --project, example/project]\n    stdin",
        "  - stdin",
    ));
}

#[test]
fn test_a_key_of_its_own_is_refused_naming_it() {
    let message = refused(&format!("{}tool: fixture\n", ONE_CALL));
    assert!(message.contains("tool"), "{}", message);
    let message = refused(&with(
        ONE_CALL,
        "    stderr: \"\"\n",
        "    stderr: \"\"\n    when: today\n",
    ));
    assert!(message.contains("when"), "{}", message);
}

#[test]
fn test_a_recording_without_calls_is_refused() {
    refused("values:\n  project: example/project\n");
}

#[test]
fn test_a_recording_without_values_is_read() {
    let text = with(ONE_CALL, "values:\n  project: example/project\n", "");
    assert!(load(&text).unwrap().values.is_empty());
}

#[test]
fn test_the_fields_of_a_call_are_held_to_their_types() {
    refused(&with(ONE_CALL, "exit: 0", "exit: \"0\""));
    refused(&with(ONE_CALL, "stdout: \"Issue 1\\n\"", "stdout: [Issue 1]"));
    refused(&with(ONE_CALL, "\"1\", --project", "1, --project"));
    refused(&with(ONE_CALL, "stderr: \"\"", "stderr:"));
}

#[test]
fn test_a_call_recorded_twice_is_refused() {
    let call = ONE_CALL.split("calls:\n").nth(1).unwrap();
    let message = refused(&format!("{}{}", ONE_CALL, call));
    assert!(message.contains("fixture issue show 1"), "{}", message);
}

#[test]
fn test_a_recording_the_loader_refuses_is_refused() {
    refused(&with(ONE_CALL, "    exit: 0\n", "    exit: 0\n    exit: 1\n"));
    refused(&with(ONE_CALL, "stdout: \"Issue 1\\n\"", "stdout: !!str Issue"));
}

#[test]
fn test_the_recordings_of_a_folder_are_found_by_their_tool() {
    let folder = common::folder("recordings");
    folder.write("fixture.yml", ONE_CALL);
    folder.write("other.yml", &ONE_CALL.replace("fixture", "other"));
    folder.write("notes.txt", "not a recording\n");
    let recordings = Recordings::load(&folder.path).unwrap();
    assert_eq!(recordings.recordings.len(), 2);
    assert_eq!(recordings.of("fixture").unwrap().calls[0].argv[0], "fixture");
    assert_eq!(recordings.of("other").unwrap().calls[0].argv[0], "other");
    assert!(recordings.of("absent").is_none());
}

#[test]
fn test_a_folder_with_a_recording_refused_is_refused_naming_it() {
    let folder = common::folder("recordings");
    folder.write("fixture.yml", ONE_CALL);
    folder.write("broken.yml", "calls: [\n");
    let message = Recordings::load(&folder.path).unwrap_err().to_string();
    assert!(message.contains("broken.yml"), "{}", message);
}

//! `tools` of an adapter file is a table, one entry to each tool: `sign_in`, text, and `signed_in`,
//! an operation with `run` and `errors` and no `result` (`docs/adapters.md`, #551).

mod common;

use common::{good_adapter, with};
use conformance::adapter::{self, Adapter, ErrorEntry, Refusal};

fn load(text: &str) -> Result<Adapter, Refusal> {
    let folder = common::folder("tools");
    let path = folder.write("adapter.yml", text);
    adapter::load(&path)
}

/// The file is refused; the message names the file.
fn refused(text: &str) -> String {
    match load(text) {
        Ok(adapter) => panic!("the file was read: {:?}", adapter),
        Err(refusal) => {
            let message = refusal.to_string();
            assert!(message.contains("adapter.yml"), "{}", message);
            message
        }
    }
}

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

/// The good adapter with its `tools:` table replaced by `table`.
fn with_tools(table: &str) -> String {
    with(&good_adapter(), TOOLS, table)
}

#[test]
fn test_the_fixture_adapter_has_the_table_the_tests_expect() {
    assert!(good_adapter().contains(TOOLS));
}

#[test]
fn test_tools_is_read_as_a_table_with_each_tool() {
    let adapter = load(&good_adapter()).unwrap();
    let names: Vec<&str> = adapter.tools.iter().map(|tool| tool.name.as_str()).collect();
    assert_eq!(names, vec!["fixture", "jq"]);
    let fixture = &adapter.tools[0];
    assert_eq!(fixture.sign_in.as_deref(), Some("fixture login"));
    let signed_in = fixture.signed_in.as_ref().expect("signed_in is not read");
    assert_eq!(
        signed_in.run,
        vec![vec!["fixture", "auth", "status", "--project", "{project}"]]
    );
    assert_eq!(signed_in.result, None);
    assert_eq!(
        signed_in.errors,
        vec![
            ErrorEntry::Match {
                exit: None,
                output: Some("cannot connect".to_string()),
                word: "unreachable".to_string()
            },
            ErrorEntry::Match {
                exit: Some(2),
                output: None,
                word: "not_signed_in".to_string()
            }
        ]
    );
    let jq = &adapter.tools[1];
    assert_eq!((jq.sign_in.clone(), jq.signed_in.clone()), (None, None));
}

#[test]
fn test_signed_in_is_not_an_operation_of_a_kind() {
    let adapter = load(&good_adapter()).unwrap();
    assert_eq!(adapter.operations.len(), 7);
    assert!(adapter.operation("signed_in").is_none());
}

#[test]
fn test_a_tool_with_a_sign_in_and_no_signed_in_is_read() {
    let table = "tools:\n  fixture:\n    sign_in: fixture login\n  jq: {}\n";
    let adapter = load(&with_tools(table)).unwrap();
    assert_eq!(adapter.tools[0].sign_in.as_deref(), Some("fixture login"));
    assert_eq!(adapter.tools[0].signed_in, None);
}

#[test]
fn test_the_old_list_of_words_is_refused_naming_its_line() {
    let text = with_tools("tools: [fixture, jq]\n");
    let line = text.lines().position(|line| line.starts_with("tools:")).unwrap() + 1;
    let message = refused(&text);
    assert!(message.contains(&format!("line {}", line)), "{}", message);
    assert!(message.contains("tools"), "{}", message);
}

#[test]
fn test_a_tool_that_is_not_a_table_is_refused_naming_it() {
    for table in [
        "tools:\n  fixture: fixture login\n  jq: {}\n",
        "tools:\n  fixture: [sign_in]\n  jq: {}\n",
    ] {
        let message = refused(&with_tools(table));
        assert!(message.contains("fixture"), "{}", message);
    }
}

#[test]
fn test_a_key_of_its_own_in_a_tool_is_refused_naming_it() {
    let message = refused(&with_tools(
        "tools:\n  fixture:\n    sign_in: fixture login\n    login: x\n  jq: {}\n",
    ));
    assert!(message.contains("login"), "{}", message);
}

#[test]
fn test_sign_in_is_one_line_of_text() {
    for sign_in in ["[fixture, login]", "{a: b}", "\"\"", "\"fixture login\\nthen more\""] {
        let table = format!("tools:\n  fixture:\n    sign_in: {}\n  jq: {{}}\n", sign_in);
        let message = refused(&with_tools(&table));
        assert!(message.contains("sign_in"), "{}: {}", sign_in, message);
    }
}

#[test]
fn test_signed_in_has_no_result() {
    let table = TOOLS.replace("      errors:\n", "      result: \".\"\n      errors:\n");
    let message = refused(&with_tools(&table));
    assert!(message.contains("result"), "{}", message);
}

#[test]
fn test_signed_in_needs_run_and_may_have_nothing_of_its_own() {
    let table = TOOLS.replace("      run: [fixture, auth, status, --project, \"{project}\"]\n", "");
    let message = refused(&with_tools(&table));
    assert!(message.contains("run"), "{}", message);
    let table = TOOLS.replace("      errors:\n", "      stdin: description\n      errors:\n");
    let message = refused(&with_tools(&table));
    assert!(message.contains("stdin"), "{}", message);
}

#[test]
fn test_signed_in_may_leave_errors_out() {
    let table = "tools:
  fixture:
    sign_in: fixture login
    signed_in:
      run: [fixture, auth, status, --project, \"{project}\"]
  jq: {}
";
    let adapter = load(&with_tools(table)).unwrap();
    assert!(adapter.tools[0].signed_in.as_ref().unwrap().errors.is_empty());
}

#[test]
fn test_a_tool_with_signed_in_and_no_sign_in_is_refused_naming_the_tool() {
    let table = TOOLS.replace("    sign_in: fixture login\n", "");
    let message = refused(&with_tools(&table));
    assert!(message.contains("fixture"), "{}", message);
    assert!(message.contains("sign_in"), "{}", message);
}

#[test]
fn test_signed_in_is_held_to_the_form_of_an_operation() {
    // Its words are words, with the placeholders the file's values give, and its errors are words of wb's.
    let table = TOOLS.replace("\"{project}\"", "\"{nowhere}\"");
    let message = refused(&with_tools(&table));
    assert!(message.contains("nowhere"), "{}", message);
    // `wb` gives `signed_in` no placeholder of any operation.
    for given in ["issue", "change", "branch"] {
        let table = TOOLS.replace("\"{project}\"", &format!("\"{{{}}}\"", given));
        let message = refused(&with_tools(&table));
        assert!(message.contains(given), "{}: {}", given, message);
    }
    let table = TOOLS.replace("          word: not_signed_in", "          word: signed_out");
    let message = refused(&with_tools(&table));
    assert!(message.contains("signed_out"), "{}", message);
}

#[test]
fn test_each_list_of_an_operation_still_starts_with_a_tool_of_the_table() {
    let message = refused(&with_tools("tools:\n  jq: {}\n"));
    assert!(message.contains("fixture"), "{}", message);
}

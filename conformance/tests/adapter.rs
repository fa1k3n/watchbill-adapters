//! The form of an adapter file, from `docs/adapters.md`: its keys, `implements`, each kind whole,
//! and no operation of its own.

mod common;

use common::{good_adapter, with};
use conformance::adapter::{self, Adapter, ErrorEntry, Refusal};
use conformance::interface::Kind;

fn load(text: &str) -> Result<Adapter, Refusal> {
    let folder = common::folder("adapter");
    let path = folder.write("adapter.yml", text);
    adapter::load(&path)
}

/// The file is refused; each fault and the whole message name it.
fn refused(text: &str) -> Refusal {
    match load(text) {
        Ok(adapter) => panic!("the file was read: {:?}", adapter),
        Err(refusal) => {
            assert!(!refusal.faults.is_empty());
            let message = refusal.to_string();
            assert!(message.contains("adapter.yml"), "{}", message);
            assert_eq!(message.lines().count(), refusal.faults.len(), "{}", message);
            for line in message.lines() {
                assert!(line.contains("adapter.yml"), "{}", line);
            }
            refusal
        }
    }
}

/// The operations a refusal names, with their kinds.
fn named(refusal: &Refusal) -> Vec<(Option<Kind>, Option<String>)> {
    refusal
        .faults
        .iter()
        .map(|fault| (fault.kind, fault.operation.clone()))
        .collect()
}

/// The `tools:` table of the good adapter, as written in its file.
fn tools_table() -> String {
    let good = good_adapter();
    let start = good.find("tools:\n").unwrap();
    let end = good.find("values:").unwrap();
    good[start..end].to_string()
}

const DRAFT_CHANGE: &str = "  draft_change:
    run: [fixture, change, open, --project, \"{project}\", --branch, \"{branch}\", --draft, --description, \"-\"]
    stdin: description
";

const CHANGE_OF_BRANCH: &str = "  change_of_branch:
    run: [fixture, change, find, --project, \"{project}\", --branch, \"{branch}\", --format, json]
    result: \".[].number\"
";

#[test]
fn test_a_file_in_its_form_is_read() {
    let adapter = load(&good_adapter()).unwrap();
    assert_eq!(adapter.name, "fixture");
    assert_eq!(adapter.interface, "1.0");
    assert_eq!(adapter.kinds, vec![Kind::Tracker, Kind::Change, Kind::Ci]);
    assert_eq!(adapter.tools.len(), 2);
    assert_eq!(adapter.values, vec![("project".to_string(), "owner/name".to_string())]);
    assert_eq!(adapter.operations.len(), 7);
    assert_eq!(adapter.errors.len(), 6);
    assert_eq!(
        adapter.errors[0],
        ErrorEntry::Match {
            exit: Some(4),
            output: None,
            word: "not_signed_in".to_string()
        }
    );
    assert_eq!(adapter.errors[5], ErrorEntry::Otherwise("refused".to_string()));
}

#[test]
fn test_each_operation_is_read_with_its_lists_its_input_its_result_and_its_errors() {
    let adapter = load(&good_adapter()).unwrap();
    let text = adapter.operation("issue_text").unwrap();
    assert_eq!(
        text.run,
        vec![vec![
            "fixture",
            "issue",
            "show",
            "{issue}",
            "--project",
            "{project}",
            "--field",
            "text"
        ]]
    );
    assert_eq!(text.stdin, None);
    assert_eq!(text.result, None);
    assert!(text.errors.is_empty());
    let address = adapter.operation("issue_address").unwrap();
    assert_eq!(address.run.len(), 2);
    assert_eq!(address.run[1][2], "comments");
    assert_eq!(
        adapter.operation("draft_change").unwrap().stdin.as_deref(),
        Some("description")
    );
    assert_eq!(
        adapter.operation("change_of_branch").unwrap().result.as_deref(),
        Some(".[].number")
    );
    let checks = adapter.operation("change_checks").unwrap();
    assert!(checks.result.as_deref().unwrap().starts_with("[.[].state]"));
    assert_eq!(
        checks.errors,
        vec![ErrorEntry::Match {
            exit: Some(3),
            output: Some("no checks".to_string()),
            word: "pending".to_string()
        }]
    );
    assert!(adapter.operation("issue_close").is_none());
}

#[test]
fn test_a_file_the_loader_refuses_is_refused_naming_it() {
    refused(&format!("{}name: again\n", good_adapter()));
    refused(&with(&good_adapter(), "name: fixture", "name: !!str fixture"));
}

#[test]
fn test_a_key_of_its_own_is_refused_naming_it() {
    let refusal = refused(&format!("{}version: \"1.0\"\n", good_adapter()));
    assert!(refusal.to_string().contains("version"), "{}", refusal);
}

#[test]
fn test_a_key_of_its_own_in_implements_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "  kinds: [tracker, change, ci]\n",
        "  kinds: [tracker, change, ci]\n  extra: x\n",
    );
    assert!(refused(&text).to_string().contains("extra"));
}

#[test]
fn test_a_key_of_its_own_in_an_operation_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "    stdin: description\n",
        "    stdin: description\n    shell: yes\n",
    );
    let refusal = refused(&text);
    assert!(refusal.to_string().contains("shell"), "{}", refusal);
}

#[test]
fn test_each_key_the_form_asks_for_is_needed() {
    let good = good_adapter();
    let without = [
        with(&good, "name: fixture\n", ""),
        with(&good, &tools_table(), ""),
        with(&good, "  interface: \"1.0\"\n", ""),
        with(&good, "  kinds: [tracker, change, ci]\n", ""),
    ];
    for text in without {
        refused(&text);
    }
    let no_errors = good.split("errors:\n  - exit: 4").next().unwrap().to_string()
        + "operations:"
        + good.split("\noperations:").nth(1).unwrap();
    refused(&no_errors);
    let no_operations = good.split("\noperations:").next().unwrap().to_string() + "\n";
    refused(&no_operations);
}

#[test]
fn test_a_file_without_values_is_read() {
    // The fixture's lists need {project}, so here they name it plainly.
    let text =
        with(&good_adapter(), "values:\n  project: owner/name\n", "").replace("\"{project}\"", "example/project");
    assert!(load(&text).unwrap().values.is_empty());
}

#[test]
fn test_an_operation_without_run_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "    run: [fixture, change, show, \"{change}\", --project, \"{project}\"]\n",
        "",
    );
    let refusal = refused(&text);
    assert!(named(&refusal).contains(&(Some(Kind::Change), Some("change_address".to_string()))));
}

#[test]
fn test_the_interface_is_major_minor_in_quotes() {
    let refusal = refused(&with(&good_adapter(), "interface: \"1.0\"", "interface: 1.0"));
    assert!(refusal.to_string().contains("quotes"), "{}", refusal);
    for written in ["\"1\"", "\"1.0.0\"", "\"v1.0\"", "\"1.x\"", "\"\""] {
        refused(&with(
            &good_adapter(),
            "interface: \"1.0\"",
            &format!("interface: {}", written),
        ));
    }
}

#[test]
fn test_an_interface_the_suites_do_not_read_is_refused_naming_it() {
    for written in ["2.0", "1.1", "0.9"] {
        let text = with(
            &good_adapter(),
            "interface: \"1.0\"",
            &format!("interface: \"{}\"", written),
        );
        let message = refused(&text).to_string();
        assert!(message.contains(written), "{}", message);
        assert!(message.contains("1.0"), "{}", message);
    }
}

#[test]
fn test_kinds_are_a_list() {
    refused(&with(&good_adapter(), "kinds: [tracker, change, ci]", "kinds: tracker"));
}

#[test]
fn test_a_kind_the_interface_does_not_have_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "kinds: [tracker, change, ci]",
        "kinds: [tracker, change, ci, runner]",
    );
    assert!(refused(&text).to_string().contains("runner"));
}

#[test]
fn test_a_kind_not_implemented_whole_is_refused_naming_each_operation_missing() {
    let text = with(&with(&good_adapter(), DRAFT_CHANGE, ""), CHANGE_OF_BRANCH, "");
    let refusal = refused(&text);
    let named = named(&refusal);
    assert!(
        named.contains(&(Some(Kind::Change), Some("draft_change".to_string()))),
        "{:?}",
        named
    );
    assert!(
        named.contains(&(Some(Kind::Change), Some("change_of_branch".to_string()))),
        "{:?}",
        named
    );
    assert_eq!(named.len(), 2, "{:?}", named);
    let message = refusal.to_string();
    assert!(
        message.contains("draft_change") && message.contains("change_of_branch"),
        "{}",
        message
    );
}

#[test]
fn test_an_operation_of_a_kind_not_named_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "kinds: [tracker, change, ci]",
        "kinds: [tracker, change]",
    );
    let refusal = refused(&text);
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Ci), Some("change_checks".to_string()))]
    );
}

#[test]
fn test_an_operation_the_interface_does_not_have_is_refused_naming_it() {
    let text = format!(
        "{}  issue_close:\n    run: [fixture, issue, close, \"{{issue}}\"]\n",
        good_adapter()
    );
    let refusal = refused(&text);
    assert_eq!(named(&refusal), vec![(None, Some("issue_close".to_string()))]);
}

#[test]
fn test_run_is_a_list_of_words_or_a_list_of_lists_of_words() {
    let good = good_adapter();
    let one_word = with(
        &good,
        "run: [fixture, change, show, \"{change}\", --project, \"{project}\"]",
        "run: \"fixture change show {change}\"",
    );
    refused(&one_word);
    refused(&with(
        &good,
        "run: [fixture, change, show, \"{change}\", --project, \"{project}\"]",
        "run: []",
    ));
    let mixed = with(
        &good,
        "      - [fixture, issue, comments, \"{issue}\", --project, \"{project}\"]",
        "      - fixture",
    );
    refused(&mixed);
}

#[test]
fn test_a_word_of_run_written_plain_that_yaml_may_read_as_another_type_is_refused() {
    let text = with(
        &good_adapter(),
        "--format, json]\n    result: \".[].number\"",
        "--format, 2]\n    result: \".[].number\"",
    );
    let refusal = refused(&text);
    assert!(refusal.to_string().contains("quotes"), "{}", refusal);
}

#[test]
fn test_each_list_starts_with_one_of_its_tools() {
    let text = with(&good_adapter(), &tools_table(), "tools:\n  jq: {}\n");
    let refusal = refused(&text);
    assert!(refusal.to_string().contains("fixture"), "{}", refusal);
}

#[test]
fn test_result_is_one_text() {
    refused(&with(
        &good_adapter(),
        "result: \".[].number\"",
        "result: [\".[].number\"]",
    ));
}

#[test]
fn test_stdin_names_what_wb_gives_the_operation() {
    refused(&with(&good_adapter(), "stdin: description", "stdin: body"));
    let text = with(
        &good_adapter(),
        "--field, text]\n\n  issue_address:",
        "--field, text]\n    stdin: description\n\n  issue_address:",
    );
    let refusal = refused(&text);
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Tracker), Some("issue_text".to_string()))]
    );
}

#[test]
fn test_the_errors_of_the_file_end_with_otherwise() {
    let refusal = refused(&with(&good_adapter(), "  - otherwise: refused\n", ""));
    assert!(refusal.to_string().contains("otherwise"), "{}", refusal);
}

#[test]
fn test_an_error_entry_has_exit_or_output_and_a_word() {
    let good = good_adapter();
    refused(&with(
        &good,
        "  - exit: 4\n    word: not_signed_in\n",
        "  - word: not_signed_in\n",
    ));
    refused(&with(&good, "  - exit: 4\n    word: not_signed_in\n", "  - exit: 4\n"));
    refused(&with(
        &good,
        "  - exit: 4\n    word: not_signed_in\n",
        "  - exit: 4\n    word: not_signed_in\n    why: x\n",
    ));
}

#[test]
fn test_an_exit_status_is_a_whole_number() {
    refused(&with(&good_adapter(), "  - exit: 4\n", "  - exit: \"4\"\n"));
    refused(&with(&good_adapter(), "  - exit: 4\n", "  - exit: four\n"));
}

#[test]
fn test_a_word_of_the_files_errors_is_an_error_word() {
    let refusal = refused(&with(
        &good_adapter(),
        "  - exit: 4\n    word: not_signed_in",
        "  - exit: 4\n    word: logged_out",
    ));
    assert!(refusal.to_string().contains("logged_out"), "{}", refusal);
    refused(&with(&good_adapter(), "otherwise: refused", "otherwise: failed"));
}

#[test]
fn test_a_word_of_an_operations_own_errors_is_an_error_word_or_an_answer_in_its_shape() {
    let good = good_adapter();
    assert!(load(&with(&good, "word: pending", "word: unreachable")).is_ok());
    let refusal = refused(&with(&good, "word: pending", "word: passing"));
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Ci), Some("change_checks".to_string()))]
    );
}

#[test]
fn test_a_placeholder_that_is_neither_wbs_nor_a_value_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "--field, text]\n\n  issue_address:",
        "--field, text, --owner, \"{owner}\"]\n\n  issue_address:",
    );
    let refusal = refused(&text);
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Tracker), Some("issue_text".to_string()))]
    );
    assert!(refusal.to_string().contains("owner"), "{}", refusal);
}

#[test]
fn test_a_placeholder_wb_gives_another_operation_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "--field, text]\n\n  issue_address:",
        "--field, text, --branch, \"{branch}\"]\n\n  issue_address:",
    );
    let refusal = refused(&text);
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Tracker), Some("issue_text".to_string()))]
    );
    assert!(refusal.to_string().contains("branch"), "{}", refusal);
}

#[test]
fn test_a_name_is_a_text() {
    refused(&with(&good_adapter(), "name: fixture", "name: [fixture]"));
    refused(&with(&good_adapter(), "name: fixture", "name: yes"));
}

#[test]
fn test_a_result_that_starts_with_a_dash_is_refused_naming_it() {
    // jq reads a first word that starts with `-` as an option, not as the program.
    for written in ["--slurp", "-n", "-"] {
        let text = with(
            &good_adapter(),
            "result: \".[].number\"",
            &format!("result: \"{}\"", written),
        );
        let refusal = refused(&text);
        assert_eq!(
            named(&refusal),
            vec![(Some(Kind::Change), Some("change_of_branch".to_string()))]
        );
        let message = refusal.to_string();
        assert!(
            message.contains("result") && message.contains(&format!("{:?}", written)),
            "{}",
            message
        );
    }
}

#[test]
fn test_otherwise_stands_only_as_the_last_entry_of_errors() {
    let text = with(
        &good_adapter(),
        "errors:\n  - exit: 4\n",
        "errors:\n  - otherwise: refused\n  - exit: 4\n",
    );
    let message = refused(&text).to_string();
    assert!(message.contains("otherwise") && message.contains("last"), "{}", message);
    let text = with(
        &good_adapter(),
        "    errors:\n      - exit: 3\n",
        "    errors:\n      - otherwise: refused\n      - exit: 3\n",
    );
    let refusal = refused(&text);
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Ci), Some("change_checks".to_string()))]
    );
    assert!(refusal.to_string().contains("otherwise"), "{}", refusal);
}

#[test]
fn test_a_kind_named_twice_is_refused_naming_it() {
    let text = with(
        &good_adapter(),
        "kinds: [tracker, change, ci]",
        "kinds: [tracker, change, ci, tracker]",
    );
    let message = refused(&text).to_string();
    assert!(message.contains("tracker") && message.contains("twice"), "{}", message);
}

#[test]
fn test_an_output_pattern_with_an_empty_alternative_is_refused_naming_it() {
    for written in ["no such|", "|no such", "no such||nothing", "|"] {
        let text = with(
            &good_adapter(),
            "output: \"no such\"",
            &format!("output: \"{}\"", written),
        );
        let message = refused(&text).to_string();
        assert!(message.contains(&format!("{:?}", written)), "{}", message);
    }
}

#[test]
fn test_a_name_is_held_to_its_form() {
    for written in [
        "-fixture",
        ".fixture",
        "a/b/c",
        "my fixture",
        "/fixture",
        "fixture/",
        "fix:ture",
        "myorg/.fixture",
        "myorg/-fixture",
        "fïxture",
    ] {
        let text = with(&good_adapter(), "name: fixture", &format!("name: \"{}\"", written));
        let message = refused(&text).to_string();
        assert!(message.contains(written), "{}", message);
    }
    for written in ["myorg/fixture", "fix.ture_1-a", "Fixture2"] {
        let text = with(&good_adapter(), "name: fixture", &format!("name: \"{}\"", written));
        assert_eq!(load(&text).unwrap().name, written);
    }
}

#[test]
fn test_draft_change_without_its_standard_input_is_refused_naming_it() {
    let refusal = refused(&with(&good_adapter(), "    stdin: description\n", ""));
    assert_eq!(
        named(&refusal),
        vec![(Some(Kind::Change), Some("draft_change".to_string()))]
    );
    assert!(refusal.to_string().contains("stdin: description"), "{}", refusal);
}

#[test]
fn test_a_value_named_as_a_placeholder_of_wb_is_refused_naming_it() {
    for name in ["issue", "change", "branch"] {
        let text = with(
            &good_adapter(),
            "  project: owner/name\n",
            &format!("  project: owner/name\n  {}: x\n", name),
        );
        let message = refused(&text).to_string();
        assert!(message.contains(&format!("`{}`", name)), "{}", message);
    }
}

#[test]
fn test_a_value_whose_name_is_not_a_placeholder_name_is_refused_naming_it() {
    for name in ["Repo", "my-repo", "two words", "a.b"] {
        let text = with(
            &good_adapter(),
            "  project: owner/name\n",
            &format!("  project: owner/name\n  \"{}\": x\n", name),
        );
        let message = refused(&text).to_string();
        assert!(message.contains(&format!("`{}`", name)), "{}", message);
    }
}

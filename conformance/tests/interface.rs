//! Interface 1.0, from the table of `docs/adapters.md` of fa1k3n/watchbill.

use conformance::interface::{self, ErrorWord, Kind};

#[test]
fn test_each_kind_has_its_word() {
    let words: Vec<&str> = Kind::ALL.iter().map(|kind| kind.name()).collect();
    assert_eq!(words, vec!["tracker", "change", "ci"]);
    for kind in Kind::ALL {
        assert_eq!(Kind::from_name(kind.name()), Some(kind));
    }
    for other in ["runner", "booking", "local", "Tracker", ""] {
        assert_eq!(Kind::from_name(other), None, "{}", other);
    }
}

#[test]
fn test_each_kind_has_the_operations_of_the_table() {
    assert_eq!(Kind::Tracker.operations(), ["issue_text", "issue_address"]);
    assert_eq!(
        Kind::Change.operations(),
        ["change_text", "change_address", "change_of_branch", "draft_change"]
    );
    assert_eq!(Kind::Ci.operations(), ["change_checks"]);
}

#[test]
fn test_each_operation_is_of_one_kind() {
    for kind in Kind::ALL {
        for operation in kind.operations() {
            assert_eq!(interface::kind_of(operation), Some(kind), "{}", operation);
        }
    }
    for other in ["issue_close", "change_merge", "", "ci"] {
        assert_eq!(interface::kind_of(other), None, "{}", other);
    }
}

#[test]
fn test_wb_gives_each_operation_its_placeholder() {
    assert_eq!(interface::gives("issue_text"), ["issue"]);
    assert_eq!(interface::gives("issue_address"), ["issue"]);
    assert_eq!(interface::gives("change_text"), ["change"]);
    assert_eq!(interface::gives("change_address"), ["change"]);
    assert_eq!(interface::gives("change_of_branch"), ["branch"]);
    assert_eq!(interface::gives("draft_change"), ["branch"]);
    assert_eq!(interface::gives("change_checks"), ["change"]);
}

#[test]
fn test_wb_gives_the_description_on_standard_input_to_draft_change_alone() {
    for kind in Kind::ALL {
        for operation in kind.operations() {
            let expected = if *operation == "draft_change" {
                Some("description")
            } else {
                None
            };
            assert_eq!(interface::stdin_of(operation), expected, "{}", operation);
        }
    }
}

#[test]
fn test_a_text_answer_takes_any_text() {
    for operation in ["issue_text", "change_text"] {
        for answer in ["The text.", "", "Two\n\nparagraphs."] {
            assert!(interface::in_shape(operation, answer), "{} {:?}", operation, answer);
        }
    }
}

#[test]
fn test_an_answer_for_a_person_is_text_that_is_not_empty() {
    for operation in ["issue_address", "change_address"] {
        assert!(interface::in_shape(operation, "Issue 1: a title\nopen\n\nThe text."));
        assert!(!interface::in_shape(operation, ""), "{}", operation);
        assert!(!interface::in_shape(operation, " \n "), "{}", operation);
    }
}

#[test]
fn test_change_of_branch_answers_a_number_or_nothing() {
    for answer in ["1", "42", ""] {
        assert!(interface::in_shape("change_of_branch", answer), "{:?}", answer);
    }
    for answer in ["12\n13", "abc", "-1", "01", "1.5", "#1", " 1"] {
        assert!(!interface::in_shape("change_of_branch", answer), "{:?}", answer);
    }
}

#[test]
fn test_draft_change_answers_one_address() {
    assert!(interface::in_shape(
        "draft_change",
        "https://fixture.example/example/project/changes/10"
    ));
    for answer in ["", "an address", "one\ntwo"] {
        assert!(!interface::in_shape("draft_change", answer), "{:?}", answer);
    }
}

#[test]
fn test_change_checks_answers_green_red_or_pending() {
    for answer in ["green", "red", "pending"] {
        assert!(interface::in_shape("change_checks", answer), "{:?}", answer);
    }
    for answer in ["passing", "Green", "", "green\nred", "\"green\""] {
        assert!(!interface::in_shape("change_checks", answer), "{:?}", answer);
    }
}

#[test]
fn test_the_shape_of_each_operation_is_said_in_words() {
    assert!(interface::shape("change_checks").contains("green"));
    assert!(interface::shape("change_of_branch").contains("number"));
    for kind in Kind::ALL {
        for operation in kind.operations() {
            assert!(!interface::shape(operation).is_empty(), "{}", operation);
        }
    }
}

#[test]
fn test_the_six_error_words() {
    let words: Vec<&str> = ErrorWord::ALL.iter().map(|word| word.word()).collect();
    assert_eq!(
        words,
        vec![
            "not_found",
            "no_access",
            "not_signed_in",
            "unreachable",
            "rate_limited",
            "refused"
        ]
    );
    for word in ErrorWord::ALL {
        assert_eq!(ErrorWord::from_word(word.word()), Some(word));
    }
    for other in ["pending", "otherwise", "Not_found", ""] {
        assert_eq!(ErrorWord::from_word(other), None, "{}", other);
    }
}

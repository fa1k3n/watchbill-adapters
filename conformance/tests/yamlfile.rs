//! The loader: plain values only, with the rules of `wb`'s; a fault names the file and the line.

mod common;

use conformance::yamlfile::{self, Node, Value};

/// The file is refused, and the message names it and is no panic.
fn refused(text: &str) -> String {
    match yamlfile::load_str("table.yml", text) {
        Ok(node) => panic!("the file was read: {:?}", node),
        Err(error) => {
            let message = error.to_string();
            assert!(message.contains("table.yml"), "{}", message);
            assert!(!message.contains("panicked"), "{}", message);
            message
        }
    }
}

fn read(text: &str) -> Node {
    match yamlfile::load_str("table.yml", text) {
        Ok(node) => node,
        Err(error) => panic!("the file was refused: {}", error),
    }
}

/// What the loader makes of `v: <written>` when a text is asked for.
fn text_of(written: &str) -> Result<String, String> {
    let node = read(&format!("v: {}\n", written));
    node.get("v").expect("v is there").text().map(str::to_string)
}

#[test]
fn test_a_plain_file_is_read_into_plain_values() {
    let node = read("a: 1\nb: [x, y]\nc:\n  d: text\n");
    let keys: Vec<&str> = node.table().unwrap().iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, vec!["a", "b", "c"]);
    assert_eq!(node.get("a").unwrap().whole().unwrap(), 1);
    let items: Vec<&str> = node
        .get("b")
        .unwrap()
        .list()
        .unwrap()
        .iter()
        .map(|item| item.text().unwrap())
        .collect();
    assert_eq!(items, vec!["x", "y"]);
    assert_eq!(node.get("c").unwrap().get("d").unwrap().text().unwrap(), "text");
    assert_eq!(node.get("c").unwrap().line, 3);
    assert!(node.get("e").is_none());
}

#[test]
fn test_a_file_is_read_from_its_path() {
    let folder = common::folder("yamlfile");
    let path = folder.write("table.yml", "a: text\n");
    let node = yamlfile::load(&path).unwrap();
    assert_eq!(node.get("a").unwrap().value, Value::Plain("text".to_string()));
}

#[test]
fn test_a_file_that_is_not_there_is_refused_naming_it() {
    let folder = common::folder("yamlfile");
    let path = folder.path.join("absent.yml");
    let message = yamlfile::load(&path).unwrap_err().to_string();
    assert!(message.contains("absent.yml"), "{}", message);
}

#[test]
fn test_a_key_written_twice_is_refused_with_its_line() {
    let message = refused("a: 1\nb: 2\na: 3\n");
    assert!(message.contains("line 3"), "{}", message);
    assert!(message.contains('a'), "{}", message);
}

#[test]
fn test_a_key_written_twice_in_a_nested_table_is_refused() {
    refused("a:\n  b: 1\n  b: 2\n");
}

#[test]
fn test_a_key_written_twice_in_a_table_inside_a_list_is_refused() {
    refused("a:\n  - b: 1\n    b: 2\n");
}

#[test]
fn test_a_key_written_once_plain_and_once_quoted_is_written_twice() {
    refused("a: 1\n\"a\": 2\n");
}

#[test]
fn test_the_same_key_in_two_tables_is_not_written_twice() {
    read("a:\n  b: 1\nc:\n  b: 2\n");
}

#[test]
fn test_a_tag_is_refused_with_its_line() {
    let message = refused("a: 1\nb: !!str 2\n");
    assert!(message.contains("line 2"), "{}", message);
    refused("a: !custom text\n");
    refused("a: !!set {x, y}\n");
}

#[test]
fn test_a_tag_on_a_list_or_a_table_is_refused() {
    refused("a: !!seq [x]\n");
    refused("a: !!map {b: c}\n");
}

#[test]
fn test_a_merge_key_is_refused_with_its_line() {
    let message = refused("a: 1\nb:\n  <<: {c: 2}\n");
    assert!(message.contains("line 3"), "{}", message);
}

#[test]
fn test_an_alias_is_refused_with_its_line() {
    let message = refused("a: &first 1\nb: *first\n");
    assert!(message.contains("line 1") || message.contains("line 2"), "{}", message);
}

#[test]
fn test_an_anchor_is_refused_also_when_no_alias_names_it() {
    let message = refused("a: 1\nb: &first 2\n");
    assert!(message.contains("line 2"), "{}", message);
}

#[test]
fn test_a_file_that_is_not_yaml_is_refused() {
    refused("a: [x, y\n");
}

#[test]
fn test_an_empty_file_is_refused() {
    refused("");
}

#[test]
fn test_a_file_whose_top_is_not_a_table_is_refused() {
    refused("- a\n- b\n");
    refused("text\n");
}

#[test]
fn test_a_file_of_two_documents_is_refused() {
    refused("a: 1\n---\nb: 2\n");
}

#[test]
fn test_a_text_written_plain_that_yaml_may_read_as_another_type_is_refused_asking_for_quotes() {
    for written in [
        "yes",
        "No",
        "on",
        "true",
        "null",
        "~",
        "1",
        "1.0",
        "1.10",
        "0x1F",
        "1e3",
        "2026-12-01",
        "",
    ] {
        let reason = text_of(written).expect_err(written);
        assert!(reason.contains("quotes"), "{}: {}", written, reason);
    }
}

#[test]
fn test_a_quoted_value_is_the_text_it_is() {
    for written in ["yes", "1", "1.0", "2026-12-01", ""] {
        assert_eq!(text_of(&format!("\"{}\"", written)).unwrap(), written);
        assert_eq!(text_of(&format!("'{}'", written)).unwrap(), written);
    }
}

#[test]
fn test_a_plain_value_no_version_reads_as_another_type_is_a_text() {
    for written in ["text", "owner/name", "--project", ".[].number", "not_found", "v1.0"] {
        assert_eq!(text_of(written).unwrap(), written);
    }
}

#[test]
fn test_a_block_text_is_a_text() {
    let node = read("a: >-\n  one\n  two\nb: |\n  one\n  two\n");
    assert_eq!(node.get("a").unwrap().text().unwrap(), "one two");
    assert_eq!(node.get("b").unwrap().text().unwrap(), "one\ntwo\n");
}

#[test]
fn test_a_whole_number_is_held_to_a_whole_number() {
    let node = read("a: 4\nb: \"4\"\nc: 4.0\nd: four\n");
    assert_eq!(node.get("a").unwrap().whole().unwrap(), 4);
    assert!(node.get("b").unwrap().whole().is_err());
    assert!(node.get("c").unwrap().whole().is_err());
    assert!(node.get("d").unwrap().whole().is_err());
}

#[test]
fn test_a_list_and_a_table_are_held_to_their_type() {
    let node = read("a: [x]\nb: {c: d}\ne: text\n");
    assert!(node.get("a").unwrap().list().is_ok());
    assert!(node.get("a").unwrap().table().is_err());
    assert!(node.get("a").unwrap().text().is_err());
    assert!(node.get("b").unwrap().table().is_ok());
    assert!(node.get("b").unwrap().list().is_err());
    assert!(node.get("e").unwrap().list().is_err());
    assert!(node.get("e").unwrap().table().is_err());
}

// The refusals of `wb`'s loader before it parses (`load_bytes` of fa1k3n/watchbill), and of its builder.

#[test]
fn test_a_tab_is_refused_with_its_line() {
    let message = refused("a: 1\nb:\t2\n");
    assert!(message.contains("line 2") && message.contains("tab"), "{}", message);
    let message = refused("a: \"x\ty\"\n");
    assert!(message.contains("tab"), "{}", message);
    refused("a:\n\t- x\n");
}

#[test]
fn test_a_character_yaml_does_not_allow_is_refused_naming_it() {
    let message = refused("a: 1\nb: x\u{7}y\n");
    assert!(message.contains("line 2") && message.contains("U+0007"), "{}", message);
    refused("a: \"\u{1b}[0m\"\n");
    refused("a: x\u{fffe}\n");
}

#[test]
fn test_a_line_break_of_one_version_of_yaml_alone_is_refused() {
    for c in ['\u{85}', '\u{2028}', '\u{2029}'] {
        let message = refused(&format!("a: 1\nb: x{}y\n", c));
        assert!(message.contains("line 2"), "{:?}: {}", c, message);
        assert!(message.contains(&format!("U+{:04X}", c as u32)), "{:?}: {}", c, message);
    }
}

#[test]
fn test_a_yaml_directive_other_than_version_1_is_refused_naming_it() {
    let message = refused("%YAML 2.0\n---\na: 1\n");
    assert!(message.contains("`2.0`"), "{}", message);
    refused("%YAML 3\n---\na: 1\n");
    assert_eq!(read("%YAML 1.2\n---\na: x\n").get("a").unwrap().text().unwrap(), "x");
    assert_eq!(read("%YAML 1.1\n---\na: x\n").get("a").unwrap().text().unwrap(), "x");
}

#[test]
fn test_a_document_end_before_the_document_is_refused() {
    let message = refused("...\na: 1\n");
    assert!(message.contains("line 1"), "{}", message);
    let message = refused("# a comment\n\n... \na: 1\n");
    assert!(message.contains("line 3"), "{}", message);
    refused("\u{feff}...\na: 1\n");
    read("a: 1\n...\n");
}

#[test]
fn test_an_empty_key_is_refused_with_its_line() {
    let message = refused("a: 1\n: x\n");
    assert!(message.contains("line 2") && message.contains("key"), "{}", message);
    refused("a: {: x}\n");
}

#[test]
fn test_a_date_no_calendar_has_is_refused_where_it_stands() {
    let message = refused("a: 1\nb: 2026-02-30\n");
    assert!(
        message.contains("line 2") && message.contains("2026-02-30"),
        "{}",
        message
    );
    refused("a: 2026-12-01 25:00:00\n");
}

#[test]
fn test_a_merge_key_written_plain_as_a_value_is_refused() {
    let message = refused("a: 1\nb: <<\n");
    assert!(message.contains("line 2"), "{}", message);
}

#[test]
fn test_a_number_in_base_sixty_is_refused_as_a_text_asking_for_quotes() {
    for written in ["1:20", "190:20:30.15", "-1:30", "1_0:20"] {
        let reason = text_of(written).expect_err(written);
        assert!(reason.contains("quotes"), "{}: {}", written, reason);
    }
}

#[test]
fn test_what_wbs_loader_reads_as_a_text_is_a_text() {
    for written in [
        "0b2",
        "0o9",
        "0xG",
        "1:99",
        "1:2:3:x",
        "2026-12-01x",
        "2026-1-1a",
        "1.2.3",
        "e3",
        "1e",
    ] {
        assert_eq!(text_of(written).as_deref(), Ok(written), "{}", written);
    }
}

#[test]
fn test_a_table_nested_a_hundred_deep_is_read_and_one_deeper_is_refused() {
    let nested = |depth: usize| format!("a: {}{}\n", "[".repeat(depth - 1), "]".repeat(depth - 1));
    read(&nested(100));
    let message = refused(&nested(101));
    assert!(message.contains("nested") && message.contains("100"), "{}", message);
}

#[test]
fn test_a_file_of_one_mebibyte_is_read_and_a_larger_one_is_refused() {
    let folder = common::folder("yamlfile");
    let cap = 1024 * 1024;
    let head = "a: text\n";
    let fill = |size: usize| format!("{}#{}\n", head, "x".repeat(size - head.len() - 2));
    let path = folder.write("cap.yml", &fill(cap));
    assert_eq!(std::fs::metadata(&path).unwrap().len(), cap as u64);
    yamlfile::load(&path).unwrap();
    let path = folder.write("over.yml", &fill(cap + 1));
    let message = yamlfile::load(&path).unwrap_err().to_string();
    assert!(message.contains("over.yml") && message.contains("1 MiB"), "{}", message);
}

#[test]
fn test_a_file_that_is_not_a_plain_file_is_refused_naming_it() {
    let folder = common::folder("yamlfile");
    let target = folder.write("table.yml", "a: text\n");
    let link = folder.path.join("link.yml");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let message = yamlfile::load(&link).unwrap_err().to_string();
    assert!(message.contains("link.yml") && message.contains("plain"), "{}", message);
    std::fs::create_dir_all(folder.path.join("folder.yml")).unwrap();
    let message = yamlfile::load(&folder.path.join("folder.yml")).unwrap_err().to_string();
    assert!(
        message.contains("folder.yml") && message.contains("plain"),
        "{}",
        message
    );
}

// A leading byte-order mark is not part of the file (#22, point 3).

const BOM: &str = "\u{feff}";

#[test]
fn test_a_leading_byte_order_mark_is_dropped() {
    let written = "a: 1\nb: [x, y]\nc:\n  d: text\n";
    let with = read(&format!("{}{}", BOM, written));
    assert_eq!(with, read(written));
    assert_eq!(with.get("a").unwrap().line, 1);
}

#[test]
fn test_a_leading_byte_order_mark_is_dropped_from_a_file_on_disk() {
    let folder = common::folder("yamlfile");
    let path = folder.write("table.yml", &format!("{}a: 1\n", BOM));
    let node = yamlfile::load(&path).unwrap();
    assert_eq!(node.get("a").unwrap().whole().unwrap(), 1);
}

#[test]
fn test_only_one_leading_byte_order_mark_is_dropped() {
    // The second is kept, as a character of the key.
    let node = read(&format!("{}{}a: 1\n", BOM, BOM));
    assert!(node.get("a").is_none());
    assert_eq!(node.get(&format!("{}a", BOM)).unwrap().whole().unwrap(), 1);
}

#[test]
fn test_a_byte_order_mark_in_the_middle_is_kept_as_text() {
    let node = read(&format!("a: 1\nb: x{}y\n", BOM));
    assert_eq!(node.get("b").unwrap().text().unwrap(), format!("x{}y", BOM));
}

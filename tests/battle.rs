use key_lines::{parse_line, parse_stdout, ParseError};

/// First falsifier: `world bandit` yields key `world` and value `bandit`.
#[test]
fn world_bandit_yields_key_world_value_bandit() {
    let line = parse_line("world bandit").unwrap();
    assert_eq!(line.key, "world");
    assert_eq!(line.value, "bandit");
}

/// A JSON object refuses.
#[test]
fn json_object_refuses() {
    assert_eq!(
        parse_line("{\"world\": \"bandit\"}"),
        Err(ParseError::Json)
    );
    assert_eq!(
        parse_stdout("{\n  \"world\": \"bandit\"\n}\n"),
        Err(ParseError::Json)
    );
}

#[test]
fn demo_keys_parse_as_first_space_lines() {
    let stdout = "\
world bandit
seed 1
sessions 20
evals 8
improved yes
";
    let lines = parse_stdout(stdout).unwrap();
    assert_eq!(lines[0].key, "world");
    assert_eq!(lines[0].value, "bandit");
    assert_eq!(lines[1].key, "seed");
    assert_eq!(lines[1].value, "1");
    assert_eq!(lines[4].key, "improved");
    assert_eq!(lines[4].value, "yes");
}

#[test]
fn value_keeps_later_spaces() {
    let line = parse_line("saved /tmp/mind file.dmnd").unwrap();
    assert_eq!(line.key, "saved");
    assert_eq!(line.value, "/tmp/mind file.dmnd");
}

#[test]
fn json_value_after_key_refuses() {
    assert_eq!(
        parse_line("world {\"name\":\"bandit\"}"),
        Err(ParseError::Json)
    );
}

#[test]
fn json_array_refuses() {
    assert_eq!(parse_stdout("[\"world bandit\"]\n"), Err(ParseError::Json));
}

#[test]
fn empty_stdout_refuses() {
    assert_eq!(parse_stdout(""), Err(ParseError::Empty));
    assert_eq!(parse_stdout("\n\n"), Err(ParseError::Empty));
}

#[test]
fn line_without_space_refuses() {
    assert_eq!(parse_line("world"), Err(ParseError::MissingSpace));
}

#[test]
fn worlds_command_line_parses() {
    let line = parse_line("world grid").unwrap();
    assert_eq!(line.key, "world");
    assert_eq!(line.value, "grid");
}

#[test]
fn does_not_parse_jsonl_dataset_rows() {
    assert_eq!(
        parse_line("{\"step\":1,\"reward\":0}"),
        Err(ParseError::Json)
    );
}

//! Text transforms (GOAL.md, M6): Base64 and URL encoding in both
//! directions, JSON formatting that keeps key order and numbers exactly.

use strax_core::{Transform, TransformError, apply_transform};

fn run(transform: Transform, text: &str) -> Result<String, TransformError> {
    apply_transform(transform, text, "  ", "\n")
}

fn base64(text: &str) -> String {
    run(Transform::Base64Encode, text).expect("encoding cannot fail")
}

fn from_base64(text: &str) -> Result<String, TransformError> {
    run(Transform::Base64Decode, text)
}

fn url(text: &str) -> String {
    run(Transform::UrlEncode, text).expect("encoding cannot fail")
}

fn from_url(text: &str) -> Result<String, TransformError> {
    run(Transform::UrlDecode, text)
}

fn json(text: &str) -> Result<String, TransformError> {
    run(Transform::FormatJson, text)
}

/// Line, column and expectation of a JSON error.
fn json_error(text: &str) -> (usize, usize, &'static str, Option<char>) {
    match json(text) {
        Err(TransformError::InvalidJson {
            line,
            column,
            expected,
            found,
            ..
        }) => (line, column, expected, found),
        other => panic!("expected a JSON error for {text:?}, got {other:?}"),
    }
}

const SAMPLES: [&str; 6] = [
    "",
    "Größe ✓",
    "emoji 😀 and 👍🏽",
    "line\r\nbreaks\nand\ttabs ",
    "?/+&=%#~*'()",
    "\u{0}control\u{1f}",
];

// Base64

#[test]
fn base64_encodes_the_rfc_4648_test_vectors() {
    let vectors = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];
    for (text, encoded) in vectors {
        assert_eq!(base64(text), encoded, "encoding {text:?}");
        assert_eq!(
            from_base64(encoded).as_deref(),
            Ok(text),
            "decoding {encoded:?}"
        );
    }
}

#[test]
fn base64_encodes_the_utf8_bytes_of_the_text() {
    assert_eq!(base64("Größe ✓"), "R3LDtsOfZSDinJM=");
    assert_eq!(base64("😀"), "8J+YgA==");
}

#[test]
fn base64_round_trip_gives_the_original_text() {
    for sample in SAMPLES {
        assert_eq!(from_base64(&base64(sample)).as_deref(), Ok(sample));
    }
}

#[test]
fn base64_decoding_accepts_the_url_safe_alphabet() {
    assert_eq!(from_base64("Pz8/fn5+").as_deref(), Ok("???~~~"));
    assert_eq!(from_base64("Pz8_fn5-").as_deref(), Ok("???~~~"));
}

#[test]
fn base64_decoding_accepts_missing_padding() {
    assert_eq!(from_base64("Zg").as_deref(), Ok("f"));
    assert_eq!(from_base64("Zm8").as_deref(), Ok("fo"));
    assert_eq!(from_base64("R3LDtsOfZSDinJM").as_deref(), Ok("Größe ✓"));
}

#[test]
fn base64_decoding_ignores_whitespace_and_line_breaks() {
    assert_eq!(from_base64(" Zm9v\r\nYmFy\n").as_deref(), Ok("foobar"));
    assert_eq!(from_base64("Zm 9v\tYg =\n=").as_deref(), Ok("foob"));
}

#[test]
fn base64_decoding_reports_the_char_index_of_an_invalid_character() {
    assert_eq!(
        from_base64("Zm9v!mFy"),
        Err(TransformError::InvalidBase64 {
            char_index: 4,
            ch: '!'
        })
    );
    assert_eq!(
        from_base64("Zm9vä"),
        Err(TransformError::InvalidBase64 {
            char_index: 4,
            ch: 'ä'
        })
    );
}

#[test]
fn base64_decoding_rejects_padding_in_the_wrong_place() {
    let invalid = |char_index, ch| Err(TransformError::InvalidBase64 { char_index, ch });
    assert_eq!(from_base64("Z==="), invalid(1, '='));
    assert_eq!(from_base64("Zm9v="), invalid(4, '='));
    assert_eq!(from_base64("Zg==="), invalid(4, '='));
    assert_eq!(from_base64("Zg==Zg=="), invalid(4, 'Z'));
}

#[test]
fn base64_decoding_reports_a_single_character_left_over() {
    assert_eq!(
        from_base64("Zm9vY"),
        Err(TransformError::IncompleteBase64 { char_index: 4 })
    );
}

#[test]
fn base64_decoding_reports_where_bytes_stop_being_utf8() {
    assert_eq!(
        from_base64("/w=="),
        Err(TransformError::NotUtf8 { char_index: 0 })
    );
    // "foo" and then the byte 0xFF, which comes from the fifth Base64
    // character; the line break before it counts as a character.
    assert_eq!(
        from_base64("Zm9v\n/w=="),
        Err(TransformError::NotUtf8 { char_index: 5 })
    );
}

// URL encoding

#[test]
fn url_encoding_keeps_the_characters_encode_uri_component_keeps() {
    let kept = "ABCXYZabcxyz0189-_.!~*'()";
    assert_eq!(url(kept), kept);
}

#[test]
fn url_encoding_escapes_reserved_characters_and_spaces() {
    assert_eq!(
        url(" +/?#&=%:@,;$"),
        "%20%2B%2F%3F%23%26%3D%25%3A%40%2C%3B%24"
    );
}

#[test]
fn url_encoding_escapes_every_utf8_byte_with_uppercase_hex() {
    assert_eq!(url("Größe ✓"), "Gr%C3%B6%C3%9Fe%20%E2%9C%93");
    assert_eq!(url("😀"), "%F0%9F%98%80");
}

#[test]
fn url_round_trip_gives_the_original_text() {
    for sample in SAMPLES {
        assert_eq!(from_url(&url(sample)).as_deref(), Ok(sample));
    }
}

#[test]
fn url_decoding_accepts_lowercase_hex() {
    assert_eq!(from_url("Gr%c3%b6%c3%9fe").as_deref(), Ok("Größe"));
}

#[test]
fn url_decoding_keeps_plus_signs() {
    assert_eq!(from_url("a+b%2Bc").as_deref(), Ok("a+b+c"));
}

#[test]
fn url_decoding_keeps_unescaped_text() {
    assert_eq!(from_url("Größe%20✓ ok").as_deref(), Ok("Größe ✓ ok"));
}

#[test]
fn url_decoding_reports_the_char_index_of_a_bad_escape() {
    let invalid = |char_index| Err(TransformError::InvalidPercentEscape { char_index });
    assert_eq!(from_url("100%"), invalid(3));
    assert_eq!(from_url("%G1"), invalid(0));
    assert_eq!(from_url("ä%2"), invalid(1));
    assert_eq!(from_url("a%%41"), invalid(1));
}

#[test]
fn url_decoding_reports_where_bytes_stop_being_utf8() {
    let not_utf8 = |char_index| Err(TransformError::NotUtf8 { char_index });
    assert_eq!(from_url("ab%FF"), not_utf8(2));
    assert_eq!(from_url("%C3"), not_utf8(0));
    assert_eq!(from_url("ö%C3%28"), not_utf8(1));
}

// JSON

#[test]
fn json_puts_one_value_per_line_with_the_indent_unit() {
    let formatted = json(r#"{"a":{"b":[1,{"c":null}]},"d":true}"#);
    let expected = r#"{
  "a": {
    "b": [
      1,
      {
        "c": null
      }
    ]
  },
  "d": true
}"#;
    assert_eq!(formatted.as_deref(), Ok(expected));
}

#[test]
fn json_keeps_numbers_exactly_as_written() {
    let numbers = [
        "1.0",
        "1e400",
        "-0",
        "12345678901234567890",
        "1E+2",
        "0.5e-3",
    ];
    let formatted = json(&format!("[{}]", numbers.join(",")));
    let expected = format!("[\n  {}\n]", numbers.join(",\n  "));
    assert_eq!(formatted, Ok(expected));
}

#[test]
fn json_keeps_the_key_order_and_duplicate_keys() {
    let formatted = json(r#"{"z":1,"a":2,"m":3,"a":4}"#);
    assert_eq!(
        formatted.as_deref(),
        Ok("{\n  \"z\": 1,\n  \"a\": 2,\n  \"m\": 3,\n  \"a\": 4\n}")
    );
}

#[test]
fn json_keeps_strings_with_escapes_exactly_as_written() {
    let source = r#"{"a\"b":"\u00e9\\n\/\t","ä":"Größe ✓ 😀"}"#;
    let expected = "{\n  \"a\\\"b\": \"\\u00e9\\\\n\\/\\t\",\n  \"ä\": \"Größe ✓ 😀\"\n}";
    assert_eq!(json(source).as_deref(), Ok(expected));
}

#[test]
fn json_keeps_empty_containers_on_one_line() {
    let formatted = json("{\"a\":{ },\"b\":[\n],\"c\":[{}]}");
    assert_eq!(
        formatted.as_deref(),
        Ok("{\n  \"a\": {},\n  \"b\": [],\n  \"c\": [\n    {}\n  ]\n}")
    );
    assert_eq!(json(" [ ] ").as_deref(), Ok("[]"));
}

#[test]
fn json_formats_a_lone_scalar_without_surrounding_whitespace() {
    assert_eq!(json(" \"x\" \n").as_deref(), Ok("\"x\""));
    assert_eq!(json("\t-12.5e3 ").as_deref(), Ok("-12.5e3"));
    assert_eq!(json("null").as_deref(), Ok("null"));
}

#[test]
fn json_uses_the_given_indent_unit_and_line_ending() {
    let formatted = apply_transform(Transform::FormatJson, "[1,[2]]", "\t", "\r\n");
    assert_eq!(
        formatted.as_deref(),
        Ok("[\r\n\t1,\r\n\t[\r\n\t\t2\r\n\t]\r\n]")
    );
}

#[test]
fn json_formatting_is_idempotent() {
    let once = json(r#"{"a":[1,2,{"b":[]}],"c":{"d":"e"}}"#).expect("valid JSON");
    assert_eq!(json(&once), Ok(once));
}

#[test]
fn json_reports_a_trailing_comma_with_line_and_column() {
    assert_eq!(
        json_error(r#"{"a":1,}"#),
        (1, 8, "a key in double quotes", Some('}'))
    );
    assert_eq!(json_error("[1,]"), (1, 4, "a value", Some(']')));
}

#[test]
fn json_reports_a_missing_comma_on_a_later_line() {
    let text = "{\n  \"a\": 1\n  \"b\": 2\n}";
    assert_eq!(json_error(text), (3, 3, "',' or '}'", Some('"')));
    assert_eq!(json_error("[\r\n1\r\n2]"), (3, 1, "',' or ']'", Some('2')));
}

#[test]
fn json_reports_a_missing_colon() {
    assert_eq!(json_error(r#"{"a" 1}"#), (1, 6, "':'", Some('1')));
}

#[test]
fn json_rejects_trailing_text() {
    assert_eq!(json_error("{} x"), (1, 4, "the end of the text", Some('x')));
    assert_eq!(
        json_error("[1] [2]"),
        (1, 5, "the end of the text", Some('['))
    );
}

#[test]
fn json_rejects_numbers_outside_the_grammar() {
    assert_eq!(
        json_error("01"),
        (1, 2, "no digit after a leading zero", Some('1'))
    );
    assert_eq!(json_error("[1.]"), (1, 4, "a digit after '.'", Some(']')));
    assert_eq!(json_error("1e"), (1, 3, "a digit in the exponent", None));
    assert_eq!(json_error("-"), (1, 2, "a digit after '-'", None));
    assert_eq!(json_error(".5"), (1, 1, "a value", Some('.')));
    assert_eq!(json_error("+1"), (1, 1, "a value", Some('+')));
}

#[test]
fn json_rejects_broken_strings() {
    assert_eq!(
        json_error("\"abc"),
        (1, 5, "'\"' to close the string", None)
    );
    assert_eq!(
        json_error("\"a\nb\""),
        (
            1,
            3,
            "an escape sequence instead of a control character",
            Some('\n')
        )
    );
    let (line, column, _, found) = json_error(r#""\x""#);
    assert_eq!((line, column, found), (1, 3, Some('x')));
    assert_eq!(
        json_error(r#""\u12G4""#),
        (1, 6, "four hex digits after \\u", Some('G'))
    );
    assert_eq!(
        json_error("{'a':1}"),
        (1, 2, "a key in double quotes or '}'", Some('\''))
    );
}

#[test]
fn json_rejects_misspelled_literals() {
    assert_eq!(json_error("tru"), (1, 1, "'true'", Some('t')));
    assert_eq!(json_error("[nul]"), (1, 2, "'null'", Some('n')));
    assert_eq!(json_error("True"), (1, 1, "a value", Some('T')));
}

#[test]
fn json_reports_empty_text_as_a_missing_value() {
    assert_eq!(json_error(""), (1, 1, "a value", None));
    assert_eq!(json_error(" \n "), (2, 2, "a value", None));
}

#[test]
fn json_columns_count_characters_not_bytes() {
    assert_eq!(json_error(r#"{"ä": x}"#), (1, 7, "a value", Some('x')));
}

#[test]
fn json_error_message_names_position_expectation_and_found_character() {
    let error = json("{\n  \"a\": 1\n  \"b\": 2\n}").expect_err("missing comma");
    assert_eq!(
        error.to_string(),
        "invalid JSON at line 3, column 3: expected ',' or '}', found '\"'"
    );
    let error = json("[1").expect_err("unclosed array");
    assert_eq!(
        error.to_string(),
        "invalid JSON at line 1, column 3: expected ',' or ']', found the end of the text"
    );
}

#[test]
fn errors_name_the_char_index_for_placing_the_cursor() {
    let error = json("[\n1\n2]").expect_err("missing comma");
    assert_eq!(error.char_index(), 4);
    let error = from_url("ä%2").expect_err("bad escape");
    assert_eq!(error.char_index(), 1);
}

#[test]
fn json_survives_deep_nesting_without_recursion() {
    // No indentation: with one, the output would grow with the square of
    // the depth.
    let depth = 100_000;
    let format = |text: &str| apply_transform(Transform::FormatJson, text, "", "\n");
    let text = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let formatted = format(&text).expect("valid JSON");
    assert_eq!(formatted.lines().count(), 2 * depth - 1);
    assert!(matches!(
        format(&"[".repeat(depth)),
        Err(TransformError::InvalidJson { column, found: None, .. }) if column == depth + 1
    ));
}

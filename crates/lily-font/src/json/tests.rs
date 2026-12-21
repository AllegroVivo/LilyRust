//! The JSON reader (D32).

use super::{Json, parse};
use crate::FontError;

fn number(n: f64) -> Json {
    Json::Number(n)
}

#[test]
fn values() {
    let text = r#"{"a": [1, -2.5, 3e2, 0, -0, 1.5E-3, 2e+1, true, false, null, "x"],
        "b": {}, "c": []}"#;
    let a = vec![
        number(1.0),
        number(-2.5),
        number(300.0),
        number(0.0),
        number(-0.0),
        number(0.0015),
        number(20.0),
        Json::Bool(true),
        Json::Bool(false),
        Json::Null,
        Json::String("x".into()),
    ];
    let expected = Json::Object(vec![
        ("a".into(), Json::Array(a)),
        ("b".into(), Json::Object(vec![])),
        ("c".into(), Json::Array(vec![])),
    ]);
    assert_eq!(parse(text), Ok(expected));
}

#[test]
fn nesting_and_whitespace() {
    let text = " \t\r\n[ [ 1 ,\n{ \"k\" :\t[ ] } ] ] \n";
    let inner = Json::Object(vec![("k".into(), Json::Array(vec![]))]);
    let expected = Json::Array(vec![Json::Array(vec![number(1.0), inner])]);
    assert_eq!(parse(text), Ok(expected));
}

#[test]
fn members() {
    let object = parse(r#"{"z": 1, "a": 2, "z": 3}"#).unwrap();
    let Json::Object(members) = &object else { panic!("an object") };
    let keys: Vec<_> = members.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["z", "a", "z"]);
    assert_eq!(object.get("a"), Some(&number(2.0)));
    assert_eq!(object.get("z"), Some(&number(1.0)));
    assert_eq!(object.get("q"), None);
    assert_eq!(number(1.0).get("a"), None);
}

#[test]
fn strings() {
    let text = r#""plain é \" \\ \/ \b \f \n \r \t \u00e9 \u2153 \uD834\uDD1E""#;
    let expected = "plain é \" \\ / \u{8} \u{c} \n \r \t é \u{2153} \u{1D11E}";
    assert_eq!(parse(text), Ok(Json::String(expected.into())));
}

#[test]
fn errors() {
    let cases = [
        ("", 1, 1, "expected a value"),
        ("[", 1, 2, "expected a value"),
        ("[1,]", 1, 4, "expected a value"),
        ("[1 2]", 1, 4, "expected ',' or ']'"),
        ("{", 1, 2, "expected a string"),
        (r#"{"a": 1,}"#, 1, 9, "expected a string"),
        (r#"{1: 2}"#, 1, 2, "expected a string"),
        (r#"{"a" 1}"#, 1, 6, "expected ':'"),
        (r#"{"a":"#, 1, 6, "expected a value"),
        (r#"{"a": 1 "b": 2}"#, 1, 9, "expected ',' or '}'"),
        ("01", 1, 2, "expected the end of the file"),
        ("[1]\n  x", 2, 3, "expected the end of the file"),
        ("1.", 1, 3, "expected a digit"),
        ("-", 1, 2, "expected a digit"),
        ("1e", 1, 3, "expected a digit"),
        ("1e+", 1, 4, "expected a digit"),
        (".5", 1, 1, "expected a value"),
        ("+1", 1, 1, "expected a value"),
        ("tru", 1, 1, "expected a value"),
        ("nul", 1, 1, "expected a value"),
        ("falsey", 1, 6, "expected the end of the file"),
        ("\"abc", 1, 5, "unterminated string"),
        ("\"abc\\", 1, 6, "unknown escape"),
        ("\"a\nb\"", 1, 3, "control character in a string"),
        (r#""\x""#, 1, 3, "unknown escape"),
        ("\"\\é\"", 1, 3, "unknown escape"),
        (r#""\u12""#, 1, 4, "expected four hex digits"),
        (r#""\u12G4""#, 1, 4, "expected four hex digits"),
        (r#""\ud834""#, 1, 8, "expected a low surrogate"),
        (r#""\ud834\u0041""#, 1, 14, "expected a low surrogate"),
        (r#""\udd1e""#, 1, 8, "lone low surrogate"),
        (r#"["é" x]"#, 1, 6, "expected ',' or ']'"),
    ];
    for (text, line, column, message) in cases {
        assert_eq!(parse(text), Err(FontError::Json { line, column, message }), "{text:?}");
    }
}

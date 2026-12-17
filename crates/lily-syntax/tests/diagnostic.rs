//! Diagnostic rendering. Each expected string is what LilyPond 2.24.4 printed for the
//! same input (copied from its stderr), so these tests pin us to its exact format.

use lily_syntax::{Diagnostic, Diagnostics, Severity, SourceMap, Span};

const VERSION: &str = "\\version \"2.24.0\"\n";
const UNKNOWN_FOO: &str = "unknown escaped string: `\\foo'";

/// Adds `text` to `map` as `name` and returns the span of the first `needle` in it.
fn span_of(map: &mut SourceMap, name: &str, text: &str, needle: &str) -> Span {
    let file = map.add(name, text);
    let start = text.find(needle).expect("needle not in text") as u32;
    Span {
        file,
        start,
        end: start + needle.len() as u32,
    }
}

/// Renders a single error at the first `needle` of `text`.
fn error_at(name: &str, text: &str, needle: &str, message: &str) -> String {
    let mut map = SourceMap::default();
    let span = span_of(&mut map, name, text, needle);
    let mut diags = Diagnostics::default();
    diags.error(span, message);
    diags.render(&map)
}

#[test]
fn quotes_the_line_split_at_the_column() {
    let text = format!("{VERSION}{{ c4 \\foo d }}\n");
    assert_eq!(
        error_at("a.ly", &text, "\\foo", UNKNOWN_FOO),
        "a.ly:2:6: error: unknown escaped string: `\\foo'\n\
         { c4 \n     \\foo d }\n"
    );
}

#[test]
fn multibyte_characters_indent_by_one_column_each() {
    let text = format!("{VERSION}{{ c4 \"éé\" \\foo d }}\n");
    assert_eq!(
        error_at("b.ly", &text, "\\foo", UNKNOWN_FOO),
        "b.ly:2:11: error: unknown escaped string: `\\foo'\n\
         { c4 \"éé\" \n          \\foo d }\n"
    );
}

#[test]
fn tabs_stay_raw_in_the_quote_and_expand_in_the_indent() {
    let text = format!("{VERSION}{{\tc4\t\\foo d }}\n");
    assert_eq!(
        error_at("c.ly", &text, "\\foo", UNKNOWN_FOO),
        "c.ly:2:17: error: unknown escaped string: `\\foo'\n\
         {\tc4\t\n                \\foo d }\n"
    );
}

#[test]
fn crlf_never_appears_in_the_quote() {
    let text = "\\version \"2.24.0\"\r\n{ c4\r\n  d \\foo e }\r\n";
    assert_eq!(
        error_at("d.ly", text, "\\foo", UNKNOWN_FOO),
        "d.ly:3:5: error: unknown escaped string: `\\foo'\n\
         \x20 d \n    \\foo e }\n"
    );
}

#[test]
fn column_1_quotes_an_empty_first_half() {
    let text = format!("{VERSION}\\foo\n{{ c4 }}\n");
    assert_eq!(
        error_at("e.ly", &text, "\\foo", UNKNOWN_FOO),
        "e.ly:2:1: error: unknown escaped string: `\\foo'\n\
         \n\\foo\n"
    );
}

#[test]
fn warnings() {
    let text = format!("{VERSION}{{ c4 d e | f g }}\n");
    let mut map = SourceMap::default();
    let span = span_of(&mut map, "j.ly", &text, "|");
    let mut diags = Diagnostics::default();
    diags.warning(span, "barcheck failed at: 3/4");
    assert_eq!(
        diags.render(&map),
        "j.ly:2:10: warning: barcheck failed at: 3/4\n\
         { c4 d e \n         | f g }\n"
    );
}

#[test]
fn without_a_span_only_severity_and_message() {
    let diag = Diagnostic {
        severity: Severity::Warning,
        span: None,
        message: "ignoring unsupported formats (pdf)".to_string(),
    };
    assert_eq!(
        diag.render(&SourceMap::default()),
        "warning: ignoring unsupported formats (pdf)\n"
    );
}

#[test]
fn sink_keeps_raise_order_and_tracks_errors() {
    let a_text = format!("{VERSION}{{ c4 \\foo d }}\n");
    let j_text = format!("{VERSION}{{ c4 d e | f g }}\n");
    let mut map = SourceMap::default();
    let foo = span_of(&mut map, "a.ly", &a_text, "\\foo");
    let bar = span_of(&mut map, "j.ly", &j_text, "|");

    let mut diags = Diagnostics::default();
    diags.warning(bar, "barcheck failed at: 3/4");
    assert!(!diags.has_errors());
    diags.error(foo, UNKNOWN_FOO);
    assert!(diags.has_errors());

    assert_eq!(diags.all().len(), 2);
    assert_eq!(diags.all()[0].severity, Severity::Warning);
    assert_eq!(
        diags.render(&map),
        "j.ly:2:10: warning: barcheck failed at: 3/4\n\
         { c4 d e \n         | f g }\n\
         a.ly:2:6: error: unknown escaped string: `\\foo'\n\
         { c4 \n     \\foo d }\n"
    );
}

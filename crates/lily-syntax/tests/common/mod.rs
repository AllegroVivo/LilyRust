//! Helpers shared by the integration tests.
#![allow(dead_code)] // Each test file uses its own subset.

pub mod views;

use std::fmt::Write;

use lily_syntax::{
    Builtins, Diagnostics, Parse, Severity, SourceMap, SyntaxElement, SyntaxNode, SyntaxToken,
    parse,
};

/// Parses `text` as `test.ly` with the builtin bindings. Returns the parse and its
/// diagnostics, one per line as `line:col: severity: message`.
///
/// Every parser test goes through here, so every input also checks that the tree holds
/// the input exactly.
pub fn parse_text(text: &str) -> (Parse, String) {
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let file = sources.file(id);
    let mut diagnostics = Diagnostics::default();
    let parse = parse(file, &mut Builtins::default(), &mut diagnostics);
    assert_eq!(parse.root().text(), text, "the tree must hold the whole input");

    let mut out = String::new();
    for diagnostic in diagnostics.all() {
        let pos = file.line_col(diagnostic.span.expect("parser diagnostics have spans").start);
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        writeln!(out, "{}:{}: {severity}: {}", pos.line, pos.col, diagnostic.message).unwrap();
    }
    (parse, out)
}

pub const FIXTURES: &[(&str, &str)] = &[
    ("m1", include_str!("../../../../tests/fixtures/m1.ly")),
    ("dots", include_str!("../../../../tests/fixtures/dots.ly")),
    ("stems", include_str!("../../../../tests/fixtures/stems.ly")),
    ("rests", include_str!("../../../../tests/fixtures/rests.ly")),
    ("time-3-4", include_str!("../../../../tests/fixtures/time-3-4.ly")),
    ("pickup", include_str!("../../../../tests/fixtures/pickup.ly")),
    ("time-2-2", include_str!("../../../../tests/fixtures/time-2-2.ly")),
];

/// Inputs with problems. The parser's snapshot of them is checked against LilyPond
/// 2.24.4; where we differ on purpose, D18 and D39 say why.
pub const PROBLEMS: &[&str] = &[
    // Syntax errors, with LilyPond's names for tokens.
    "{ c4 } }",
    "{ c4 >> }",
    "<< c4 { d4 >>",
    "{ c4 4/4 d4 }",
    "{ c4.5 }",
    "{ c . }",
    "{ c4*2. }",
    "{ c4*1.5 }",
    "{ c4 * 2 * }",
    "{ r'4 }",
    "{ r4 , }",
    "{ c4 8 , }",
    "{ c4 ! }",
    "{ c?!4 }",
    "{ r!4 }",
    "{ 4! }",
    "\\relative c'! { c }",
    "{ \\key c! \\major c }",
    "{ c!'4 }",
    "{ c ! ? '4 }",
    "{ c4 \\( }",
    "c4",
    "r4",
    "\\breve",
    "'",
    "*",
    "\"s\"",
    "}",
    "\\relative c' { c4 d",
    "{ << c4",
    // Bad tokens, reported in place.
    "{ d4 x4 y4 }",
    "{ c3 c0 c99999999999 }",
    "{ c4 , }",
    "{ c4 \\foo d4 }",
    "{ c4 \"s\" }",
    "{ c4 \"abc",
    "{ c4 %{ abc",
    "{ c4 #(foo",
    // Arguments.
    "{ \\clef }",
    "{ \\clef",
    "{ \\clef 4 c4 }",
    "{ \\clef c c4 }",
    "{ \\clef \\breve c4 }",
    "{ \\clef \\foo c4 }",
    "{ \\clef 2,2 c4 }",
    "{ \\bar 4 }",
    "\\relative \"x\"",
    "\\relative foo",
    "{ \\relative c'4' { d } }",
    "{ \\time \"x\" c4 }",
    "{ \\time 4 c4 }",
    "{ \\time 2,2 }",
    "{ \\time 2, }",
    "{ \\language 4 c4 }",
    "{ \\language c c4 }",
    "{ \\key g major c4 }",
    "{ \\key g \"major\" c4 }",
    "{ \\key g c'4 }",
    "{ \\key g4 \\major }",
    "{ \\key g \\foo c4 }",
    "{ \\key g \\Major c4 }",
    "{ \\key g \\breve c4 }",
    "{ \\key h \\major c4 }",
    "{ \\key \\major }",
    "{ \\key r \\major }",
    "{ \\key g }",
    "{ \\key }",
    "{ \\key g",
    "{ \\partial c'4 }",
    "{ \\partial 3 c'4 }",
    "{ \\partial treble }",
    "{ \\partial 3/4 c'4 }",
    "{ \\partial \\major }",
    "{ \\partial | }",
    "{ \\partial }",
    "{ \\partial",
    // Modes where they don't go.
    "\\major { c4 }",
    "{ \\minor c4 }",
    "<< \\minor c4 >>",
    "{ \\key c \\minor \\major c4 }",
    "{ \\clef \\major c4 }",
    "{ \\time \\major c4 }",
    "\\relative \\major",
    "\\relative c' \\major { c4 }",
    "{ c4*\\major d4 }",
    // \version
    "\\version foo",
    "\\version",
    // \language
    "\\language \"klingon\"",
    "\\language \"deutsch\" { c4 }",
    // Scheme, which is ignored for now.
    "#(set-global-staff-size 20)",
    "{ c4 #(foo) d4 }",
    "{ \\clef #\"bass\" c4 }",
    "\\relative #(ly:make-pitch 0 0) { c }",
];

/// The tree, one element per line, children indented two spaces: `Kind @start..end`,
/// and for tokens the text too (D7).
pub fn dump(node: &SyntaxNode) -> String {
    dump_with(node, |_| None)
}

/// Like [`dump`], with a note after each token that `note` has one for.
pub fn dump_with(node: &SyntaxNode, note: impl Fn(&SyntaxToken) -> Option<String>) -> String {
    let mut out = String::new();
    dump_node(node, 0, &note, &mut out);
    out
}

fn dump_node(
    node: &SyntaxNode,
    depth: usize,
    note: &impl Fn(&SyntaxToken) -> Option<String>,
    out: &mut String,
) {
    let span = node.span();
    let indent = depth * 2;
    writeln!(out, "{:indent$}{:?} @{}..{}", "", node.kind(), span.start, span.end).unwrap();
    for child in node.children_with_tokens() {
        match child {
            SyntaxElement::Node(child) => dump_node(&child, depth + 1, note, out),
            SyntaxElement::Token(token) => {
                let span = token.span();
                let indent = indent + 2;
                write!(
                    out,
                    "{:indent$}{:?} @{}..{} {:?}",
                    "",
                    token.kind(),
                    span.start,
                    span.end,
                    token.text()
                )
                .unwrap();
                if let Some(note) = note(&token) {
                    write!(out, " -> {note}").unwrap();
                }
                out.push('\n');
            }
        }
    }
}

//! Helpers shared by the integration tests.
#![allow(dead_code)] // Each test file uses its own subset.

pub mod sexp;

use std::fmt::Write;

use lily_core::{Layout, Music, lower, translate};
use lily_syntax::{Builtins, Diagnostics, Severity, SourceMap, parse};

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../../../tests/fixtures/", $name, ".ly")),
            include_str!(concat!("../../../../tests/fixtures/", $name, ".display.scm")),
        )
    };
}

/// Each fixture in `tests/fixtures`, and what LilyPond 2.24.4 prints for its music with
/// `\displayMusic`. To make a `.display.scm` file, put `\void \displayMusic ` in front of
/// the fixture's music, and keep what `lilypond -dno-print-pages` writes to stdout.
pub const FIXTURES: &[(&str, &str, &str)] = &[
    fixture!("m1"),
    fixture!("dots"),
    fixture!("stems"),
    fixture!("rests"),
    fixture!("time-3-4"),
    fixture!("pickup"),
    fixture!("time-2-2"),
    fixture!("spacing"),
    fixture!("key-modes"),
    fixture!("key-changes"),
    fixture!("accidental-marks"),
];

/// Parses and lowers `text` as `test.ly` with the builtin bindings. Returns the music
/// and every diagnostic, one per line as `line:col: severity: message`.
pub fn lower_text(text: &str) -> (Vec<Music>, String) {
    let (music, diagnostics, _) = run(text);
    (music, diagnostics)
}

/// Just the parser's diagnostics for `text`, in the same form.
pub fn parser_diagnostics(text: &str) -> String {
    run(text).2
}

/// Parses, lowers and translates `text` as `test.ly`, each score with `layout`. Returns
/// every diagnostic, in the same form.
pub fn translate_text(text: &str, layout: &Layout) -> String {
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let file = sources.file(id);
    let mut diagnostics = Diagnostics::default();
    let parse = parse(file, &mut Builtins::default(), &mut diagnostics);
    for music in lower(&parse, &mut diagnostics) {
        translate(&music, layout, &mut diagnostics);
    }
    render(file, &diagnostics)
}

fn run(text: &str) -> (Vec<Music>, String, String) {
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let file = sources.file(id);
    let mut diagnostics = Diagnostics::default();
    let parse = parse(file, &mut Builtins::default(), &mut diagnostics);
    let from_parser = render(file, &diagnostics);
    let music = lower(&parse, &mut diagnostics);
    (music, render(file, &diagnostics), from_parser)
}

fn render(file: &lily_syntax::SourceFile, diagnostics: &Diagnostics) -> String {
    let mut out = String::new();
    for diagnostic in diagnostics.all() {
        let pos = file.line_col(diagnostic.span.expect("these diagnostics have spans").start);
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        writeln!(out, "{}:{}: {severity}: {}", pos.line, pos.col, diagnostic.message).unwrap();
    }
    out
}

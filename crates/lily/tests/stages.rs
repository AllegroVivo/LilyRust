//! The stages run in LilyPond's order, and each is announced with the diagnostics of the
//! ones before it (D36).

use std::fmt::Write;

use lily_syntax::{Diagnostics, SourceMap};

/// Each stage `text` goes through, with the diagnostics since the last one, then how many
/// scores came out.
fn stages(text: &str) -> String {
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let mut diagnostics = Diagnostics::default();
    let (mut out, mut shown) = (String::new(), 0);
    let mut show = |out: &mut String, diagnostics: &Diagnostics| {
        for diagnostic in &diagnostics.all()[shown..] {
            writeln!(out, "    {}", diagnostic.message).unwrap();
        }
        shown = diagnostics.all().len();
    };
    let engravings = lily::engrave(sources.file(id), &mut diagnostics, |stage, diagnostics| {
        show(&mut out, diagnostics);
        writeln!(out, "{stage:?}").unwrap();
    });
    show(&mut out, &diagnostics);
    writeln!(out, "{} engraved", engravings.len()).unwrap();
    out
}

#[test]
fn each_score_goes_through_the_stages() {
    insta::assert_snapshot!(stages(r"{ c'2 | \foo cis'2 } { } { c'1 }"), @r"
    Parsing
        unknown escaped string: `\foo'
    Interpreting
        barcheck failed at: 1/2
    Preprocessing
        accidentals aren't drawn yet
    Interpreting
        skipping zero-duration score
        to suppress this, consider adding a spacer rest
    Interpreting
    Preprocessing
    2 engraved
    ");
}

#[test]
fn a_file_without_music_is_only_parsed() {
    insta::assert_snapshot!(stages(r#"\version "2.24.0""#), @"
    Parsing
    0 engraved
    ");
}

//! Typed view tests (D19). Snapshots go through the view printer in `common::views`,
//! which reads the tree only through views.

mod common;

use common::views::views;
use common::{FIXTURES, PROBLEMS, parse_text};
use lily_syntax::ast::{self, Argument, AstNode, Item, Music};
use lily_syntax::{NodeKind, Parse, SyntaxNode};

/// The views, then the diagnostics.
fn check(text: &str) -> String {
    let (parse, diagnostics) = parse_text(text);
    format!("{}{diagnostics}", views(&parse))
}

fn file(parse: &Parse) -> ast::File {
    ast::File::cast(parse.root().clone()).expect("the root is a File")
}

#[test]
fn fixtures() {
    for &(name, text) in FIXTURES {
        let (parse, diagnostics) = parse_text(text);
        assert_eq!(diagnostics, "", "fixture {name}");
        insta::assert_snapshot!(name, views(&parse));
    }
}

#[test]
fn durations() {
    insta::assert_snapshot!(
        check("{ c4 c2. c\\breve c\\longa.. c4*3/2*2 c1*99999999999 c4*1/0 8 c3 }"),
        @r"
    File @0..64
      Sequential @0..64
        Note @2..4
          Pitch @2..3 c = step 0, alter 0/1, octave 0
          Duration @3..4 4 = log 2
        Note @5..8
          Pitch @5..6 c = step 0, alter 0/1, octave 0
          Duration @6..8 2. = log 1, dots 1
        Note @9..16
          Pitch @9..10 c = step 0, alter 0/1, octave 0
          Duration @10..16 \breve = log -1
        Note @17..26
          Pitch @17..18 c = step 0, alter 0/1, octave 0
          Duration @18..26 \longa.. = log -2, dots 2
        Note @27..35
          Pitch @27..28 c = step 0, alter 0/1, octave 0
          Duration @28..35 4*3/2*2 = log 2, times 3/2, times 2/1
        Note @36..50
          Pitch @36..37 c = step 0, alter 0/1, octave 0
          Duration @37..50 1*99999999999 = log 0, times too big
        Note @51..57
          Pitch @51..52 c = step 0, alter 0/1, octave 0
          Duration @52..57 4*1/0 = log 2, times 1/0
        Note @58..59
          Duration @58..59 8 = log 3
        Note @60..62
          Pitch @60..61 c = step 0, alter 0/1, octave 0
          Duration @61..62 3 = no log
    1:62: error: not a duration
    "
    );
}

#[test]
fn pitches() {
    insta::assert_snapshot!(
        check("{ c'' d, eis' bes,, \\language \"english\" cs' bf e-flat }"),
        @r#"
    File @0..55
      Sequential @0..55
        Note @2..5
          Pitch @2..5 c'' = step 0, alter 0/1, octave 2
        Note @6..8
          Pitch @6..8 d, = step 1, alter 0/1, octave -1
        Note @9..13
          Pitch @9..13 eis' = step 2, alter 1/2, octave 1
        Note @14..19
          Pitch @14..19 bes,, = step 6, alter -1/2, octave -2
        Call @20..39 \language (language)
          String @30..39 "english"
        Note @40..43
          Pitch @40..43 cs' = step 0, alter 1/2, octave 1
        Note @44..46
          Pitch @44..46 bf = step 6, alter -1/2, octave 0
        Note @47..53
          Pitch @47..53 e-flat = step 2, alter -1/2, octave 0
    "#
    );
}

#[test]
fn calls() {
    insta::assert_snapshot!(
        check("\\relative c' { \\time 2,2 3/4 \\clef bass \\bar \"|.\" \\language \"english\" \\time 99999999999/4 }"),
        @r#"
    File @0..91
      Call @0..91 \relative (pitch?, music)
        Pitch @10..12 c' = step 0, alter 0/1, octave 1
        Sequential @13..91
          Call @15..28 \time (number list?, fraction)
            NumberList @21..24 2, 2
            Fraction @25..28 3/4
          Call @29..39 \clef (string)
            String @35..39 "bass"
          Call @40..49 \bar (string)
            String @45..49 "|."
          Call @50..69 \language (language)
            String @60..69 "english"
          Call @70..89 \time (number list?, fraction)
            Fraction @76..89 too big
    "#
    );
}

#[test]
fn errors_and_scheme_keep_their_place() {
    insta::assert_snapshot!(
        check("{ c4 \\foo #(x) d4 x4 c'4' } \\clef 4 \\relative \"x\" \\version"),
        @r##"
    File @0..58
      Sequential @0..27
        Note @2..4
          Pitch @2..3 c = step 0, alter 0/1, octave 0
          Duration @3..4 4 = log 2
        Error @5..9 "\\foo"
        Scheme @10..14 "#(x)"
        Note @15..17
          Pitch @15..16 d = step 1, alter 0/1, octave 0
          Duration @16..17 4 = log 2
        Note @18..20
          Pitch @18..19 x = no note name, octave 0
          Duration @19..20 4 = log 2
        Note @21..25
          Pitch @21..23 c' = step 0, alter 0/1, octave 1
          Duration @23..24 4 = log 2
      Call @28..35 \clef (string)
        Error @34..35 "4"
      Call @36..49 \relative (pitch?, music)
        Error @46..49 "\"x\""
      Version @50..58 no value
    1:6: error: unknown escaped string: `\foo'
    1:11: warning: Scheme is not supported yet, ignoring this expression
    1:19: error: not a note name: x
    1:25: error: octave marks must precede duration
    1:35: error: wrong type for argument 1.  Expecting string, found 4
    1:47: error: wrong type for argument 2.  Expecting music, found "x"
    1:59: error: quoted string expected after \version
    "##
    );
}

#[test]
fn modes() {
    insta::assert_snapshot!(
        check("{ \\key bes, \\dorian \\key g \\lydian \\key g major }"),
        @r#"
    File @0..49
      Sequential @0..49
        Call @2..19 \key (pitch, mode)
          Pitch @7..11 bes, = step 6, alter -1/2, octave -1
          Mode @12..19 0 0 -1/2 0 0 0 -1/2
        Call @20..34 \key (pitch, mode)
          Pitch @25..26 g = step 4, alter 0/1, octave 0
          Mode @27..34 0 0 0 1/2 0 0 0
        Call @35..47 \key (pitch, mode)
          Pitch @40..41 g = step 4, alter 0/1, octave 0
          Error @42..47 "major"
    1:43: error: wrong type for argument 2.  Expecting mode such as \major, found "major"
    "#
    );
}

#[test]
fn version_is_an_item_anywhere() {
    insta::assert_snapshot!(check("\\version \"2.24.0\" { \\version \"2.24.0\" c4 }"), @r#"
    File @0..42
      Version @0..17 "2.24.0"
      Sequential @18..42
        Version @20..37 "2.24.0"
        Note @38..40
          Pitch @38..39 c = step 0, alter 0/1, octave 0
          Duration @39..40 4 = log 2
    "#);
}

#[test]
fn string_values_decode_lilypond_escapes() {
    // As LilyPond 2.24.4 shows them through `\displayScheme` (D19).
    let cases = [
        (r#""plain""#, "plain"),
        (r#""quote\"inside""#, "quote\"inside"),
        (r#""back\\slash""#, "back\\slash"),
        (r#""new\nline""#, "new\nline"),
        (r#""tab\tchar""#, "tab\tchar"),
        (r#""apos\'char""#, "apos'char"),
        (r#""bell\achar""#, "bell\\achar"),
        (r#""c\\\"d""#, "c\\\"d"),
        ("\"a\\\nb\"", "a\\\nb"),
        (r#""e\é""#, "e\\é"),
        ("\"multi\nline\"", "multi\nline"),
        ("treble", "treble"),
    ];
    for (written, expected) in cases {
        assert_eq!(bar_value(written), expected, "for {written}");
    }
    // Before any other printable ASCII character, the backslash stays.
    for c in (b'!'..=b'~').map(char::from).filter(|c| !"\"\\nt'".contains(*c)) {
        assert_eq!(bar_value(&format!("\"<\\{c}>\"")), format!("<\\{c}>"), "for \\{c}");
    }
}

/// The value of the string argument in `\bar <written>`.
fn bar_value(written: &str) -> String {
    let (parse, diagnostics) = parse_text(&format!("\\bar {written}"));
    assert_eq!(diagnostics, "", "for {written}");
    let Some(Item::Music(Music::Call(call))) = file(&parse).items().next() else {
        panic!("no call in {written}");
    };
    let Some(Argument::String(string)) = call.arguments().next() else {
        panic!("no string argument in {written}");
    };
    string.value().expect("a string has a value")
}

#[test]
fn items_and_arguments_leave_nothing_out() {
    let inputs = FIXTURES.iter().map(|&(_, text)| text).chain(PROBLEMS.iter().copied());
    for input in inputs {
        let (parse, _) = parse_text(input);
        check_children(parse.root(), input);
    }
}

/// Checks that the views of `node` and everything in it yield every child node.
fn check_children(node: &SyntaxNode, input: &str) {
    let viewed = match node.kind() {
        NodeKind::File => ast::File::cast(node.clone()).map(|v| v.items().count()),
        NodeKind::Sequential => ast::Sequential::cast(node.clone()).map(|v| v.items().count()),
        NodeKind::Simultaneous => {
            ast::Simultaneous::cast(node.clone()).map(|v| v.items().count())
        },
        NodeKind::Call => ast::Call::cast(node.clone()).map(|v| v.arguments().count()),
        _ => None,
    };
    if let Some(viewed) = viewed {
        assert_eq!(viewed, node.children().count(), "{node:?} in {input:?}");
    }
    for child in node.children() {
        check_children(&child, input);
    }
}

#[test]
fn cast_checks_the_kind() {
    let (parse, _) = parse_text("\\version \"2.24.0\" \\relative c' { d4 }");
    let root = parse.root().clone();
    assert!(ast::File::cast(root.clone()).is_some());
    assert!(ast::Note::cast(root.clone()).is_none());
    assert!(Item::cast(root.clone()).is_none());

    let [version, call]: [SyntaxNode; 2] = root.children().collect::<Vec<_>>().try_into().unwrap();
    assert!(matches!(Item::cast(version.clone()), Some(Item::Version(_))));
    assert!(Music::cast(version.clone()).is_none());
    assert!(matches!(Item::cast(call.clone()), Some(Item::Music(Music::Call(_)))));

    let arguments: Vec<_> = ast::Call::cast(call.clone()).unwrap().arguments().collect();
    assert!(matches!(
        arguments[..],
        [Argument::Pitch(_), Argument::Music(Music::Sequential(_))]
    ));
    // A pitch can be an argument, but it isn't music.
    assert!(Music::cast(arguments[0].syntax().clone()).is_none());
    // `syntax` gives back the node that was cast.
    let spans: Vec<_> = call.children().map(|child| child.span()).collect();
    let viewed: Vec<_> = arguments.iter().map(|a| a.syntax().span()).collect();
    assert_eq!(viewed, spans);
}

#[test]
fn views_are_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Item>();
    assert_send_sync::<Argument>();
}

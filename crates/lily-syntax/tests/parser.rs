//! Parser tests. Messages and positions come from probing LilyPond 2.24.4 (see
//! docs/decisions.md, D15 and D18), and so do the inputs it accepts.

mod common;

use std::fmt::Write;

use common::views::alterations;
use common::{FIXTURES, PROBLEMS, parse_text};
use lily_syntax::{Binding, Parse, Resolution};

/// The tree, with what each resolved token was resolved to.
fn dump(parse: &Parse) -> String {
    common::dump_with(parse.root(), |token| {
        parse.resolution(token).map(|resolution| match resolution {
            Resolution::NoteName(name) => {
                let alteration = name.alteration;
                format!("NoteName({}, {}/{})", name.step, alteration.num(), alteration.den())
            },
            Resolution::Binding(Binding::Duration { log }) => format!("Duration({log})"),
            Resolution::Binding(Binding::Function { .. }) => "Function".into(),
            Resolution::Binding(Binding::Language) => "Language".into(),
            Resolution::Binding(Binding::Mode { alterations: mode }) => {
                format!("Mode({})", alterations(*mode))
            },
        })
    })
}

/// The tree, then the diagnostics.
fn check(text: &str) -> String {
    let (parse, diagnostics) = parse_text(text);
    format!("{}{diagnostics}", dump(&parse))
}

#[test]
fn fixtures() {
    for &(name, text) in FIXTURES {
        let (parse, diagnostics) = parse_text(text);
        assert_eq!(diagnostics, "", "fixture {name}");
        insta::assert_snapshot!(name, dump(&parse));
    }
}

#[test]
fn problems() {
    let mut out = String::new();
    for input in PROBLEMS {
        let (_, diagnostics) = parse_text(input);
        assert_ne!(diagnostics, "", "no diagnostics for {input:?}");
        writeln!(out, "{input}").unwrap();
        for line in diagnostics.lines() {
            writeln!(out, "  {line}").unwrap();
        }
    }
    insta::assert_snapshot!(out);
}

#[test]
fn lone_durations_are_notes_without_pitches() {
    insta::assert_snapshot!(check("{ c'4 8 \\breve. }"), @r#"
    File @0..17
      Sequential @0..17
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Note @2..5
          Pitch @2..4
            Word @2..3 "c" -> NoteName(0, 0/1)
            Quote @3..4 "'"
          Duration @4..5
            Unsigned @4..5 "4"
        Whitespace @5..6 " "
        Note @6..7
          Duration @6..7
            Unsigned @6..7 "8"
        Whitespace @7..8 " "
        Note @8..15
          Duration @8..15
            EscapedWord @8..14 "\\breve" -> Duration(-1)
            Dot @14..15 "."
        Whitespace @15..16 " "
        RBrace @16..17 "}"
    "#);
}

#[test]
fn durations() {
    insta::assert_snapshot!(check("{ c4.. c2*3/2 c1*2*3 c4 . }"), @r#"
    File @0..27
      Sequential @0..27
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Note @2..6
          Pitch @2..3
            Word @2..3 "c" -> NoteName(0, 0/1)
          Duration @3..6
            Unsigned @3..4 "4"
            Dot @4..5 "."
            Dot @5..6 "."
        Whitespace @6..7 " "
        Note @7..13
          Pitch @7..8
            Word @7..8 "c" -> NoteName(0, 0/1)
          Duration @8..13
            Unsigned @8..9 "2"
            Star @9..10 "*"
            Fraction @10..13 "3/2"
        Whitespace @13..14 " "
        Note @14..20
          Pitch @14..15
            Word @14..15 "c" -> NoteName(0, 0/1)
          Duration @15..20
            Unsigned @15..16 "1"
            Star @16..17 "*"
            Unsigned @17..18 "2"
            Star @18..19 "*"
            Unsigned @19..20 "3"
        Whitespace @20..21 " "
        Note @21..25
          Pitch @21..22
            Word @21..22 "c" -> NoteName(0, 0/1)
          Duration @22..25
            Unsigned @22..23 "4"
            Whitespace @23..24 " "
            Dot @24..25 "."
        Whitespace @25..26 " "
        RBrace @26..27 "}"
    "#);
}

/// `!` comes before `?`, and both before the duration.
#[test]
fn accidental_marks() {
    insta::assert_snapshot!(check("{ c'!4 c ? 8 c!? }"), @r#"
    File @0..18
      Sequential @0..18
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Note @2..6
          Pitch @2..4
            Word @2..3 "c" -> NoteName(0, 0/1)
            Quote @3..4 "'"
          Exclamation @4..5 "!"
          Duration @5..6
            Unsigned @5..6 "4"
        Whitespace @6..7 " "
        Note @7..12
          Pitch @7..8
            Word @7..8 "c" -> NoteName(0, 0/1)
          Whitespace @8..9 " "
          Question @9..10 "?"
          Whitespace @10..11 " "
          Duration @11..12
            Unsigned @11..12 "8"
        Whitespace @12..13 " "
        Note @13..16
          Pitch @13..14
            Word @13..14 "c" -> NoteName(0, 0/1)
          Exclamation @14..15 "!"
          Question @15..16 "?"
        Whitespace @16..17 " "
        RBrace @17..18 "}"
    "#);
}

/// LilyPond cancels them out too, but says nothing about it.
#[test]
fn repeated_accidental_marks() {
    let mut out = String::new();
    for text in ["{ c!! }", "{ c!!! }", "{ c?? }", "{ c!??4 }", "{ c!!!! }"] {
        let (parse, diagnostics) = parse_text(text);
        write!(out, "{}{diagnostics}", common::views::views(&parse)).unwrap();
    }
    insta::assert_snapshot!(out, @"
    File @0..7
      Sequential @0..7
        Note @2..5
          Pitch @2..3 c = step 0, alter 0/1, octave 0
    1:5: warning: this `!' cancels out the `!' before it
    File @0..8
      Sequential @0..8
        Note @2..6 forced
          Pitch @2..3 c = step 0, alter 0/1, octave 0
    1:5: warning: this `!' cancels out the `!' before it
    File @0..7
      Sequential @0..7
        Note @2..5
          Pitch @2..3 c = step 0, alter 0/1, octave 0
    1:5: warning: this `?' cancels out the `?' before it
    File @0..9
      Sequential @0..9
        Note @2..7 forced
          Pitch @2..3 c = step 0, alter 0/1, octave 0
          Duration @6..7 4 = log 2
    1:6: warning: this `?' cancels out the `?' before it
    File @0..9
      Sequential @0..9
        Note @2..7
          Pitch @2..3 c = step 0, alter 0/1, octave 0
    1:5: warning: this `!' cancels out the `!' before it
    1:7: warning: this `!' cancels out the `!' before it
    ");
}

#[test]
fn rests_skips_and_bar_checks() {
    insta::assert_snapshot!(check("<< r4 s2. | r >>"), @r#"
    File @0..16
      Simultaneous @0..16
        DoubleAngleOpen @0..2 "<<"
        Whitespace @2..3 " "
        Rest @3..5
          Word @3..4 "r"
          Duration @4..5
            Unsigned @4..5 "4"
        Whitespace @5..6 " "
        Skip @6..9
          Word @6..7 "s"
          Duration @7..9
            Unsigned @7..8 "2"
            Dot @8..9 "."
        Whitespace @9..10 " "
        BarCheck @10..11
          Pipe @10..11 "|"
        Whitespace @11..12 " "
        Rest @12..13
          Word @12..13 "r"
        Whitespace @13..14 " "
        DoubleAngleClose @14..16 ">>"
    "#);
}

#[test]
fn relative_takes_a_start_pitch() {
    insta::assert_snapshot!(check("\\relative c'' { c }"), @r#"
    File @0..19
      Call @0..19
        EscapedWord @0..9 "\\relative" -> Function
        Whitespace @9..10 " "
        Pitch @10..13
          Word @10..11 "c" -> NoteName(0, 0/1)
          Quote @11..12 "'"
          Quote @12..13 "'"
        Whitespace @13..14 " "
        Sequential @14..19
          LBrace @14..15 "{"
          Whitespace @15..16 " "
          Note @16..17
            Pitch @16..17
              Word @16..17 "c" -> NoteName(0, 0/1)
          Whitespace @17..18 " "
          RBrace @18..19 "}"
    "#);
}

#[test]
fn a_duration_after_the_start_pitch_is_the_music() {
    // As in LilyPond, `c'` is the start pitch, the lone `4` is the music, and `{ d }` comes
    // after the call.
    insta::assert_snapshot!(check("\\relative c'4 { d }"), @r#"
    File @0..19
      Call @0..13
        EscapedWord @0..9 "\\relative" -> Function
        Whitespace @9..10 " "
        Pitch @10..12
          Word @10..11 "c" -> NoteName(0, 0/1)
          Quote @11..12 "'"
        Note @12..13
          Duration @12..13
            Unsigned @12..13 "4"
      Whitespace @13..14 " "
      Sequential @14..19
        LBrace @14..15 "{"
        Whitespace @15..16 " "
        Note @16..17
          Pitch @16..17
            Word @16..17 "d" -> NoteName(1, 0/1)
        Whitespace @17..18 " "
        RBrace @18..19 "}"
    "#);
}

#[test]
fn time_takes_an_optional_number_list() {
    insta::assert_snapshot!(check("{ \\time 2,2,3 7/8 \\time 3/4 }"), @r#"
    File @0..29
      Sequential @0..29
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Call @2..17
          EscapedWord @2..7 "\\time" -> Function
          Whitespace @7..8 " "
          NumberList @8..13
            Unsigned @8..9 "2"
            Comma @9..10 ","
            Unsigned @10..11 "2"
            Comma @11..12 ","
            Unsigned @12..13 "3"
          Whitespace @13..14 " "
          Fraction @14..17
            Fraction @14..17 "7/8"
        Whitespace @17..18 " "
        Call @18..27
          EscapedWord @18..23 "\\time" -> Function
          Whitespace @23..24 " "
          Fraction @24..27
            Fraction @24..27 "3/4"
        Whitespace @27..28 " "
        RBrace @28..29 "}"
    "#);
}

#[test]
fn string_arguments_are_strings_or_bare_words() {
    insta::assert_snapshot!(check("{ \\clef treble \\bar \"|.\" }"), @r#"
    File @0..26
      Sequential @0..26
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Call @2..14
          EscapedWord @2..7 "\\clef" -> Function
          Whitespace @7..8 " "
          String @8..14
            Word @8..14 "treble"
        Whitespace @14..15 " "
        Call @15..24
          EscapedWord @15..19 "\\bar" -> Function
          Whitespace @19..20 " "
          String @20..24
            String @20..24 "\"|.\""
        Whitespace @24..25 " "
        RBrace @25..26 "}"
    "#);
}

#[test]
fn key_takes_a_pitch_and_a_mode() {
    insta::assert_snapshot!(check("{ \\key fis'' \\minor }"), @r#"
    File @0..21
      Sequential @0..21
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Call @2..19
          EscapedWord @2..6 "\\key" -> Function
          Whitespace @6..7 " "
          Pitch @7..12
            Word @7..10 "fis" -> NoteName(3, 1/2)
            Quote @10..11 "'"
            Quote @11..12 "'"
          Whitespace @12..13 " "
          Mode @13..19
            EscapedWord @13..19 "\\minor" -> Mode(0 0 -1/2 0 0 -1/2 -1/2)
        Whitespace @19..20 " "
        RBrace @20..21 "}"
    "#);
}

/// A mode on its own isn't music. LilyPond skips it with the same warning (D39).
#[test]
fn a_mode_where_music_goes_is_ignored() {
    insta::assert_snapshot!(check("{ \\major c }"), @r#"
    File @0..12
      Sequential @0..12
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Error @2..8
          EscapedWord @2..8 "\\major"
        Whitespace @8..9 " "
        Note @9..10
          Pitch @9..10
            Word @9..10 "c" -> NoteName(0, 0/1)
        Whitespace @10..11 " "
        RBrace @11..12 "}"
    1:3: warning: Ignoring non-music expression
    "#);
}

#[test]
fn an_argument_of_the_wrong_type_is_kept_in_an_error_node() {
    insta::assert_snapshot!(check("{ \\clef { c4 } d4 }"), @r#"
    File @0..19
      Sequential @0..19
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Call @2..14
          EscapedWord @2..7 "\\clef" -> Function
          Whitespace @7..8 " "
          Error @8..14
            Sequential @8..14
              LBrace @8..9 "{"
              Whitespace @9..10 " "
              Note @10..12
                Pitch @10..11
                  Word @10..11 "c" -> NoteName(0, 0/1)
                Duration @11..12
                  Unsigned @11..12 "4"
              Whitespace @12..13 " "
              RBrace @13..14 "}"
        Whitespace @14..15 " "
        Note @15..17
          Pitch @15..16
            Word @15..16 "d" -> NoteName(1, 0/1)
          Duration @16..17
            Unsigned @16..17 "4"
        Whitespace @17..18 " "
        RBrace @18..19 "}"
    1:9: error: wrong type for argument 1.  Expecting string, found { c4 }
    "#);
}

#[test]
fn scheme_never_fills_an_optional_parameter() {
    // We can't tell what type Scheme gives, so it goes to the music parameter, and
    // `{ c }` comes after the call. LilyPond would take it as the start pitch.
    insta::assert_snapshot!(check("\\relative #(ly:make-pitch 0 0) { c }"), @r##"
    File @0..36
      Call @0..30
        EscapedWord @0..9 "\\relative" -> Function
        Whitespace @9..10 " "
        Scheme @10..30
          HashScheme @10..30 "#(ly:make-pitch 0 0)"
      Whitespace @30..31 " "
      Sequential @31..36
        LBrace @31..32 "{"
        Whitespace @32..33 " "
        Note @33..34
          Pitch @33..34
            Word @33..34 "c" -> NoteName(0, 0/1)
        Whitespace @34..35 " "
        RBrace @35..36 "}"
    1:11: warning: Scheme is not supported yet, ignoring this expression
    "##);
}

#[test]
fn language_switches_at_once() {
    // Dutch es is E flat, English es is E sharp.
    insta::assert_snapshot!(
        check("{ es4 \\language \"english\" es4 \\language nederlands es4 }"),
        @r#"
    File @0..56
      Sequential @0..56
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Note @2..5
          Pitch @2..4
            Word @2..4 "es" -> NoteName(2, -1/2)
          Duration @4..5
            Unsigned @4..5 "4"
        Whitespace @5..6 " "
        Call @6..25
          EscapedWord @6..15 "\\language" -> Language
          Whitespace @15..16 " "
          String @16..25
            String @16..25 "\"english\""
        Whitespace @25..26 " "
        Note @26..29
          Pitch @26..28
            Word @26..28 "es" -> NoteName(2, 1/2)
          Duration @28..29
            Unsigned @28..29 "4"
        Whitespace @29..30 " "
        Call @30..50
          EscapedWord @30..39 "\\language" -> Language
          Whitespace @39..40 " "
          String @40..50
            Word @40..50 "nederlands"
        Whitespace @50..51 " "
        Note @51..54
          Pitch @51..53
            Word @51..53 "es" -> NoteName(2, -1/2)
          Duration @53..54
            Unsigned @53..54 "4"
        Whitespace @54..55 " "
        RBrace @55..56 "}"
    "#
    );
}

#[test]
fn trivia_belongs_to_the_parent() {
    insta::assert_snapshot!(check("% head\n{ c4 % tonic\n  d }\n"), @r#"
    File @0..26
      LineComment @0..6 "% head"
      Whitespace @6..7 "\n"
      Sequential @7..25
        LBrace @7..8 "{"
        Whitespace @8..9 " "
        Note @9..11
          Pitch @9..10
            Word @9..10 "c" -> NoteName(0, 0/1)
          Duration @10..11
            Unsigned @10..11 "4"
        Whitespace @11..12 " "
        LineComment @12..19 "% tonic"
        Whitespace @19..22 "\n  "
        Note @22..23
          Pitch @22..23
            Word @22..23 "d" -> NoteName(1, 0/1)
        Whitespace @23..24 " "
        RBrace @24..25 "}"
      Whitespace @25..26 "\n"
    "#);
}

#[test]
fn version_anywhere() {
    insta::assert_snapshot!(check("\\version \"2.24.0\" { \\version \"2.24.0\" c4 }"), @r#"
    File @0..42
      Version @0..17
        EscapedWord @0..8 "\\version"
        Whitespace @8..9 " "
        String @9..17 "\"2.24.0\""
      Whitespace @17..18 " "
      Sequential @18..42
        LBrace @18..19 "{"
        Whitespace @19..20 " "
        Version @20..37
          EscapedWord @20..28 "\\version"
          Whitespace @28..29 " "
          String @29..37 "\"2.24.0\""
        Whitespace @37..38 " "
        Note @38..40
          Pitch @38..39
            Word @38..39 "c" -> NoteName(0, 0/1)
          Duration @39..40
            Unsigned @39..40 "4"
        Whitespace @40..41 " "
        RBrace @41..42 "}"
    "#);
}

#[test]
fn recovery_resumes_at_the_next_music() {
    // One error, and everything up to `d4` goes in one Error node.
    insta::assert_snapshot!(check("{ c4 4/4 , . d4 }"), @r#"
    File @0..17
      Sequential @0..17
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Note @2..4
          Pitch @2..3
            Word @2..3 "c" -> NoteName(0, 0/1)
          Duration @3..4
            Unsigned @3..4 "4"
        Whitespace @4..5 " "
        Error @5..12
          Fraction @5..8 "4/4"
          Whitespace @8..9 " "
          Comma @9..10 ","
          Whitespace @10..11 " "
          Dot @11..12 "."
        Whitespace @12..13 " "
        Note @13..15
          Pitch @13..14
            Word @13..14 "d" -> NoteName(1, 0/1)
          Duration @14..15
            Unsigned @14..15 "4"
        Whitespace @15..16 " "
        RBrace @16..17 "}"
    1:6: error: syntax error, unexpected FRACTION
    "#);
}

#[test]
fn an_outer_closer_ends_the_inner_block() {
    insta::assert_snapshot!(check("<< c4 { d4 >>"), @r#"
    File @0..13
      Simultaneous @0..13
        DoubleAngleOpen @0..2 "<<"
        Whitespace @2..3 " "
        Note @3..5
          Pitch @3..4
            Word @3..4 "c" -> NoteName(0, 0/1)
          Duration @4..5
            Unsigned @4..5 "4"
        Whitespace @5..6 " "
        Sequential @6..10
          LBrace @6..7 "{"
          Whitespace @7..8 " "
          Note @8..10
            Pitch @8..9
              Word @8..9 "d" -> NoteName(1, 0/1)
            Duration @9..10
              Unsigned @9..10 "4"
        Whitespace @10..11 " "
        DoubleAngleClose @11..13 ">>"
    1:12: error: syntax error, unexpected >>
    "#);
}

#[test]
fn empty_input() {
    insta::assert_snapshot!(check(""), @"File @0..0");
}

/// Runs `f` on a thread with a 1 MiB stack, the size of the main thread's on Windows.
/// Test threads otherwise get 2 MiB.
fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn nesting_limit() {
    on_small_stack(|| {
        let blocks = |n| format!("{}{}", "{ ".repeat(n), "} ".repeat(n));
        assert_eq!(parse_text(&blocks(256)).1, "");
        assert_eq!(parse_text(&blocks(257)).1, "1:513: error: music nested too deeply\n");

        // Calls count too: 255 calls and a block make 256.
        let calls = |n| format!("{}{{ c }}", "\\relative ".repeat(n));
        assert_eq!(parse_text(&calls(255)).1, "");
        assert_eq!(parse_text(&calls(256)).1, "1:2561: error: music nested too deeply\n");

        // Far too deep: still one error, and the tree still holds the input.
        assert_eq!(parse_text(&blocks(100_000)).1, "1:513: error: music nested too deeply\n");
    });
}

#[test]
fn parse_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Parse>();
}

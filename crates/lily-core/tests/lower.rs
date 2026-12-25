//! Lowering (D21, D23). Expected music comes from LilyPond 2.24.4: the fixtures are
//! compared with its `\displayMusic` output, and the other cases were checked against it
//! when they were written.

mod common;

use std::fmt::Write;

use common::sexp::{display, display_value};
use common::{FIXTURES, lower_text, parser_diagnostics};
use lily_core::{Music, Symbol, Value};

/// Each top-level music on its own lines, then the diagnostics.
fn show(text: &str) -> String {
    let (music, diagnostics) = lower_text(text);
    let mut out: Vec<String> = music.iter().map(display).collect();
    out.push(diagnostics);
    out.join("\n")
}

/// `text`'s music, which must lower without diagnostics.
#[track_caller]
fn lower_ok(text: &str) -> Vec<Music> {
    let (music, diagnostics) = lower_text(text);
    assert_eq!(diagnostics, "", "{text}");
    music
}

/// Both lower to the same music, with no diagnostics.
#[track_caller]
fn assert_same(text: &str, expected: &str) {
    let show = |music: Vec<Music>| music.iter().map(display).collect::<Vec<_>>().join("\n");
    assert_eq!(show(lower_ok(text)), show(lower_ok(expected)), "{text}");
}

#[test]
fn fixtures_match_lilypond() {
    for &(name, text, lilypond) in FIXTURES {
        let music = lower_ok(text);
        assert_eq!(music.len(), 1, "{name}");
        assert_eq!(display(&music[0]), common::sexp::display_lilypond(lilypond), "{name}");
    }
}

#[test]
fn m1() {
    let (_, text, _) = FIXTURES[0];
    insta::assert_snapshot!(display(&lower_ok(text)[0]));
}

/// Each music in `m1.ly`, depth first, with the text it came from cut to its first line.
#[test]
fn origins() {
    fn walk(music: &Music, text: &str, depth: usize, out: &mut String) {
        let origin = music.origin().expect("lowered music has an origin");
        let written = text[origin.start as usize..origin.end as usize].lines().next().unwrap();
        let name = music.name().name();
        writeln!(out, "{:indent$}{name} {written}", "", indent = depth * 2).unwrap();
        for child in music.element().into_iter().chain(music.elements()) {
            walk(&child, text, depth + 1, out);
        }
    }
    let (_, text, _) = FIXTURES[0];
    let mut out = String::new();
    walk(&lower_ok(text)[0], text, 0, &mut out);
    insta::assert_snapshot!(out, @r#"
    RelativeOctaveMusic \relative c' {
      SequentialMusic {
        ContextSpeccedMusic \clef treble
          SequentialMusic \clef treble
            PropertySet \clef treble
            PropertySet \clef treble
            PropertySet \clef treble
            PropertySet \clef treble
            PropertySet \clef treble
            ApplyContext \clef treble
        TimeSignatureMusic \time 4/4
        NoteEvent c4
        NoteEvent d
        NoteEvent e
        NoteEvent f
        BarCheck |
        NoteEvent g2
        NoteEvent g
        BarCheck |
        NoteEvent a4
        NoteEvent a
        NoteEvent a
        NoteEvent a
        BarCheck |
        NoteEvent g1
        BarEvent \bar "|."
    "#);
}

#[test]
fn relative() {
    // From D21's table.
    let cases = [
        (r"\relative { c d e f g a b c }", r"{ c d e f g a b c' }"),
        (r"\relative { c' }", r"{ c' }"),
        (r"\relative c' { f b b f }", r"{ f' b' b' f' }"),
        (r"\relative c' { fis c' ces fis }", r"{ fis' c'' ces'' fis'' }"),
        (r"\relative c' { c c' c, c'' c,, }", r"{ c' c'' c' c''' c' }"),
        (r"\relative g { c }", r"{ c' }"),
        (r"\relative fis' { c }", r"{ c' }"),
        (r"\relative c' { c4 r g' s c }", r"{ c'4 r g' s c'' }"),
        (r"\relative c' { c 8 e }", r"{ c' 8 e' }"),
        (r"\relative c' { c \relative c'' { c } d }", r"{ c' \relative c'' { c } d' }"),
        (r"\relative c' { c' \relative { c } d }", r"{ c'' \relative { c } d'' }"),
        (r"\relative c' { << { c g' } { b } >> f }", r"{ << { c' g' } { b' } >> f' }"),
        (r"\relative c' { << { c e } { a' } >> g }", r"{ << { c' e' } { a'' } >> g'' }"),
        (
            r#"\relative c'' { \clef bass \time 3/4 c | d \bar "|." }"#,
            r#"{ \clef bass \time 3/4 c'' | d'' \bar "|." }"#,
        ),
    ];
    for (relative, absolute) in cases {
        let relative = lower_ok(relative);
        let [wrapper] = relative.as_slice() else { panic!("one expression") };
        assert_eq!(wrapper.name(), Symbol::new("RelativeOctaveMusic"));
        let element = wrapper.element().expect("RelativeOctaveMusic holds music");
        assert_eq!(display(&element), display(&lower_ok(absolute)[0]), "{relative:?}");
    }
}

/// Each mode on C, and keys on other tonics. The octave is always the one with no marks,
/// whatever is written, and `\relative` leaves it alone.
#[test]
fn keys() {
    for (key, octave) in [
        (r"\key fis \major", r"\key fis'' \major"),
        (r"\key bes \minor", r"\key bes,, \aeolian"),
        (r"\key c \ionian", r"\key c' \major"),
    ] {
        assert_same(key, octave);
        let relative = lower_ok(&format!(r"\relative c'' {{ {octave} }}"));
        let element = relative[0].element().expect("RelativeOctaveMusic holds music");
        assert_eq!(display(&element.elements()[0]), display(&lower_ok(key)[0]));
    }
    insta::assert_snapshot!(show(r"\key beses \lydian"), @"(make-music 'KeyChangeEvent 'pitch-alist (list (cons 6 -1) (cons 0 -1/2) (cons 1 -1/2) (cons 2 -1/2) (cons 3 -1/2) (cons 4 -1/2) (cons 5 -1/2)) 'tonic (ly:make-pitch -1 6 -1))");
}

#[test]
fn relative_without_music() {
    insta::assert_snapshot!(show(r"\relative c'4."), @"
    (make-music 'RelativeOctaveMusic
      'element (make-music 'NoteEvent 'duration (ly:make-duration 2 1)))
    ");
}

#[test]
fn durations_carry_over() {
    let cases = [
        (r"{ c }", r"{ c4 }"),
        (r"{ c4. d }", r"{ c4. d4. }"),
        (r"{ c4*3/2 d }", r"{ c4*3/2 d4*3/2 }"),
        (r"{ c2 r s c }", r"{ c2 r2 s2 c2 }"),
        (r"{ r8 c }", r"{ r8 c8 }"),
        (r"{ c'4 8 c }", r"{ c'4 8 c8 }"),
        (r"{ c2 } { c }", r"{ c2 } { c2 }"),
        (r"{ \breve c }", r"{ \breve c\breve }"),
        (r"{ c4*2*3 c4*1/2*3/4 }", r"{ c4*6 c4*3/8 }"),
        // A `\partial` leaves the duration alone.
        (r"{ c2 \partial 4. c }", r"{ c2 \partial 4. c2 }"),
    ];
    for (text, expected) in cases {
        assert_same(text, expected);
    }
}

#[test]
fn lone_durations_have_no_pitch() {
    insta::assert_snapshot!(show(r"{ c'4 8 \breve s1*0 c4*0/5 }"), @"
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch 0 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 3))
        (make-music 'NoteEvent 'duration (ly:make-duration -1))
        (make-music 'SkipEvent 'duration (ly:make-duration 0 0 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 2 0 0) 'pitch (ly:make-pitch -1 0))))
    ");
}

#[test]
fn time_and_bar() {
    insta::assert_snapshot!(show(r#"{ \time 2,2 4/4 \time 3/8 \bar "" \bar "foo" | }"#), @r#"
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'TimeSignatureMusic 'beat-structure (list 2 2) 'denominator 4 'numerator 4)
        (make-music 'TimeSignatureMusic 'beat-structure '() 'denominator 8 'numerator 3)
        (make-music 'BarEvent 'bar-type "")
        (make-music 'BarEvent 'bar-type "foo")
        (make-music 'BarCheck)))
    "#);
}

/// LilyPond hangs on `\time 0/4` and fails with a Guile error on `\time 4/0`.
#[test]
fn time_signatures_need_non_zero_numbers() {
    insta::assert_snapshot!(show(r"{ \time 0/4 c \time 4/0 d }"), @"
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 1))))
    1:9: error: time signature needs non-zero numbers
    1:21: error: time signature needs non-zero numbers
    ");
}

#[test]
fn notes_and_alterations() {
    insta::assert_snapshot!(show(r"<< cis'8 bes,16 deseh''2 eisih4 >>"), @"
    (make-music 'SimultaneousMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 3) 'pitch (ly:make-pitch 0 0 1/2))
        (make-music 'NoteEvent 'duration (ly:make-duration 4) 'pitch (ly:make-pitch -2 6 -1/2))
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch 1 1 -3/4))
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 2 3/4))))
    ");
}

/// The clef settings, as `name: property=value ...`, in the order they're set.
#[test]
fn clefs() {
    let names = [
        "treble", "violin", "G", "G2", "bass", "F", "alto", "C", "tenor", "soprano",
        "mezzosoprano", "baritone", "varbaritone", "french", "subbass", "percussion",
        "treble_8", "treble^8", "treble_15", "treble^15", "bass_8", "alto^8", "treble_(8)",
        "treble^[15]", "treble_3", "treble_1", "treble_0", "treble^22", "treble_8_8",
        "treble_", "_8", "Treble", "treble_(8", "percussion_8", "treble _8", "treble_08",
        "treble^(15)", "treble_[8]", "treble_8)", "treble_(8]", "treble_[8)", "treble_8]",
        "treble_(8)x", "treble__8", "treble^_8", "treble_((8))", "treble_()", "treble_10",
        "treble_2", "bass^15", "G_8", "violin_8", "treble_ 8", "", "treble_-8", "treble_8a",
        "treble_.8.", "treble_(8)(8)", "treble^4294967295", "treble_ (8)", "treble_8^",
        "treble_8_", "treble^8_", "treble_(8)^", "treble_8^15", "_", "treble^0_8",
        "treble_x8", "treble_(x8)",
        // LilyPond knows `tenorG`, which we leave out (D21), accepts the number in the
        // next, and crashes on the last.
        "tenorG", "treble_4294967296", "treble^é8",
    ];
    let mut out = String::new();
    for name in names {
        let (music, diagnostics) = lower_text(&format!("{{ \\clef \"{name}\" }}"));
        let clef = &music[0].elements()[0];
        write!(out, "{name:?}:").unwrap();
        match clef.element() {
            Some(settings) => {
                for setting in settings.elements() {
                    let symbol = setting.get(Symbol::new("symbol"));
                    let value = setting.get(Symbol::new("value"));
                    if let (Some(Value::Symbol(symbol)), Some(value)) = (symbol, value) {
                        write!(out, " {}={}", symbol.name(), display_value(&value)).unwrap();
                    }
                }
                writeln!(out).unwrap();
            },
            None => write!(out, " {}, {diagnostics}", display(clef)).unwrap(),
        }
    }
    insta::assert_snapshot!(out, @r#"
    "treble": clefGlyph="clefs.G" middleCClefPosition=-6 clefPosition=-2 clefTransposition=0 clefTranspositionStyle='default
    "violin": clefGlyph="clefs.G" middleCClefPosition=-6 clefPosition=-2 clefTransposition=0 clefTranspositionStyle='default
    "G": clefGlyph="clefs.G" middleCClefPosition=-6 clefPosition=-2 clefTransposition=0 clefTranspositionStyle='default
    "G2": clefGlyph="clefs.G" middleCClefPosition=-6 clefPosition=-2 clefTransposition=0 clefTranspositionStyle='default
    "bass": clefGlyph="clefs.F" middleCClefPosition=6 clefPosition=2 clefTransposition=0 clefTranspositionStyle='default
    "F": clefGlyph="clefs.F" middleCClefPosition=6 clefPosition=2 clefTransposition=0 clefTranspositionStyle='default
    "alto": clefGlyph="clefs.C" middleCClefPosition=0 clefPosition=0 clefTransposition=0 clefTranspositionStyle='default
    "C": clefGlyph="clefs.C" middleCClefPosition=0 clefPosition=0 clefTransposition=0 clefTranspositionStyle='default
    "tenor": clefGlyph="clefs.C" middleCClefPosition=2 clefPosition=2 clefTransposition=0 clefTranspositionStyle='default
    "soprano": clefGlyph="clefs.C" middleCClefPosition=-4 clefPosition=-4 clefTransposition=0 clefTranspositionStyle='default
    "mezzosoprano": clefGlyph="clefs.C" middleCClefPosition=-2 clefPosition=-2 clefTransposition=0 clefTranspositionStyle='default
    "baritone": clefGlyph="clefs.C" middleCClefPosition=4 clefPosition=4 clefTransposition=0 clefTranspositionStyle='default
    "varbaritone": clefGlyph="clefs.F" middleCClefPosition=4 clefPosition=0 clefTransposition=0 clefTranspositionStyle='default
    "french": clefGlyph="clefs.G" middleCClefPosition=-8 clefPosition=-4 clefTransposition=0 clefTranspositionStyle='default
    "subbass": clefGlyph="clefs.F" middleCClefPosition=8 clefPosition=4 clefTransposition=0 clefTranspositionStyle='default
    "percussion": clefGlyph="clefs.percussion" middleCClefPosition=0 clefPosition=0 clefTransposition=0 clefTranspositionStyle='default
    "treble_8": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble^8": clefGlyph="clefs.G" middleCClefPosition=-13 clefPosition=-2 clefTransposition=7 clefTranspositionStyle='default
    "treble_15": clefGlyph="clefs.G" middleCClefPosition=8 clefPosition=-2 clefTransposition=-14 clefTranspositionStyle='default
    "treble^15": clefGlyph="clefs.G" middleCClefPosition=-20 clefPosition=-2 clefTransposition=14 clefTranspositionStyle='default
    "bass_8": clefGlyph="clefs.F" middleCClefPosition=13 clefPosition=2 clefTransposition=-7 clefTranspositionStyle='default
    "alto^8": clefGlyph="clefs.C" middleCClefPosition=-7 clefPosition=0 clefTransposition=7 clefTranspositionStyle='default
    "treble_(8)": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='parenthesized
    "treble^[15]": clefGlyph="clefs.G" middleCClefPosition=-20 clefPosition=-2 clefTransposition=14 clefTranspositionStyle='bracketed
    "treble_3": clefGlyph="clefs.G" middleCClefPosition=-4 clefPosition=-2 clefTransposition=-2 clefTranspositionStyle='default
    "treble_1": clefGlyph="clefs.G" middleCClefPosition=-6 clefPosition=-2 clefTransposition=0 clefTranspositionStyle='default
    "treble_0": (make-music 'Music), 1:9: warning: unknown clef type `treble_0'
    "treble^22": clefGlyph="clefs.G" middleCClefPosition=-27 clefPosition=-2 clefTransposition=21 clefTranspositionStyle='default
    "treble_8_8": (make-music 'Music), 1:9: warning: unknown clef type `treble_8_8'
    "treble_": (make-music 'Music), 1:9: warning: unknown clef type `treble_'
    "_8": (make-music 'Music), 1:9: warning: unknown clef type `_8'
    "Treble": (make-music 'Music), 1:9: warning: unknown clef type `Treble'
    "treble_(8": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='parenthesized
    "percussion_8": clefGlyph="clefs.percussion" middleCClefPosition=7 clefPosition=0 clefTransposition=-7 clefTranspositionStyle='default
    "treble _8": (make-music 'Music), 1:9: warning: unknown clef type `treble _8'
    "treble_08": (make-music 'Music), 1:9: warning: unknown clef type `treble_08'
    "treble^(15)": clefGlyph="clefs.G" middleCClefPosition=-20 clefPosition=-2 clefTransposition=14 clefTranspositionStyle='parenthesized
    "treble_[8]": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='bracketed
    "treble_8)": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_(8]": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='parenthesized
    "treble_[8)": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='bracketed
    "treble_8]": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_(8)x": (make-music 'Music), 1:9: warning: unknown clef type `treble_(8)x'
    "treble__8": (make-music 'Music), 1:9: warning: unknown clef type `treble__8'
    "treble^_8": (make-music 'Music), 1:9: warning: unknown clef type `treble^_8'
    "treble_((8))": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_()": (make-music 'Music), 1:9: warning: unknown clef type `treble_()'
    "treble_10": clefGlyph="clefs.G" middleCClefPosition=3 clefPosition=-2 clefTransposition=-9 clefTranspositionStyle='default
    "treble_2": clefGlyph="clefs.G" middleCClefPosition=-5 clefPosition=-2 clefTransposition=-1 clefTranspositionStyle='default
    "bass^15": clefGlyph="clefs.F" middleCClefPosition=-8 clefPosition=2 clefTransposition=14 clefTranspositionStyle='default
    "G_8": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "violin_8": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_ 8": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "": (make-music 'Music), 1:9: warning: unknown clef type `'
    "treble_-8": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_8a": (make-music 'Music), 1:9: warning: unknown clef type `treble_8a'
    "treble_.8.": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_(8)(8)": (make-music 'Music), 1:9: warning: unknown clef type `treble_(8)(8)'
    "treble^4294967295": clefGlyph="clefs.G" middleCClefPosition=-4294967300 clefPosition=-2 clefTransposition=4294967294 clefTranspositionStyle='default
    "treble_ (8)": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_8^": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble_8_": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='default
    "treble^8_": clefGlyph="clefs.G" middleCClefPosition=-13 clefPosition=-2 clefTransposition=7 clefTranspositionStyle='default
    "treble_(8)^": clefGlyph="clefs.G" middleCClefPosition=1 clefPosition=-2 clefTransposition=-7 clefTranspositionStyle='parenthesized
    "treble_8^15": (make-music 'Music), 1:9: warning: unknown clef type `treble_8^15'
    "_": (make-music 'Music), 1:9: warning: unknown clef type `_'
    "treble^0_8": (make-music 'Music), 1:9: warning: unknown clef type `treble^0_8'
    "treble_x8": (make-music 'Music), 1:9: warning: unknown clef type `treble_x8'
    "treble_(x8)": (make-music 'Music), 1:9: warning: unknown clef type `treble_(x8)'
    "tenorG": (make-music 'Music), 1:9: warning: unknown clef type `tenorG'
    "treble_4294967296": (make-music 'Music), 1:9: warning: unknown clef type `treble_4294967296'
    "treble^é8": clefGlyph="clefs.G" middleCClefPosition=-13 clefPosition=-2 clefTransposition=7 clefTranspositionStyle='default
    "#);
}

#[test]
fn clef_settings_end_by_setting_middle_c() {
    insta::assert_snapshot!(show(r"\clef alto"), @r#"
    (make-music 'ContextSpeccedMusic 'context-type 'Staff
      'element (make-music 'SequentialMusic
        'elements (list
          (make-music 'PropertySet 'symbol 'clefGlyph 'value "clefs.C")
          (make-music 'PropertySet 'symbol 'middleCClefPosition 'value 0)
          (make-music 'PropertySet 'symbol 'clefPosition 'value 0)
          (make-music 'PropertySet 'symbol 'clefTransposition 'value 0)
          (make-music 'PropertySet 'symbol 'clefTranspositionStyle 'value 'default)
          (make-music 'ApplyContext 'procedure ly:set-middle-C!))))
    "#);
}

#[test]
fn numbers_that_dont_fit() {
    let dots = ".".repeat(64);
    let cases = [
        r"{ c2 d4*1/0 e }".to_string(),
        r"{ c2 d4*4294967296 e }".to_string(),
        r"{ c2 d4*4294967295*4294967295*4294967295 e }".to_string(),
        format!(r"{{ c2 d4{dots} e }}"),
        r"{ c2 \partial 4*1/0 d }".to_string(),
        r"{ \time 4294967296/4 c }".to_string(),
        r"{ \time 4/4294967296 c }".to_string(),
        r"{ \time 2,4294967296 4/4 c }".to_string(),
    ];
    let mut out = String::new();
    for text in cases {
        writeln!(out, "{text}\n{}", show(&text)).unwrap();
    }
    insta::assert_snapshot!(out, @r"
    { c2 d4*1/0 e }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 2))))
    1:7: error: division by zero

    { c2 d4*4294967296 e }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 2))))
    1:7: error: duration out of range

    { c2 d4*4294967295*4294967295*4294967295 e }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 2))))
    1:7: error: duration out of range

    { c2 d4................................................................ e }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 2))))
    1:7: error: duration out of range

    { c2 \partial 4*1/0 d }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 0))
        (make-music 'NoteEvent 'duration (ly:make-duration 1) 'pitch (ly:make-pitch -1 1))))
    1:15: error: division by zero

    { \time 4294967296/4 c }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 0))))
    1:9: error: number out of range

    { \time 4/4294967296 c }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 0))))
    1:9: error: number out of range

    { \time 2,4294967296 4/4 c }
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 0))))
    1:9: error: number out of range
    ");
}

/// What the parser reported lowers to nothing, and lowering says nothing more about it.
#[test]
fn reported_problems_lower_to_nothing() {
    let cases = [
        (r"{ x4 c3 d }", r"{ d }"),
        (r"{ c4 \foo d }", r"{ c4 d }"),
        (r"{ \clef \foo c4 }", r"{ c4 }"),
        (r"{ \clef 2,2 c4 }", r"{ 2 c4 }"),
        (r#"{ \relative "x" c4 }"#, r"{ c4 }"),
        (r"{ #(foo) c4 }", r"{ c4 }"),
        (r"\relative #(foo) { c }", r"{ c }"),
        (r"{ c4 , d }", r"{ c4 d }"),
        (r"{ c4 \bar }", r"{ c4 }"),
        (r"{ c2 \partial 3 d }", r"{ c2 d }"),
        (r"{ \partial c4 }", r"{ }"),
    ];
    for (text, expected) in cases {
        let (music, diagnostics) = lower_text(text);
        assert_ne!(diagnostics, "", "{text}");
        assert_eq!(diagnostics, parser_diagnostics(text), "{text}");
        let show = |music: &[Music]| music.iter().map(display).collect::<Vec<_>>().join("\n");
        assert_eq!(show(&music), show(&lower_ok(expected)), "{text}");
    }
}

#[test]
fn unknown_clefs_warn() {
    insta::assert_snapshot!(show(r"{ \clef foo c4 }"), @"
    (make-music 'SequentialMusic
      'elements (list
        (make-music 'Music)
        (make-music 'NoteEvent 'duration (ly:make-duration 2) 'pitch (ly:make-pitch -1 0))))
    1:9: warning: unknown clef type `foo'
    ");
}

#[test]
fn language_and_version_lower_to_nothing() {
    assert_same(r#"\language "english" { cs'4 } \version "2.24.0""#, r"{ cis'4 }");
    assert_same(r#"{ \version "2.24.0" c4 }"#, r"{ c4 }");
}

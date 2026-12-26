//! Lexer tests. The specific cases come from probing LilyPond 2.24.4 (see
//! docs/decisions.md, D13): wherever LilyPond splits or joins characters, so do we.

use lily_syntax::{Lexer, Mode, SourceMap, Token, TokenKind as K};

/// Every token of `text`, trivia included.
fn tokens(text: &str) -> Vec<Token> {
    let mut map = SourceMap::default();
    let id = map.add("test.ly", text);
    Lexer::new(map.file(id).clone()).collect()
}

fn slice(text: &str, token: Token) -> &str {
    &text[token.span.start as usize..token.span.end as usize]
}

/// Kinds and texts of every token, trivia included.
fn lex_all(text: &str) -> Vec<(K, &str)> {
    tokens(text)
        .into_iter()
        .map(|t| (t.kind, slice(text, t)))
        .collect()
}

/// Kinds and texts of the tokens the parser will see (trivia left out).
fn lex(text: &str) -> Vec<(K, &str)> {
    lex_all(text)
        .into_iter()
        .filter(|(kind, _)| !kind.is_trivia())
        .collect()
}

/// One line per token: kind, span and text.
fn dump(text: &str) -> String {
    tokens(text)
        .into_iter()
        .map(|t| {
            let kind = format!("{:?}", t.kind);
            let (start, end) = (t.span.start, t.span.end);
            format!("{kind:<18} @{start}..{end} {:?}\n", slice(text, t))
        })
        .collect()
}

#[test]
fn milestone_file() {
    insta::assert_snapshot!(dump(include_str!("../../../tests/fixtures/m1.ly")));
}

/// Inputs for the properties every token stream must have.
const SAMPLES: &[&str] = &[
    include_str!("../../../tests/fixtures/m1.ly"),
    "",
    "{ c4 é4 }\r\n% comment\r\n%{ block %}",
    "\\",
    "#",
    "$",
    "\"abc",
    "%{ abc",
    "#(a #| b",
    "#\\",
    "##{ c4 #(f #{ d #}) %{ #} %} #}",
    "{ \\override NoteHead.color = #red}",
    "<< c >> < > 4.5 3/4 4. \\( \\\\ my-var_x é",
    "\u{a0}\t\x0c",
];

#[test]
fn spans_tile_the_input_exactly() {
    for text in SAMPLES {
        let mut pos = 0;
        for token in tokens(text) {
            assert_eq!(token.span.start, pos, "gap or overlap in {text:?}");
            assert!(token.span.end > token.span.start, "empty token in {text:?}");
            pos = token.span.end;
        }
        assert_eq!(pos as usize, text.len(), "input not fully lexed: {text:?}");
    }
}

#[test]
fn words() {
    assert_eq!(
        lex("c treble my-var my_var é4 d4e4 var1"),
        [
            (K::Word, "c"),
            (K::Word, "treble"),
            (K::Word, "my-var"),
            (K::Word, "my_var"),
            (K::Word, "é"),
            (K::Unsigned, "4"),
            (K::Word, "d"),
            (K::Unsigned, "4"),
            (K::Word, "e"),
            (K::Unsigned, "4"),
            (K::Word, "var"),
            (K::Unsigned, "1"),
        ]
    );
}

#[test]
fn hyphen_joins_letters_only() {
    assert_eq!(
        lex("c-. c-- a-b c-"),
        [
            (K::Word, "c"),
            (K::Other, "-"),
            (K::Dot, "."),
            (K::Word, "c"),
            (K::Other, "-"),
            (K::Other, "-"),
            (K::Word, "a-b"),
            (K::Word, "c"),
            (K::Other, "-"),
        ]
    );
}

#[test]
fn escapes() {
    assert_eq!(
        lex(r"\relative \my-var \time4/4 \( \\ \"),
        [
            (K::EscapedWord, r"\relative"),
            (K::EscapedWord, r"\my-var"),
            (K::EscapedWord, r"\time"),
            (K::Fraction, "4/4"),
            (K::EscapedChar, r"\("),
            (K::EscapedChar, r"\\"),
            (K::Other, r"\"),
        ]
    );
}

#[test]
fn numbers() {
    assert_eq!(
        lex("4 4.5 3/4 4. 4 / 4 4/ 4"),
        [
            (K::Unsigned, "4"),
            (K::Real, "4.5"),
            (K::Fraction, "3/4"),
            (K::Unsigned, "4"),
            (K::Dot, "."),
            (K::Unsigned, "4"),
            (K::Other, "/"),
            (K::Unsigned, "4"),
            (K::Unsigned, "4"),
            (K::Other, "/"),
            (K::Unsigned, "4"),
        ]
    );
}

#[test]
fn strings() {
    assert_eq!(
        lex("\"|.\" \"a\\\"b\" \"a\nb\" \"é\""),
        [
            (K::String, "\"|.\""),
            (K::String, "\"a\\\"b\""),
            (K::String, "\"a\nb\""),
            (K::String, "\"é\""),
        ]
    );
    assert_eq!(lex("\"abc }"), [(K::UnterminatedString, "\"abc }")]);
    assert_eq!(lex("\"abc\\"), [(K::UnterminatedString, "\"abc\\")]);
}

#[test]
fn comments() {
    assert_eq!(
        lex_all("c % note\r\nd"),
        [
            (K::Word, "c"),
            (K::Whitespace, " "),
            (K::LineComment, "% note"),
            (K::Whitespace, "\r\n"),
            (K::Word, "d"),
        ]
    );
    // Block comments don't nest, and a stray `%}` starts a line comment.
    assert_eq!(
        lex_all("%{ a %{ b %} c %} d"),
        [
            (K::BlockComment, "%{ a %{ b %}"),
            (K::Whitespace, " "),
            (K::Word, "c"),
            (K::Whitespace, " "),
            (K::LineComment, "%} d"),
        ]
    );
    assert_eq!(lex_all("%{ abc"), [(K::UnterminatedBlockComment, "%{ abc")]);
}

#[test]
fn punctuation() {
    assert_eq!(
        lex("{ } << >> < > | ' , . * ! ? = ~"),
        [
            (K::LBrace, "{"),
            (K::RBrace, "}"),
            (K::DoubleAngleOpen, "<<"),
            (K::DoubleAngleClose, ">>"),
            (K::Other, "<"),
            (K::Other, ">"),
            (K::Pipe, "|"),
            (K::Quote, "'"),
            (K::Comma, ","),
            (K::Dot, "."),
            (K::Star, "*"),
            (K::Exclamation, "!"),
            (K::Question, "?"),
            (K::Other, "="),
            (K::Other, "~"),
        ]
    );
}

/// Input, and the first token it should produce.
const SCHEME: &[(&str, K, &str)] = &[
    // Guile reads a `}` into a symbol or number...
    ("#red}", K::HashScheme, "#red}"),
    ("#3}", K::HashScheme, "#3}"),
    // ...but stops right after a boolean.
    ("##f}", K::HashScheme, "##f"),
    ("##true}", K::HashScheme, "##true"),
    ("# 3 c4", K::HashScheme, "# 3"),
    ("#'sym c4", K::HashScheme, "#'sym"),
    ("#\"str\"}", K::HashScheme, "#\"str\""),
    // Characters, strings and comments hide parentheses.
    ("#(begin #\\( 3) c4", K::HashScheme, "#(begin #\\( 3)"),
    ("#(begin \")\" 3) c4", K::HashScheme, "#(begin \")\" 3)"),
    ("#(begin ; )\n 3) c4", K::HashScheme, "#(begin ; )\n 3)"),
    (
        "#(begin #| ) #| ) |# ) |# 3) c4",
        K::HashScheme,
        "#(begin #| ) #| ) |# ) |# 3)",
    ),
    ("#(list #;(x) 3) c4", K::HashScheme, "#(list #;(x) 3)"),
    ("#(car '(3 4)) c4", K::HashScheme, "#(car '(3 4))"),
    ("#`(a ,b ,@c) d", K::HashScheme, "#`(a ,b ,@c)"),
    ("#[a b] c", K::HashScheme, "#[a b]"),
    // LilyPond inside Scheme, and Scheme inside that.
    ("#(begin #{ c4 #}) d4", K::HashScheme, "#(begin #{ c4 #})"),
    (
        "#(begin #{ c4^\"#}\" %{ #} %} #}) d4",
        K::HashScheme,
        "#(begin #{ c4^\"#}\" %{ #} %} #})",
    ),
    (
        "#(f #{ c4 #(g #{ d4 #}) #}) e4",
        K::HashScheme,
        "#(f #{ c4 #(g #{ d4 #}) #})",
    ),
    ("##{ c4 #} d", K::HashScheme, "##{ c4 #}"),
    ("$x }", K::DollarScheme, "$x"),
    ("$(f 1) }", K::DollarScheme, "$(f 1)"),
    // Cut off by the end of the input.
    ("#(rgb-color 1 0 }", K::UnterminatedScheme, "#(rgb-color 1 0 }"),
    ("#", K::UnterminatedScheme, "#"),
    ("#(a #| b", K::UnterminatedScheme, "#(a #| b"),
    ("##{ c4", K::UnterminatedScheme, "##{ c4"),
    // A character literal needs Scheme's own `#`: `##\(` is the character `(`.
    ("##\\( c", K::HashScheme, "##\\("),
    ("##\\", K::UnterminatedScheme, "##\\"),
];

#[test]
fn scheme_extents() {
    for &(input, kind, text) in SCHEME {
        assert_eq!(lex(input)[0], (kind, text), "input {input:?}");
    }
}

#[test]
fn reset_to_lexes_again_from_an_earlier_token() {
    let text = "{ c4 \\clef treble d }";
    let mut map = SourceMap::default();
    let id = map.add("test.ly", text);
    let mut lexer = Lexer::new(map.file(id).clone());
    let first: Vec<Token> = lexer.by_ref().collect();

    let clef = first
        .iter()
        .position(|t| t.kind == K::EscapedWord)
        .unwrap();
    lexer.reset_to(first[clef].span.start);
    let again: Vec<Token> = lexer.collect();
    assert_eq!(again, first[clef..]);
}

#[test]
fn mode_stack() {
    let mut map = SourceMap::default();
    let id = map.add("test.ly", "");
    let mut lexer = Lexer::new(map.file(id).clone());
    assert_eq!(lexer.mode(), Mode::Notes);
    lexer.push_mode(Mode::Notes);
    lexer.pop_mode();
    assert_eq!(lexer.mode(), Mode::Notes);
}

#[test]
#[should_panic(expected = "cannot pop the starting lexer mode")]
fn popping_the_starting_mode_panics() {
    let mut map = SourceMap::default();
    let id = map.add("test.ly", "");
    Lexer::new(map.file(id).clone()).pop_mode();
}

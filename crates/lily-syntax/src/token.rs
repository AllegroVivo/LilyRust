use crate::source::Span;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    Whitespace,                 // Skipped by the parser, but tracked so the stream remains lossless.
    LineComment,                // `% ...` to the end of the line.
    BlockComment,               // `%{ ... %}`. May not be nested.
    UnterminatedBlockComment,

    Word,                       // Letters, optionally joined by a single `-` or `_`. e.g. `c`, `treble`, `my-var`.
    EscapedWord,                // a `\` followed by a word. e.g. `\relative`.
    EscapedChar,                // a `\` and a character that isn't a letter. e.g. `\(`, `\\`, `\<`.

    Unsigned,                   // `4`
    Real,                       // `4.5`
    Fraction,                   // `3/4` - no spaces
    String,                     // `"..."` where a backslash escapes the next character.
    UnterminatedString,

    HashScheme,                 // `#` and one Scheme datum.
    DollarScheme,               // `$` and one Scheme datum.
    UnterminatedScheme,         // `#` or `$` and a Scheme datum cut off by the end of the input.

    LBrace,                     // `{`
    RBrace,                     // `}`
    DoubleAngleOpen,            // `<<`
    DoubleAngleClose,           // `>>`
    Pipe,                       // `|`
    Quote,                      // `'`
    Comma,                      // `,`
    Dot,                        // `.`
    Star,                       // `*`
    Exclamation,                // `!`
    Question,                   // `?`
    
    Other,                      // Any other single character.
}

impl TokenKind {
    /// Whitespace and comments, which are skipped.
    #[allow(clippy::wrong_self_convention)]
    pub fn is_trivia(self) -> bool {
        matches!(
            self,
            TokenKind::Whitespace
                | TokenKind::LineComment
                | TokenKind::BlockComment
                | TokenKind::UnterminatedBlockComment
        )
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

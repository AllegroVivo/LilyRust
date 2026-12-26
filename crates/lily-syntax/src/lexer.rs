mod scheme;

use std::sync::Arc;

use crate::source::{SourceFile, Span};
use crate::token::{Token, TokenKind};

/// A lexical mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Notes,
}

pub struct Lexer {
    file: Arc<SourceFile>,
    pos: usize,
    modes: Vec<Mode>,
}

impl Lexer {
    pub fn new(file: Arc<SourceFile>) -> Lexer {
        Lexer { file, pos: 0, modes: vec![Mode::Notes] }
    }

    pub fn mode(&self) -> Mode {
        *self.modes.last().expect("the mode stack is never empty")
    }

    pub fn push_mode(&mut self, mode: Mode) {
        self.modes.push(mode);
    }

    /// Panics if trying to pop the root mode.
    pub fn pop_mode(&mut self) {
        assert!(self.modes.len() > 1, "cannot pop the starting lexer mode");
        self.modes.pop();
    }

    /// Forced the next token to start at byte `offset`.
    pub fn reset_to(&mut self, offset: u32) {
        debug_assert!(self.file.text().is_char_boundary(offset as usize));
        self.pos = offset as usize;
    }

    /// One note-mode token.
    fn note_token(&mut self) -> Option<TokenKind> {
        let kind = match self.bump()? {
            b if is_space(b) => {
                self.eat_while(is_space);
                TokenKind::Whitespace
            },
            b'%' => self.comment(),
            b'"' => {
                if self.string_body() {
                    TokenKind::String
                } else {
                    TokenKind::UnterminatedString
                }
            },
            b'#' => self.scheme(TokenKind::HashScheme),
            b'$' => self.scheme(TokenKind::DollarScheme),
            b'\\' => self.escape(),
            b'0'..=b'9' => self.number(),
            b if is_letter(b) => {
                self.word();
                TokenKind::Word
            },
            b'{' => TokenKind::LBrace,
            b'}' => TokenKind::RBrace,
            b'|' => TokenKind::Pipe,
            b'\'' => TokenKind::Quote,
            b',' => TokenKind::Comma,
            b'.' => TokenKind::Dot,
            b'*' => TokenKind::Star,
            b'!' => TokenKind::Exclamation,
            b'?' => TokenKind::Question,
            b'<' if self.eat(b'<') => TokenKind::DoubleAngleOpen,
            b'>' if self.eat(b'>') => TokenKind::DoubleAngleClose,
            _ => TokenKind::Other,
        };
        Some(kind)
    }

    // A block or line comment following a `%`.
    fn comment(&mut self) -> TokenKind {
        if !self.eat(b'{') {
            self.eat_while(|b| b != b'\n' && b != b'\r');
            return TokenKind::LineComment;
        }
        loop {
            match self.bump() {
                None => return TokenKind::UnterminatedBlockComment,
                Some(b'%') if self.eat(b'}') => return TokenKind::BlockComment,
                Some(_) => {},
            }
        }
    }

    /// After `"` up to the closing quote.
    fn string_body(&mut self) -> bool {
        loop {
            match self.bump() {
                None => return false,
                Some(b'"') => return true,
                Some(b'\\') => {
                    self.bump();
                },
                Some(_) => {},
            }
        }
    }

    /// After `#` or `$` followed by one Scheme datum.
    fn scheme(&mut self, kind: TokenKind) -> TokenKind {
        if self.scheme_datum() {
            kind
        } else {
            TokenKind::UnterminatedScheme
        }
    }

    /// After `\` - an escaped word (`\relative`) or an escaped character (`\(`).
    fn escape(&mut self) -> TokenKind {
        match self.peek() {
            Some(b) if is_letter(b) => {
                self.word();
                TokenKind::EscapedWord
            },
            Some(_) => {
                self.pos += 1;
                TokenKind::EscapedChar
            },
            None => TokenKind::Other
        }
    }

    /// The rest of a word - letters optionally joined by a single `-` or `_`.
    fn word(&mut self) {
        loop {
            self.eat_while(is_letter);
            match (self.peek(), self.peek_at(1)) {
                (Some(b'-' | b'_'), Some(next)) if is_letter(next) => self.pos += 1,
                _ => return,
            }
        }
    }

    // After a digit.
    fn number(&mut self) -> TokenKind {
        self.eat_while(|b| b.is_ascii_digit());
        let kind = match (self.peek(), self.peek_at(1)) {
            (Some(b'/'), Some(d)) if d.is_ascii_digit() => TokenKind::Fraction,
            (Some(b'.'), Some(d)) if d.is_ascii_digit() => TokenKind::Real,
            _ => return TokenKind::Unsigned,
        };
        self.pos += 1;
        self.eat_while(|b| b.is_ascii_digit());
        kind
    }

    fn bytes(&self) -> &[u8] {
        self.file.text().as_bytes()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes().get(self.pos).copied()
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.bytes().get(self.pos + ahead).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    /// Consumes `b` if it's next.
    fn eat(&mut self, b: u8) -> bool {
        let hit = self.peek() == Some(b);
        if hit {
            self.pos += 1;
        }
        hit
    }

    /// Consumes `s` if it's next.
    fn eat_str(&mut self, s: &str) -> bool {
        let hit = self.bytes()[self.pos..].starts_with(s.as_bytes());
        if hit {
            self.pos += s.len();
        }
        hit
    }

    fn eat_while(&mut self, pred: impl Fn(u8) -> bool) {
        while self.peek().is_some_and(&pred) {
            self.pos += 1;
        }
    }
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let start = self.pos;
        let kind = match self.mode() {
            Mode::Notes => self.note_token()?,
        };
        Some(Token {
            kind,
            span: Span {
                file: self.file.id(),
                start: start as u32,
                end: self.pos as u32,
            }
        })
    }
}

/// Determines if the given character is whitespace.
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
}

/// Determines if the given character is an acceptable letter.
fn is_letter(b: u8) -> bool {
    b.is_ascii_alphabetic() || b >= 0x80
}

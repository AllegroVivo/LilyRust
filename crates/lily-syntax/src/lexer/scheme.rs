use super::{Lexer, is_space};
use crate::token::TokenKind;

impl Lexer {
    /// After `#` or `$` followed by one datum, which may follow whitespace
    /// and comments. Returns false if the input ends first.
    pub(super) fn scheme_datum(&mut self) -> bool {
        self.atmosphere() && self.datum()
    }

    /// Skips whitespace, comments, nesting comments and datum comments.
    /// Returns false if a comment runs past the end of the input.
    fn atmosphere(&mut self) -> bool {
        loop {
            match (self.peek(), self.peek_at(1)) {
                (Some(b), _) if is_space(b) => self.pos += 1,
                (Some(b';'), _) => self.eat_while(|b| b != b'\n'),
                (Some(b'#'), Some(b'|')) => {
                    self.pos += 2;
                    if !self.block_comment() {
                        return false;
                    }
                },
                (Some(b'#'), Some(b';')) => {
                    self.pos += 2;
                    if !self.scheme_datum() {
                        return false;
                    }
                },
                _ => return true,
            }
        }
    }

    /// After `#|`: up to the matching `|#`.
    fn block_comment(&mut self) -> bool {
        let mut depth = 1;
        while depth > 0 {
            let Some(b) = self.bump() else {
                return false;
            };
            match (b, self.peek()) {
                (b'|', Some(b'#')) => {
                    self.pos += 1;
                    depth -= 1;
                }
                (b'#', Some(b'|')) => {
                    self.pos += 1;
                    depth += 1;
                }
                _ => {},
            }
        }
        true
    }

    fn datum(&mut self) -> bool {
        let Some(b) = self.bump() else {
            return false;
        };
        match b {
            b'(' | b'[' => self.list(),
            b'"' => self.string_body(),
            b'\'' | b'`' => self.scheme_datum(),
            b',' => {
                self.eat(b'@');
                self.scheme_datum()
            },
            b'#' => self.hash_datum(),
            b')' | b']' => true,
            _ => {
                self.eat_while(is_constituent);
                true
            },
        }
    }

    /// Datum after `(` or `[` up to the closing `)` or `]`.
    fn list(&mut self) -> bool {
        loop {
            if !self.atmosphere() {
                return false;
            }
            match self.peek() {
                None => return false,
                Some(b')' | b']') => {
                    self.pos += 1;
                    return true;
                }
                Some(_) => {
                    if !self.datum() {
                        return false;
                    }
                }
            }
        }
    }

    /// After a `#` inside Scheme.
    fn hash_datum(&mut self) -> bool {
        let Some(b) = self.bump() else {
            return false;
        };
        match b {
            b'(' => self.list(),
            b'{' => self.lily_block(),
            // Booleans end immediately following their name.
            b't' => {
                self.eat_str("rue");
                true
            },
            b'f' => {
                self.eat_str("alse");
                true
            }
            b'\\' => {
                if self.bump().is_none() {
                    return false;
                }
                self.eat_while(is_constituent);
                true
            },
            b'\'' | b'`' => self.scheme_datum(),
            b',' => {
                self.eat(b'@');
                self.scheme_datum()
            },
            _ => {
                self.eat_while(is_constituent);
                true
            }
        }
    }

    /// LilyPond code after `#{`: and up to the matching `#}`.
    fn lily_block(&mut self) -> bool {
        loop {
            let Some(b) = self.bump() else {
                return false;
            };
            let ok = match b {
                b'#' if self.eat(b'}') => return true,
                b'#' | b'$' => self.scheme_datum(),
                b'"' => self.string_body(),
                b'%' => self.comment() != TokenKind::UnterminatedBlockComment,
                _ => true,
            };
            if !ok {
                return false;
            }
        }
    }
}

/// Bytes that continue a Scheme symbol or number
fn is_constituent(b: u8) -> bool {
    !is_space(b) && !matches!(b, b'(' | b')' | b'[' | b']' | b'"' | b';')
}

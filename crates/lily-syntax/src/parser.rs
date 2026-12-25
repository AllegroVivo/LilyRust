mod grammar;

use std::collections::VecDeque;
use std::sync::Arc;

use crate::bindings::{Binding, Bindings, NoteName};
use crate::diagnostic::Diagnostics;
use crate::lexer::Lexer;
use crate::source::{SourceFile, Span};
use crate::token::{Token, TokenKind};
use crate::tree::{GreenBuilder, NodeKind, SyntaxNode, SyntaxToken};

pub struct Parse {
    root: SyntaxNode,
    /// `(token offset, resolution)`, sorted by offset.
    resolved: Vec<(u32, Resolution)>
}

/// The meaning of a word, decided by the parser.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Resolution {
    /// A note word under the `\language` in effect.
    NoteName(NoteName),
    /// An escaped word, such as `\relative` or `\breve`.
    Binding(Binding),
}

impl Parse {
    /// The `File` node.
    pub fn root(&self) -> &SyntaxNode {
        &self.root
    }

    pub fn resolution(&self, token: &SyntaxToken) -> Option<&Resolution> {
        let offset = token.span().start;
        let index = self.resolved.binary_search_by_key(&offset, |&(o, _)| o).ok()?;
        Some(&self.resolved[index].1)
    }
}

pub fn parse(
    file: &Arc<SourceFile>,
    bindings: &mut dyn Bindings,
    diagnostics: &mut Diagnostics,
) -> Parse {
    let mut parser = Parser {
        file: file.clone(),
        lexer: Lexer::new(file.clone()),
        ahead: VecDeque::new(),
        builder: GreenBuilder::new(),
        bindings,
        diagnostics,
        resolved: Vec::new(),
        last_end: 0,
        last_error: None,
        gave_up: false,
        closers: Vec::new(),
        depth: 0,
    };
    parser.file();
    let green = parser.builder.finish();
    Parse { root: SyntaxNode::new_root(green, file.id()), resolved: parser.resolved }
}

struct Parser<'a> {
    file: Arc<SourceFile>,
    lexer: Lexer,
    // Tokens that have been lexed, but not consumed yet.
    ahead: VecDeque<Token>,
    builder: GreenBuilder,
    bindings: &'a mut dyn Bindings,
    diagnostics: &'a mut Diagnostics,
    resolved: Vec<(u32, Resolution)>,
    // Where the last non-trivia consumed token ended.
    last_end: u32,
    // Where the last error was reported.
    last_error: Option<u32>,
    // Set when nesting goes too deep and the rest of the input is skipped.
    gave_up: bool,
    // The tokens the close the open blocks, innermost last.
    closers: Vec<TokenKind>,
    // How many blocks and calls are open.
    depth: usize,
}

impl Parser<'_> {
    /// The `n`th token ahead that isn't trivia, or `None` if past the end.
    fn nth(&mut self, n: usize) -> Option<Token> {
        let mut seen = 0;
        let mut index = 0;
        loop {
            if index == self.ahead.len() {
                self.ahead.push_back(self.lexer.next()?);
            }
            let token = self.ahead[index];
            if !token.kind.is_trivia() {
                if seen == n {
                    return Some(token);
                }
                seen += 1;
            }
            index += 1;
        }
    }

    fn peek(&mut self) -> Option<Token> {
        self.nth(0)
    }

    fn peek_kind(&mut self) -> Option<TokenKind> {
        self.peek().map(|t| t.kind)
    }

    fn at(&mut self, kind: TokenKind) -> bool {
        self.peek_kind() == Some(kind)
    }

    fn text(&self, token: Token) -> &str {
        &self.file.text()[token.span.start as usize..token.span.end as usize]
    }

    /// Adds the trivia in front of the next token to the innermost open node.
    fn flush_trivia(&mut self) {
        self.peek();
        while let Some(&token) = self.ahead.front() && token.kind.is_trivia() {
            self.ahead.pop_front();
            self.push(token);
            if token.kind == TokenKind::UnterminatedBlockComment {
                let after_opening = Span { start: token.span.start + 2, ..token.span };
                self.error(after_opening, "EOF found inside a comment");
            }
        }
    }

    /// Consumes the next token, and any trivia preceding it, into the innermost open node.
    fn bump(&mut self) -> Token {
        self.flush_trivia();
        let token = self.ahead.pop_front().expect("bump needs a token");
        self.push(token);
        self.last_end = token.span.end;
        token
    }

    /// Consumes the next token and records what it was resolved to.
    fn bump_resolved(&mut self, resolution: Resolution) -> Token {
        let token = self.bump();
        self.resolved.push((token.span.start, resolution));
        token
    }

    fn push(&mut self, token: Token) {
        let text = &self.file.text()[token.span.start as usize.. token.span.end as usize];
        self.builder.token(token.kind, text);
    }

    /// Opens a node.
    fn start(&mut self, kind: NodeKind) {
        self.flush_trivia();
        self.builder.start_node(kind);
    }

    fn finish(&mut self) {
        self.builder.finish_node();
    }

    /// Consumes the next token into a node of its own.
    fn wrap(&mut self, kind: NodeKind) -> Token {
        self.start(kind);
        let token = self.bump();
        self.finish();
        token
    }

    /// What an escaped word is bound to.
    fn binding(&self, token: Token) -> Option<Binding> {
        match &self.text(token)[1..] {
            // `\version` is a keyword - thus not bound.
            "version" => None,
            name => self.bindings.escaped(name),

        }
    }

    fn is_note_name(&self, token: Token) -> bool {
        self.bindings.note_name(self.text(token)).is_some()
    }

    /// Reports an error, unless one was already reported at the same position.
    fn error(&mut self, span: Span, message: impl Into<String>) {
        if self.gave_up || self.last_error == Some(span.start) {
            return;
        }
        self.last_error = Some(span.start);
        self.diagnostics.error(span, message);
    }

    /// `syntax error, unexpected X`
    fn unexpected(&mut self, token: Option<Token>, expecting: Option<&str>) {
        let mut message = format!("syntax error, unexpected {}", self.describe(token));
        if let Some(expecting) = expecting {
            message.push_str(", expecting ");
            message.push_str(expecting);
        }
        let span = match token {
            Some(token) => token.span,
            None => self.end_of_input(),
        };
        self.error(span, message);
    }

    /// Where errors about the end of input go
    fn end_of_input(&self) -> Span {
        Span { file: self.file.id(), start: self.last_end, end: self.last_end }
    }

    /// How syntax errors name a token.
    fn describe(&self, token: Option<Token>) -> String {
        let Some(token) = token else {
            return "end of input".into();
        };
        let text = self.text(token);
        let name = match token.kind {
            TokenKind::Unsigned => "UNSIGNED",
            TokenKind::Real => "REAL",
            TokenKind::Fraction => "FRACTION",
            TokenKind::String => "STRING",
            TokenKind::DoubleAngleOpen => "<<",
            TokenKind::DoubleAngleClose => ">>",
            TokenKind::Quote => "'\\''",
            TokenKind::Word if text == "r" || text == "s" => "RESTNAME",
            TokenKind::Word if self.is_note_name(token) => "NOTENAME_PITCH",
            TokenKind::Word => "SYMBOL",
            TokenKind::EscapedWord => match self.binding(token) {
                Some(Binding::Duration { .. }) => "DURATION_IDENTIFIER",
                Some(Binding::Mode { .. }) => "LOOKUP_IDENTIFIER",
                Some(_) => "MUSIC_FUNCTION",
                None => text,
            },
            _ => return format!("'{text}'"),
        };
        name.into()
    }
}

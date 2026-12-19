//! Source text, spans, diagnostics, lexer, parser and AST for LilyPond input.

pub mod ast;
mod bindings;
mod diagnostic;
mod source;
mod lexer;
mod parser;
mod token;
mod tree;

pub use bindings::{
    Alteration, Binding, Bindings, Builtins, LanguageChange, NoteName, Param, ParamType,
};
pub use diagnostic::{Diagnostic, Diagnostics, Severity};
pub use lexer::{Lexer, Mode};
pub use parser::{parse, Parse, Resolution};
pub use source::{FileId, LineCol, SourceFile, SourceMap, Span};
pub use token::{Token, TokenKind};
pub use tree::{
    Checkpoint, GreenBuilder, GreenNode, NodeKind, SyntaxElement, SyntaxNode, SyntaxToken,
};

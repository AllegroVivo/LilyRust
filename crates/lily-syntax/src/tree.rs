//! The concrete syntax tree. Lossless, so every token is kept, including trivia.
//!
//! There are two layers, following the design of rust-analyzer's rowan (D16):
//! - Green nodes are immutable and know no positions. They consist of just a kind,
//!   children and a text length. That makes them cheap to clone and lets equal
//!   subtrees compare equal. The parser builds them with a [`GreenBuilder`].
//! - Red nodes ([`SyntaxNode`], [`SyntaxToken`]) are made on demand while walking. Each
//!   one holds its green node plus its parent and absolute offset.

mod red;
mod green;

pub use green::{Checkpoint, GreenBuilder, GreenNode};
pub use red::{SyntaxElement, SyntaxNode, SyntaxToken};

/// The kind of a syntax node. Token kinds are separate: [`crate::TokenKind`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    File,           // A whole file
    Error,          // A bad token, or tokens skipped when recovering from a syntax error
    Version,        // `\version "2.26.0"`
    Sequential,     // `{ ... }`
    Simultaneous,   // `<< ... >>`
    Note,           // A pitch, a duration, or both
    Rest,           // `r` and an optional duration
    Skip,           // `s` and an optional duration
    Pitch,          // A note name and its octave marks.
    Duration,       // e.g. `4`, `2.`, `\breve`, `4*3/2`
    BarCheck,       // `|`
    Call,           // `\name` and its arguments
    String,         // A string argument: `"treble"` or `treble`
    Fraction,       // A fraction argument: `3/4`
    NumberList,     // A number list argument: `2,2,3`
    Mode,           // A mode argument: `\major`
    Scheme,         // `#...` or `$...`, ignored for now
}

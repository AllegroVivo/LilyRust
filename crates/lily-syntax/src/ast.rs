use crate::bindings::{Alteration, Binding, NoteName};
use crate::parser::{Parse, Resolution};
use crate::token::TokenKind;
use crate::tree::{NodeKind, SyntaxElement, SyntaxNode, SyntaxToken};

/// A typed view of a syntax node.
pub trait AstNode: Sized {
    /// Wraps `node` if it's of this view's kind.
    fn cast(node: SyntaxNode) -> Option<Self>;

    fn syntax(&self) -> &SyntaxNode;
}

/// A view for each node kind, named after its `NodeKind`.
macro_rules! views {
    ($($name:ident),* $(,)?) => {$(
        #[derive(Clone, Debug)]
        pub struct $name(SyntaxNode);

        impl AstNode for $name {
            fn cast(node: SyntaxNode) -> Option<Self> {
                (node.kind() == NodeKind::$name).then_some($name(node))
            }

            fn syntax(&self) -> &SyntaxNode {
                &self.0
            }
        }
    )*};
}

views!(
    File, Version, Sequential, Simultaneous, Note, Rest, Skip, Pitch, Duration, BarCheck,
    Call, String, Fraction, NumberList, Mode, Scheme, Error,
);

macro_rules! view_enum {
    ($(#[$attr:meta])* $name:ident { $($variant:ident),* $(,)? }) => {
        $(#[$attr])*
        #[derive(Clone, Debug)]
        pub enum $name {
            $($variant($variant)),*
        }

        impl AstNode for $name {
            fn cast(node: SyntaxNode) -> Option<Self> {
                $(
                    if let Some(view) = $variant::cast(node.clone()) {
                        return Some($name::$variant(view));
                    }
                )*
                None
            }

            fn syntax(&self) -> &SyntaxNode {
                match self {
                    $($name::$variant(view) => view.syntax()),*
                }
            }
        }
    };
}

view_enum! {
    /// Something in a file or a block.
    Item { Music, Version }
}

view_enum! {
    /// A music expression, or a `Scheme` or `Error` node where one would go.
    Music { Sequential, Simultaneous, Note, Rest, Skip, BarCheck, Call, Scheme, Error }
}

view_enum! {
    /// An argument of a call, as written. `Scheme` and `Error` arguments are `Music`.
    Argument { Pitch, String, Fraction, NumberList, Mode, Duration, Music }
}

impl File {
    pub fn items(&self) -> impl Iterator<Item = Item> {
        children(&self.0)
    }
}

impl Version {
    /// The version string without quotes - `2.24.0`.
    pub fn value(&self) -> Option<std::string::String> {
        let token = tokens(&self.0).find(|t| t.kind() == TokenKind::String)?;
        Some(unquote(token.text()))
    }
}

impl Sequential {
    pub fn items(&self) -> impl Iterator<Item = Item> {
        children(&self.0)
    }
}

impl Simultaneous {
    pub fn items(&self) -> impl Iterator<Item = Item> {
        children(&self.0)
    }
}

impl Note {
    /// `None` for a lone duration.
    pub fn pitch(&self) -> Option<Pitch> {
        child(&self.0)
    }

    /// `None` if the duration is left out.
    pub fn duration(&self) -> Option<Duration> {
        child(&self.0)
    }

    pub fn is_forced(&self) -> bool {
        self.has_mark(TokenKind::Exclamation)
    }

    pub fn is_cautionary(&self) -> bool {
        self.has_mark(TokenKind::Question)
    }

    fn has_mark(&self, mark: TokenKind) -> bool {
        tokens(&self.0).filter(|t| t.kind() == mark).count() % 2 == 1
    }
}

impl Rest {
    pub fn duration(&self) -> Option<Duration> {
        child(&self.0)
    }
}

impl Skip {
    pub fn duration(&self) -> Option<Duration> {
        child(&self.0)
    }
}

impl Pitch {
    pub fn note_name(&self, parse: &Parse) -> Option<NoteName> {
        let word = tokens(&self.0).find(|t| t.kind() == TokenKind::Word)?;
        match parse.resolution(&word)? {
            Resolution::NoteName(name) => Some(*name),
            Resolution::Binding(_) => None,
        }
    }

    pub fn octave(&self) -> i32 {
        tokens(&self.0).map(|t| match t.kind() {
            TokenKind::Quote => 1,
            TokenKind::Comma => -1,
            _ => 0
        }).sum()
    }
}

impl Duration {
    /// The duration log.
    pub fn log(&self, parse: &Parse) -> Option<i8> {
        let SyntaxElement::Token(base) = self.0.children_with_tokens().next()? else {
            return None;
        };
        match base.kind() {
            TokenKind::Unsigned => {
                let number = base.text().parse::<u32>().ok()?;
                Some(number.trailing_zeros() as i8)
            },
            TokenKind::EscapedWord => match parse.resolution(&base)? {
                Resolution::Binding(Binding::Duration { log }) => Some(*log),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn dots(&self) -> usize {
        tokens(&self.0).filter(|t| t.kind() == TokenKind::Dot).count()
    }

    /// Each `*` factor as `(numerator, denominator)`.
    pub fn multipliers(&self) -> impl Iterator<Item = Option<(u32, u32)>> {
        tokens(&self.0)
            .skip_while(|t| t.kind() != TokenKind::Star)
            .filter_map(|t| match t.kind() {
                TokenKind::Unsigned => Some(t.text().parse::<u32>().ok().map(|n| (n, 1))),
                TokenKind::Fraction => Some(fraction(t.text())),
                _ => None,
            })
    }
}

impl Call {
    /// The function's name without the backslash. e.g. `relative`.
    pub fn name(&self) -> Option<std::string::String> {
        let word = self.word()?;
        word.text().strip_prefix('\\').map(str::to_string)
    }

    /// What the name was bound to where the call was parsed.
    pub fn binding<'p>(&self, parse: &'p Parse) -> Option<&'p Binding> {
        match parse.resolution(&self.word()?)? {
            Resolution::Binding(binding) => Some(binding),
            Resolution::NoteName(_) => None,
        }
    }

    pub fn arguments(&self) -> impl Iterator<Item = Argument> {
        children(&self.0)
    }

    fn word(&self) -> Option<SyntaxToken> {
        tokens(&self.0).find(|t| t.kind() == TokenKind::EscapedWord)
    }
}

impl String {
    /// A string without its quotes and with its escapes decoded
    pub fn value(&self) -> Option<std::string::String> {
        let token = tokens(&self.0).next()?;
        match token.kind() {
            TokenKind::String => Some(unquote(token.text())),
            TokenKind::Word => Some(token.text().to_string()),
            _ => None,
        }
    }
}

impl Fraction {
    /// `3/4` is `(3, 4)`. `None` for any number too big for a `u32`.
    pub fn value(&self) -> Option<(u32, u32)> {
        let token = tokens(&self.0).find(|t| t.kind() == TokenKind::Fraction)?;
        fraction(token.text())
    }
}

impl NumberList {
    /// The numbers in order, or `None` for a number too big for a `u32`.
    pub fn numbers(&self) -> impl Iterator<Item = Option<u32>> {
        tokens(&self.0)
            .filter(|t| t.kind() == TokenKind::Unsigned)
            .map(|t| t.text().parse().ok())
    }
}

impl Mode {
    /// How far the mode raises or lowers each step of the scale on C.
    pub fn alterations(&self, parse: &Parse) -> Option<[Alteration; 7]> {
        let word = tokens(&self.0).find(|t| t.kind() == TokenKind::EscapedWord)?;
        match parse.resolution(&word)? {
            Resolution::Binding(Binding::Mode { alterations }) => Some(*alterations),
            _ => None,
        }
    }
}

/// The first child that is an `N`.
fn child<N: AstNode>(node: &SyntaxNode) -> Option<N> {
    node.children().find_map(N::cast)
}

/// Every child that is an `N`.
fn children<N: AstNode>(node: &SyntaxNode) -> impl Iterator<Item = N> {
    node.children().filter_map(N::cast)
}

/// The node's own tokens without trivia.
fn tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> {
    node.children_with_tokens().filter_map(|element| match element {
        SyntaxElement::Token(token) if !token.kind().is_trivia() => Some(token),
        _ => None,
    })
}

/// `3/4` as `(3, 4)`.
fn fraction(text: &str) -> Option<(u32, u32)> {
    let (num, den) = text.split_once('/')?;
    Some((num.parse().ok()?, den.parse().ok()?))
}

/// A string token's text without its quotes.
fn unquote(text: &str) -> std::string::String {
    let inner = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(text);
    let mut out = std::string::String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(c @ ('"' | '\\' | '\'')) => out.push(c),
            Some(c) => {
                out.push('\\');
                out.push(c);
            },
            None => out.push('\\'),
        }
    }
    out
}

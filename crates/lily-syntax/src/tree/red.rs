use std::fmt;
use std::fmt::Formatter;
use std::sync::Arc;

use super::NodeKind;
use super::green::{GreenElement, GreenNode, GreenToken};
use crate::source::{FileId, Span};
use crate::token::TokenKind;

#[derive(Clone)]
pub struct SyntaxNode(Arc<NodeData>);

struct NodeData {
    green: GreenNode,
    parent: Option<SyntaxNode>,
    file: FileId,
    offset: u32,
}

#[derive(Clone)]
pub struct SyntaxToken {
    green: GreenToken,
    parent: SyntaxNode,
    offset: u32,
}

#[derive(Clone, Debug)]
pub enum SyntaxElement {
    Node(SyntaxNode),
    Token(SyntaxToken),
}

impl SyntaxNode {
    pub fn new_root(green: GreenNode, file: FileId) -> SyntaxNode {
        SyntaxNode(Arc::new(NodeData { green, parent: None, file, offset: 0 }))
    }

    pub fn kind(&self) -> NodeKind {
        self.0.green.kind()
    }

    pub fn green(&self) -> &GreenNode {
        &self.0.green
    }

    pub fn parent(&self) -> Option<&SyntaxNode> {
        self.0.parent.as_ref()
    }

    pub fn span(&self) -> Span {
        Span {
            file: self.0.file,
            start: self.0.offset,
            end: self.0.offset + self.0.green.text_len(),
        }
    }

    // Child nodes and tokens, in order.
    pub fn children_with_tokens(&self) -> impl Iterator<Item = SyntaxElement> {
        self.green_children().map(|(offset, child)| match child {
            GreenElement::Node(green) => SyntaxElement::Node(self.child(green, offset)),
            GreenElement::Token(green) => SyntaxElement::Token(SyntaxToken {
                green: green.clone(),
                parent: self.clone(),
                offset,
            }),
        })
    }


    /// Child nodes only, in order.
    pub fn children(&self) -> impl Iterator<Item = SyntaxNode> {
        self.green_children()
            .filter_map(|(offset, child)| match child {
                GreenElement::Node(green) => Some(self.child(green, offset)),
                GreenElement::Token(_) => None,
            })
    }

    // The node's text, trivia included.
    pub fn text(&self) -> String {
        let mut text = String::with_capacity(self.0.green.text_len() as usize);
        push_text(&self.0.green, &mut text);
        text
    }

    /// Each green child, along with the offset where it starts.
    fn green_children(&self) -> impl Iterator<Item = (u32, &GreenElement)> {
        self.0.green.children().iter()
            .scan(self.0.offset, |offset, child| {
                let start = *offset;
                *offset += child.text_len();
                Some((start, child))
            })
    }

    fn child(&self, green: &GreenNode, offset: u32) -> SyntaxNode {
        SyntaxNode(Arc::new(NodeData {
            green: green.clone(),
            parent: Some(self.clone()),
            file: self.0.file,
            offset,
        }))
    }
}

impl SyntaxToken {
    pub fn kind(&self) -> TokenKind {
        self.green.kind()
    }

    pub fn text(&self) -> &str {
        self.green.text()
    }

    pub fn parent(&self) -> &SyntaxNode {
        &self.parent
    }

    pub fn span(&self) -> Span {
        Span {
            file: self.parent.0.file,
            start: self.offset,
            end: self.offset + self.green.text_len(),
        }
    }
}

fn push_text(green: &GreenNode, out: &mut String) {
    for child in green.children() {
        match child {
            GreenElement::Node(node) => push_text(node, out),
            GreenElement::Token(token) => out.push_str(token.text()),
        }
    }
}

impl fmt::Debug for SyntaxNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let span = self.span();
        write!(f, "{:?}@{}..{}", self.kind(), span.start, span.end)
    }
}

impl fmt::Debug for SyntaxToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let span = self.span();
        write!(f, "{:?}@{}..{} {:?}", self.kind(), span.start, span.end, self.text())
    }
}

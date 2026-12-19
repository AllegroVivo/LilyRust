use std::sync::Arc;

use super::NodeKind;
use crate::token::TokenKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GreenNode(Arc<GreenNodeData>);

/// The base data for a node.
#[derive(Debug, PartialEq, Eq, Hash)]
struct GreenNodeData {
    kind: NodeKind,
    text_len: u32,
    children: Box<[GreenElement]>,
}

/// A token with its kind and copy of its raw text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GreenToken {
    kind: TokenKind,
    text: Arc<str>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GreenElement {
    Node(GreenNode),
    Token(GreenToken),
}

impl GreenNode {
    pub fn kind(&self) -> NodeKind {
        self.0.kind
    }

    /// The length of all the text below this node, in bytes.
    pub fn text_len(&self) -> u32 {
        self.0.text_len
    }

    pub(crate) fn children(&self) -> &[GreenElement] {
        &self.0.children
    }
}

impl GreenToken {
    pub(crate) fn kind(&self) -> TokenKind {
        self.kind
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn text_len(&self) -> u32 {
        self.text.len() as u32
    }
}

impl GreenElement {
    pub(crate) fn text_len(&self) -> u32 {
        match self {
            GreenElement::Node(node) => node.text_len(),
            GreenElement::Token(token) => token.text_len(),
        }
    }
}

/// Builds a green tree bottom-up.
#[derive(Default)]
pub struct GreenBuilder {
    /// Nodes that are still open, innermost last. (kind, index in `children`)
    open: Vec<(NodeKind, usize)>,
    /// The completed children of every open node, in order.
    children: Vec<GreenElement>,
}

/// A position in a [`GreenBuilder`].
#[derive(Copy, Clone, Debug)]
pub struct Checkpoint(usize);

impl GreenBuilder {
    pub fn new() -> GreenBuilder {
        GreenBuilder::default()
    }

    pub fn start_node(&mut self, kind: NodeKind) {
        self.open.push((kind, self.children.len()));
    }

    pub fn token(&mut self, kind: TokenKind, text: &str) {
        let token = GreenToken { kind, text: text.into() };
        self.children.push(GreenElement::Token(token));
    }

    /// Closes the innermost open node.
    pub fn finish_node(&mut self) {
        let (kind, first) = self.open.pop().expect("finish_node needs an open node");
        let children: Box<[GreenElement]> = self.children.drain(first..).collect();
        let text_len = children.iter().map(GreenElement::text_len).sum();
        let node = GreenNodeData { kind, text_len, children };
        self.children.push(GreenElement::Node(GreenNode(Arc::new(node))));
    }

    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint(self.children.len())
    }

    /// Opens a node at `checkpoint`, which must be inside the innermost open node.
    pub fn start_node_at(&mut self, checkpoint: Checkpoint, kind: NodeKind) {
        let Checkpoint(at) = checkpoint;
        assert!(at <= self.children.len(), "checkpoint is no longer valid");
        if let Some(&(_, first)) = self.open.last() {
            assert!(at >= first, "checkpoint is outside the innermost open node");
        }
        self.open.push((kind, at));
    }

    /// The finished tree. Panics unless every node is closed and exactly one root node
    /// was built.
    pub fn finish(mut self) -> GreenNode {
        assert!(self.open.is_empty(), "finished with nodes still open");
        assert_eq!(self.children.len(), 1, "finish requires exactly one root node");
        match self.children.pop() {
            Some(GreenElement::Node(node)) => node,
            _ => panic!("the root must be a node, not a token"),
        }
    }
}

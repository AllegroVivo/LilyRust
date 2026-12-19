//! The green/red syntax tree, built by hand with `GreenBuilder` (D16).

mod common;

use common::dump;
use lily_syntax::{
    FileId, GreenBuilder, GreenNode, NodeKind as N, SourceMap, SyntaxElement, SyntaxNode,
    SyntaxToken, TokenKind as T,
};

const SAMPLE: &str = "{ c'4 % tonic\n}\n";

/// `SAMPLE`, built the way the parser will build it. No node starts or ends with trivia:
/// whitespace and comments between siblings belong to the parent.
fn sample() -> GreenNode {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    b.start_node(N::Sequential);
    b.token(T::LBrace, "{");
    b.token(T::Whitespace, " ");
    b.start_node(N::Note);
    b.start_node(N::Pitch);
    b.token(T::Word, "c");
    b.token(T::Quote, "'");
    b.finish_node();
    b.start_node(N::Duration);
    b.token(T::Unsigned, "4");
    b.finish_node();
    b.finish_node();
    b.token(T::Whitespace, " ");
    b.token(T::LineComment, "% tonic");
    b.token(T::Whitespace, "\n");
    b.token(T::RBrace, "}");
    b.finish_node();
    b.token(T::Whitespace, "\n");
    b.finish_node();
    b.finish()
}

fn file_id() -> FileId {
    let mut map = SourceMap::default();
    map.add("test.ly", SAMPLE)
}

fn root() -> SyntaxNode {
    SyntaxNode::new_root(sample(), file_id())
}

/// The first child node of `node` with kind `kind`.
fn child(node: &SyntaxNode, kind: N) -> SyntaxNode {
    node.children()
        .find(|c| c.kind() == kind)
        .unwrap_or_else(|| panic!("{node:?} has no {kind:?} child"))
}

fn tokens(node: &SyntaxNode) -> Vec<SyntaxToken> {
    node.children_with_tokens()
        .filter_map(|e| match e {
            SyntaxElement::Token(t) => Some(t),
            SyntaxElement::Node(_) => None,
        })
        .collect()
}

#[test]
fn dump_of_a_hand_built_tree() {
    insta::assert_snapshot!(dump(&root()), @r#"
    File @0..16
      Sequential @0..15
        LBrace @0..1 "{"
        Whitespace @1..2 " "
        Note @2..5
          Pitch @2..4
            Word @2..3 "c"
            Quote @3..4 "'"
          Duration @4..5
            Unsigned @4..5 "4"
        Whitespace @5..6 " "
        LineComment @6..13 "% tonic"
        Whitespace @13..14 "\n"
        RBrace @14..15 "}"
      Whitespace @15..16 "\n"
    "#);
}

#[test]
fn text_round_trips() {
    let root = root();
    assert_eq!(root.text(), SAMPLE);
    assert_eq!(root.green().text_len() as usize, SAMPLE.len());
    let note = child(&child(&root, N::Sequential), N::Note);
    assert_eq!(note.text(), "c'4");
}

#[test]
fn spans_are_absolute_and_carry_the_file() {
    let root = root();
    let file = file_id();
    let seq = child(&root, N::Sequential);
    let note = child(&seq, N::Note);
    let pitch = child(&note, N::Pitch);
    let duration = child(&note, N::Duration);

    for (node, start, end) in [(&root, 0, 16), (&seq, 0, 15), (&note, 2, 5), (&pitch, 2, 4), (&duration, 4, 5)] {
        let span = node.span();
        assert_eq!((span.file, span.start, span.end), (file, start, end), "{node:?}");
    }

    let quote = &tokens(&pitch)[1];
    assert_eq!(quote.kind(), T::Quote);
    assert_eq!((quote.span().start, quote.span().end), (3, 4));
    assert_eq!(quote.span().file, file);
}

#[test]
fn parents_lead_back_to_the_root() {
    let root = root();
    let note = child(&child(&root, N::Sequential), N::Note);
    let word = tokens(&child(&note, N::Pitch)).remove(0);
    assert_eq!(word.text(), "c");

    let mut kinds = vec![];
    let mut node = Some(word.parent().clone());
    while let Some(n) = node {
        kinds.push(n.kind());
        node = n.parent().cloned();
    }
    assert_eq!(kinds, [N::Pitch, N::Note, N::Sequential, N::File]);
    assert!(root.parent().is_none());
}

#[test]
fn children_skip_tokens_and_children_with_tokens_keep_order() {
    let seq = child(&root(), N::Sequential);
    let nodes: Vec<N> = seq.children().map(|n| n.kind()).collect();
    assert_eq!(nodes, [N::Note]);

    let all: Vec<String> = seq
        .children_with_tokens()
        .map(|e| match e {
            SyntaxElement::Node(n) => format!("{:?}", n.kind()),
            SyntaxElement::Token(t) => format!("{:?}", t.kind()),
        })
        .collect();
    assert_eq!(
        all,
        ["LBrace", "Whitespace", "Note", "Whitespace", "LineComment", "Whitespace", "RBrace"]
    );
}

#[test]
fn debug_forms_are_short() {
    let root = root();
    let note = child(&child(&root, N::Sequential), N::Note);
    assert_eq!(format!("{note:?}"), "Note@2..5");
    let word = tokens(&child(&note, N::Pitch)).remove(0);
    assert_eq!(format!("{word:?}"), r#"Word@2..3 "c""#);
}

/// The parser reads a pitch before it knows whether a note or a bare pitch argument
/// follows. A checkpoint lets it wrap what it already built.
#[test]
fn checkpoint_wraps_children_added_since() {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    let checkpoint = b.checkpoint();
    b.start_node(N::Pitch);
    b.token(T::Word, "c");
    b.finish_node();
    b.start_node_at(checkpoint, N::Note);
    b.start_node(N::Duration);
    b.token(T::Unsigned, "4");
    b.finish_node();
    b.finish_node();
    b.finish_node();

    let mut map = SourceMap::default();
    let id = map.add("test.ly", "c4");
    insta::assert_snapshot!(dump(&SyntaxNode::new_root(b.finish(), id)), @r#"
    File @0..2
      Note @0..2
        Pitch @0..1
          Word @0..1 "c"
        Duration @1..2
          Unsigned @1..2 "4"
    "#);
}

fn note(text: &str, duration: &str) -> GreenNode {
    let mut b = GreenBuilder::new();
    b.start_node(N::Note);
    b.start_node(N::Pitch);
    b.token(T::Word, text);
    b.finish_node();
    b.start_node(N::Duration);
    b.token(T::Unsigned, duration);
    b.finish_node();
    b.finish_node();
    b.finish()
}

#[test]
fn equal_subtrees_compare_equal() {
    assert_eq!(note("c", "4"), note("c", "4"));
    assert_ne!(note("c", "4"), note("d", "4"));
    assert_ne!(note("c", "4"), note("c", "2"));
    let a = note("c", "4");
    assert_eq!(a.clone(), a);
}

#[test]
fn trees_can_cross_threads() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<GreenNode>();
    send_sync::<SyntaxNode>();
    send_sync::<SyntaxToken>();
    send_sync::<SyntaxElement>();

    let root = root();
    let text = std::thread::spawn(move || root.text()).join().unwrap();
    assert_eq!(text, SAMPLE);
}

#[test]
fn an_empty_node_is_allowed() {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    b.finish_node();
    let green = b.finish();
    assert_eq!(green.kind(), N::File);
    assert_eq!(green.text_len(), 0);
}

#[test]
#[should_panic(expected = "finish_node needs an open node")]
fn finish_node_without_an_open_node_panics() {
    GreenBuilder::new().finish_node();
}

#[test]
#[should_panic(expected = "finished with nodes still open")]
fn finish_with_an_open_node_panics() {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    b.finish();
}

#[test]
#[should_panic(expected = "finish requires exactly one root node")]
fn finish_with_two_roots_panics() {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    b.finish_node();
    b.start_node(N::File);
    b.finish_node();
    b.finish();
}

#[test]
#[should_panic(expected = "the root must be a node")]
fn a_token_as_root_panics() {
    let mut b = GreenBuilder::new();
    b.token(T::Word, "c");
    b.finish();
}

#[test]
#[should_panic(expected = "checkpoint is outside the innermost open node")]
fn checkpoint_from_outside_the_open_node_panics() {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    let checkpoint = b.checkpoint();
    b.token(T::Whitespace, " ");
    b.start_node(N::Sequential);
    b.start_node_at(checkpoint, N::Note);
}

/// Caught only when the closed node had shrunk the builder below the checkpoint, as here.
#[test]
#[should_panic(expected = "checkpoint is no longer valid")]
fn checkpoint_into_a_closed_node_panics() {
    let mut b = GreenBuilder::new();
    b.start_node(N::File);
    b.start_node(N::Sequential);
    b.token(T::LBrace, "{");
    b.token(T::Whitespace, " ");
    let checkpoint = b.checkpoint();
    b.token(T::RBrace, "}");
    b.finish_node();
    b.start_node_at(checkpoint, N::Note);
}

use std::collections::VecDeque;
use std::iter;
use std::mem;
use std::rc::Rc;

use lily_syntax::{Diagnostics, Span};

use super::paper_column::PaperColumns;
use super::timing::Timing;
use super::{Translator, event_classes};
use crate::{GrobId, GrobKind, Grobs, Moment, Music, PropertyMap, Rational, Symbol, Value};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ContextId(usize);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Source {
    pub context: ContextId,
    pub translator: Symbol,
}

pub struct ContextDef {
    pub name: Symbol,
    /// The kind of context made below this one for music that needs a bottom context.
    pub default_child: Option<Symbol>,
    /// The translators in each context of this kind.
    pub consists: Vec<Symbol>,
    /// What each context of this kind starts with.
    pub properties: PropertyMap,
}

type MakeTranslator = Box<dyn Fn() -> Box<dyn Translator>>;

/// The kinds of context and the translators they can name.
pub struct Layout {
    contexts: Vec<ContextDef>,
    translators: Vec<(Symbol, MakeTranslator)>,
}

impl Layout {
    pub fn context(&self, name: Symbol) -> Option<&ContextDef> {
        self.contexts.iter().find(|def| def.name == name)
    }

    pub fn context_mut(&mut self, name: Symbol) -> Option<&mut ContextDef> {
        self.contexts.iter_mut().find(|def| def.name == name)
    }

    pub fn add_translator(
        &mut self,
        name: Symbol,
        make: impl Fn() -> Box<dyn Translator> + 'static,
    ) {
        self.translators.push((name, Box::new(make)))
    }

    fn make_translator(&self, name: Symbol) -> Box<dyn Translator> {
        let (_, make) = self.translators.iter().find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("no translator named {}", name.name()));
        make()
    }
}

impl Default for Layout {
    fn default() -> Layout {
        let exact = |n: i64| Value::Exact(Rational::from(n));
        let mut score = PropertyMap::default();
        for (key, value) in [
            ("timeSignatureFraction", Value::Pair(Rc::new((exact(4), exact(4))))),
            ("clefGlyph", Value::String("clefs.G".into())),
            ("clefPosition", exact(-2)),
            ("middleCClefPosition", exact(-6)),
            ("middleCPosition", exact(-6)),
        ] {
            score.set(Symbol::new(key), value);
        }
        let mut layout = Layout {
            contexts: vec![
                def("Global", Some("Score"), &[], PropertyMap::default()),
                def("Score", Some("Staff"), &["Paper_column_engraver", "Timing_translator"], score),
                def("Staff", Some("Voice"), &[], PropertyMap::default()),
                def("Voice", None, &[], PropertyMap::default()),
            ],
            translators: Vec::new(),
        };
        layout.add_translator(Symbol::new("Paper_column_engraver"), || {
            Box::new(PaperColumns::default())
        });
        layout.add_translator(Symbol::new("Timing_translator"), || Box::new(Timing::new()));
        layout
    }
}

fn def(
    name: &str,
    default_child: Option<&str>,
    consists: &[&str],
    properties: PropertyMap,
) -> ContextDef {
    ContextDef {
        name: Symbol::new(name),
        default_child: default_child.map(Symbol::new),
        consists: consists.iter().map(|name| Symbol::new(name)).collect(),
        properties,
    }
}

pub struct Translation<'a> {
    layout: &'a Layout,
    contexts: Vec<Context>,
    now: Moment,
    moments: Vec<Moment>,
    grobs: Grobs,
    /// The translator whose hook is currently running.
    running: Option<Maker>,
    diagnostics: &'a mut Diagnostics,
}

type Maker = (ContextId, usize);

struct Context {
    name: Symbol,
    parent: Option<ContextId>,
    children: Vec<ContextId>,
    properties: PropertyMap,
    translators: Vec<(Symbol, Box<dyn Translator>)>,
    pending: VecDeque<(GrobId, Maker)>,
}

impl<'a> Translation<'a> {
    pub(super) fn new(layout: &'a Layout, diagnostics: &'a mut Diagnostics) -> Translation<'a> {
        let (contexts, moments, now) = (Vec::new(), Vec::new(), Moment::ZERO);
        let (grobs, running) = (Grobs::default(), None);
        Translation { layout, contexts, now, moments, grobs, running, diagnostics }
    }

    pub(super) fn finish(self) -> Grobs {
        self.grobs
    }

    pub fn now(&self) -> Moment {
        self.now
    }

    /// Asks for a timestep at `moment`.
    pub fn add_moment(&mut self, moment: Moment) {
        self.moments.push(moment);
    }

    /// Moves on to the next timestep
    pub(super) fn advance(&mut self, pending: Moment) {
        let now = self.now;
        self.moments.retain(|&moment| moment > now);
        self.now = self.moments.iter().copied().fold(pending, Moment::min);
    }

    /// The kind of context `context` is.
    pub fn name(&self, context: ContextId) -> Symbol {
        self.contexts[context.0].name
    }

    pub fn parent(&self, context: ContextId) -> Option<ContextId> {
        self.contexts[context.0].parent
    }

    /// `key` in `context`, or else in the nearest context above it that has it.
    pub fn get(&self, context: ContextId, key: Symbol) -> Option<&Value> {
        self.ancestors(context).find_map(|id| self.contexts[id.0].properties.get(key))
    }

    pub fn set(&mut self, context: ContextId, key: Symbol, value: Value) {
        self.contexts[context.0].properties.set(key, value);
    }

    pub fn warning(&mut self, span: Span, message: impl Into<String>) {
        self.diagnostics.warning(span, message);
    }

    pub fn grobs(&self) -> &Grobs {
        &self.grobs
    }

    pub fn grobs_mut(&mut self) -> &mut Grobs {
        &mut self.grobs
    }

    /// Makes an item of kind `name` for the translator whose hook is running.
    pub fn make_item(&mut self, name: &str) -> GrobId {
        let maker = self.running.expect("only translators make grobs");
        let grob = self.grobs.add(name);
        assert_eq!(self.grobs.def(grob).kind, GrobKind::Item, "{name} is a spanner");
        let chain: Vec<ContextId> = self.ancestors(maker.0).collect();
        for id in chain {
            self.contexts[id.0].pending.push_back((grob, maker));
        }
        grob
    }

    /// Makes a context of kind `name` below `parent`.
    pub(super) fn create(&mut self, parent: Option<ContextId>, name: Symbol) -> ContextId {
        let layout = self.layout;
        let def = layout.context(name)
            .unwrap_or_else(|| panic!("no context named {}", name.name()));
        let id = ContextId(self.contexts.len());
        self.contexts.push(Context {
            name,
            parent,
            children: Vec::new(),
            properties: def.properties.clone(),
            translators: Vec::new(),
            pending: VecDeque::new(),
        });
        if let Some(parent) = parent {
            self.contexts[parent.0].children.push(id);
        }
        if name == Symbol::new("Score") {
            let system = self.grobs.add("System");
            self.set(id, Symbol::new("rootSystem"), Value::Grob(system));
        }
        self.contexts[id.0].translators =
            def.consists.iter().map(|&name| (name, layout.make_translator(name))).collect();
        self.with_translators(id, |translator, cx| translator.initialize(cx, id));
        id
    }

    /// The context music below `context` plays in when it needs a bottom context
    pub(super) fn bottom(&mut self, context: ContextId) -> ContextId {
        self.make_below(context, None)
    }

    /// The context of kind `name` that is `from` or above it, else the first one below it,
    /// else a new one made below `from` through default children.
    pub(super) fn find_or_create(&mut self, from: ContextId, name: Symbol) -> ContextId {
        if let Some(found) = self.ancestors(from).find(|&id| self.name(id) == name) {
            return found;
        }
        match self.find_below(from, name) {
            Some(found) => found,
            None => self.make_below(from, Some(name)),
        }
    }

    /// Whether `context` is somewhere below `ancestor`.
    pub(super) fn is_below(&self, context: ContextId, ancestor: ContextId) -> bool {
        self.ancestors(context).skip(1).any(|id| id == ancestor)
    }

    /// Sends `event` to `context`.
    pub(super) fn send(&mut self, context: ContextId, event: &Music) {
        let classes = event_classes(event);
        let mut chain: Vec<ContextId> = self.ancestors(context).collect();
        chain.reverse();
        for id in chain {
            self.with_translators(id, |translator, cx| {
                for &class in translator.listens_to() {
                    if classes.contains(&class) {
                        translator.listen(cx, id, event, class);
                    }
                }
            })
        }
    }

    /// Tells translators about the grobs made since the last time. Each context in turn
    /// acknowledges the grobs made in it or below it, in the order they were made, with
    /// `process_acknowledged` before and after, until its translators make no more.
    pub(super) fn acknowledge_grobs(&mut self) {
        for id in self.tree(true) {
            loop {
                self.with_translators(id, |translator, cx| translator.process_acknowledged(cx, id));
                if self.contexts[id.0].pending.is_empty() {
                    break;
                }
                while let Some((grob, maker)) = self.contexts[id.0].pending.pop_front() {
                    let (context, index) = maker;
                    let translator = self.contexts[context.0].translators[index].0;
                    let source = Source { context, translator };
                    let interfaces = self.grobs.def(grob).interfaces;
                    self.with_translators(id, |translator, cx| {
                        if cx.running == Some(maker) {
                            return;
                        }
                        for &interface in interfaces {
                            if translator.acknowledges().contains(&interface) {
                                translator.acknowledge(cx, id, grob, interface, source);
                            }
                        }
                    });
                }
            }
        }
    }

    /// Runs `hook` for every translator, those in a context before those below it.
    pub(super) fn each_parent_first(
        &mut self,
        mut hook: impl FnMut(&mut dyn Translator, &mut Self, ContextId),
    ) {
        for id in self.tree(false) {
            self.with_translators(id, |translator, cx| hook(translator, cx, id));
        }
    }

    /// Runs `hook` for every translator, those in a context after those below it.
    pub(super) fn each_child_first(
        &mut self,
        mut hook: impl FnMut(&mut dyn Translator, &mut Self, ContextId),
    ) {
        for id in self.tree(true) {
            self.with_translators(id, |translator, cx| hook(translator, cx, id));
        }
    }

    /// The first context of kind `name` below `context`, depth first.
    fn find_below(&self, context: ContextId, name: Symbol) -> Option<ContextId> {
        self.contexts[context.0].children.iter().find_map(|&child| {
            if self.name(child) == name { Some(child) } else { self.find_below(child, name) }
        })
    }

    /// `context`, then each context above it.
    fn ancestors(&self, context: ContextId) -> impl Iterator<Item = ContextId> {
        iter::successors(Some(context), |&id| self.parent(id))
    }

    /// Makes default children below `context` until one is of kind `name` or has no default child.\
    fn make_below(&mut self, mut context: ContextId, name: Option<Symbol>) -> ContextId {
        let layout = self.layout;
        while Some(self.name(context)) != name
            && let Some(def) = layout.context(self.name(context))
            && let Some(child) = def.default_child
        {
            context = self.create(Some(context), child);
        }
        context
    }

    /// Every context from the top down.
    fn tree(&self, children_first: bool) -> Vec<ContextId> {
        fn walk(cx: &Translation, id: ContextId, children_first: bool, out: &mut Vec<ContextId>) {
            if !children_first {
                out.push(id);
            }
            for &child in &cx.contexts[id.0].children {
                walk(cx, child, children_first, out);
            }
            if children_first {
                out.push(id);
            }
        }
        let mut out = Vec::new();
        walk(self, ContextId(0), children_first, &mut out);
        out
    }

    /// Runs `hook` for each translator in `context`.
    fn with_translators(
        &mut self,
        context: ContextId,
        mut hook: impl FnMut(&mut dyn Translator, &mut Self),
    ) {
        let mut translators = mem::take(&mut self.contexts[context.0].translators);
        for (index, (_, translator)) in translators.iter_mut().enumerate() {
            self.running = Some((context, index));
            hook(translator.as_mut(), self);
        }
        self.running = None;
        self.contexts[context.0].translators = translators;
    }
}

use std::collections::{HashMap, VecDeque};
use std::iter;
use std::mem;
use std::rc::Rc;

use lily_font::Font;
use lily_syntax::{Diagnostics, Span};

use super::accidental::Accidentals;
use super::axis_group::AxisGroups;
use super::bar::BarLines;
use super::barnumber::BarNumbers;
use super::break_align::BreakAlignments;
use super::clef::Clefs;
use super::dot_column::DotColumns;
use super::dots::Dots;
use super::ledger_line::LedgerLines;
use super::key::KeySignatures;
use super::note_spacing::NoteSpacings;
use super::noteheads::NoteHeads;
use super::paper_column::PaperColumns;
use super::rest::Rests;
use super::rhythmic_column::RhythmicColumns;
use super::separating_line_group::StaffSpacings;
use super::spacing::Spacings;
use super::staff_collecting::StavesFound;
use super::staff_symbol::StaffSymbols;
use super::stem::Stems;
use super::system_start_delimiter::SystemStartDelimiters;
use super::timesignature::TimeSignatures;
use super::timing::Timing;
use super::vertical_align::VerticalAlignments;
use super::{Translator, event_classes};
use crate::{
    Axis, GrobId, GrobKind, Grobs, Metrics, Moment, Music, PropertyMap, Rational, Side, Symbol, Value,
};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ContextId(usize);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Source {
    pub context: ContextId,
    pub translator: Symbol,
    /// The translator's place in its context.
    index: usize,
}

pub struct ContextDef {
    pub name: Symbol,
    /// Other names it can be found by.
    pub aliases: Vec<Symbol>,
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
    /// The music font's metrics, Bravura's unless set.
    metrics: &'static dyn Metrics,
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

    pub fn metrics(&self) -> &'static dyn Metrics {
        self.metrics
    }

    pub fn set_metrics(&mut self, metrics: &'static dyn Metrics) {
        self.metrics = metrics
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
        let visibility = |end, unbroken, begin| {
            Value::Vector(Rc::from([Value::Bool(end), Value::Bool(unbroken), Value::Bool(begin)]))
        };
        let mut score = PropertyMap::default();
        for (key, value) in [
            ("timeSignatureFraction", Value::Pair(Rc::new((exact(4), exact(4))))),
            ("clefGlyph", Value::String("clefs.G".into())),
            ("clefPosition", exact(-2)),
            ("middleCClefPosition", exact(-6)),
            ("middleCPosition", exact(-6)),
            ("measureBarType", Value::String("|".into())),
            ("forbidBreakBetweenBarLines", Value::Bool(true)),
            ("explicitClefVisibility", visibility(true, true, true)),
            ("explicitKeySignatureVisibility", visibility(true, true, true)),
            ("initialTimeSignatureVisibility", visibility(false, true, true)),
        ] {
            score.set(Symbol::new(key), value);
        }
        let staff = &[
            "Bar_engraver",
            "Separating_line_group_engraver",
            "Dot_column_engraver",
            "Staff_collecting_engraver",
            "Clef_engraver",
            "Key_engraver",
            "Time_signature_engraver",
            "Ledger_line_engraver",
            "Staff_symbol_engraver",
            "Accidental_engraver",
            "Axis_group_engraver",
        ];
        let voice = &[
            "Note_heads_engraver",
            "Dots_engraver",
            "Rest_engraver",
            "Stem_engraver",
            "Rhythmic_column_engraver",
            "Note_spacing_engraver",
        ];
        let mut layout = Layout {
            contexts: vec![
                def("Global", Some("Score"), &[], PropertyMap::default()),
                def(
                    "Score",
                    Some("Staff"),
                    &[
                        "Paper_column_engraver",
                        "Staff_collecting_engraver",
                        "Timing_translator",
                        "System_start_delimiter_engraver",
                        "Break_align_engraver",
                        "Spacing_engraver",
                        "Vertical_align_engraver",
                        "Bar_number_engraver",
                    ],
                    score
                ),
                def("Staff", Some("Voice"), staff, PropertyMap::default()),
                def("Voice", None, voice, PropertyMap::default()),
            ],
            translators: Vec::new(),
            metrics: Font::bravura(),
        };
        let score = layout.context_mut(Symbol::new("Score")).expect("made above");
        score.aliases.push(Symbol::new("Timing"));
        layout.add_translator(Symbol::new("Paper_column_engraver"), || {
            Box::new(PaperColumns::default())
        });
        layout.add_translator(Symbol::new("Timing_translator"), || Box::new(Timing::new()));
        layout.add_translator(Symbol::new("Note_heads_engraver"), || Box::new(NoteHeads::default()));
        layout.add_translator(Symbol::new("Rest_engraver"), || Box::new(Rests::default()));
        layout.add_translator(Symbol::new("Stem_engraver"), || Box::new(Stems::default()));
        layout.add_translator(Symbol::new("Rhythmic_column_engraver"), || {
            Box::new(RhythmicColumns::default())
        });
        layout.add_translator(Symbol::new("Dots_engraver"), || Box::new(Dots));
        layout.add_translator(Symbol::new("Note_spacing_engraver"), || {
            Box::new(NoteSpacings::default())
        });
        layout.add_translator(Symbol::new("Dot_column_engraver"), || Box::new(DotColumns::default()));
        layout.add_translator(Symbol::new("Ledger_line_engraver"), || {
            Box::new(LedgerLines::default())
        });
        layout.add_translator(Symbol::new("System_start_delimiter_engraver"), || {
            Box::new(SystemStartDelimiters::default())
        });
        layout.add_translator(Symbol::new("Spacing_engraver"), || Box::new(Spacings::default()));
        layout.add_translator(Symbol::new("Vertical_align_engraver"), || {
            Box::new(VerticalAlignments::default())
        });
        layout.add_translator(Symbol::new("Staff_symbol_engraver"), || {
            Box::new(StaffSymbols::default())
        });
        layout.add_translator(Symbol::new("Accidental_engraver"), || {
            Box::new(Accidentals::default())
        });
        layout.add_translator(Symbol::new("Axis_group_engraver"), || Box::new(AxisGroups::default()));
        layout.add_translator(Symbol::new("Bar_engraver"), || Box::new(BarLines));
        layout.add_translator(Symbol::new("Separating_line_group_engraver"), || {
            Box::new(StaffSpacings::default())
        });
        layout.add_translator(Symbol::new("Staff_collecting_engraver"), || Box::new(StavesFound));
        layout.add_translator(Symbol::new("Clef_engraver"), || Box::new(Clefs::default()));
        layout.add_translator(Symbol::new("Key_engraver"), || Box::new(KeySignatures::default()));
        layout.add_translator(Symbol::new("Time_signature_engraver"), || {
            Box::new(TimeSignatures::default())
        });
        layout.add_translator(Symbol::new("Break_align_engraver"), || {
            Box::new(BreakAlignments::default())
        });
        layout.add_translator(Symbol::new("Bar_number_engraver"), || Box::new(BarNumbers));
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
        aliases: Vec::new(),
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
    ///  Grobs made this timestep.
    made: Vec<GrobId>,
    /// The translator whose hook is currently running.
    running: Option<Maker>,
    /// Where the music currently being played is located.
    pub(super) playing: Option<Span>,
    diagnostics: &'a mut Diagnostics,
}

type Maker = (ContextId, usize);

struct Context {
    name: Symbol,
    parent: Option<ContextId>,
    children: Vec<ContextId>,
    properties: PropertyMap,
    /// Where the music that set each property is located.
    origins: HashMap<Symbol, Span>,
    translators: Vec<(Symbol, Box<dyn Translator>)>,
    pending: VecDeque<(GrobId, Maker)>,
}

impl<'a> Translation<'a> {
    pub(super) fn new(layout: &'a Layout, diagnostics: &'a mut Diagnostics) -> Translation<'a> {
        let (contexts, moments, now) = (Vec::new(), Vec::new(), Moment::ZERO);
        let (grobs, made, running, playing) = (Grobs::default(), Vec::new(), None, None);
        Translation { layout, contexts, now, moments, grobs, made, running, playing, diagnostics }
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

    fn answers_to(&self, context: ContextId, name: Symbol) -> bool {
        let kind = self.name(context);
        kind == name || self.layout.context(kind).is_some_and(|def| def.aliases.contains(&name))
    }

    pub fn parent(&self, context: ContextId) -> Option<ContextId> {
        self.contexts[context.0].parent
    }

    /// `key` in `context`, or else in the nearest context above it that has it.
    pub fn get(&self, context: ContextId, key: Symbol) -> Option<&Value> {
        self.ancestors(context).find_map(|id| self.contexts[id.0].properties.get(key))
    }

    pub fn origin(&self, context: ContextId, key: Symbol) -> Option<Span> {
        let has_key = |id: &ContextId| self.contexts[id.0].properties.get(key).is_some();
        let context = self.ancestors(context).find(has_key)?;
        self.contexts[context.0].origins.get(&key).copied()
    }

    pub fn set(&mut self, context: ContextId, key: Symbol, value: Value) {
        let context = &mut self.contexts[context.0];
        context.properties.set(key, value);
        match self.playing {
            Some(origin) => context.origins.insert(key, origin),
            None => context.origins.remove(&key),
        };
    }

    pub fn unset(&mut self, context: ContextId, key: Symbol) {
        self.contexts[context.0].properties.remove(key);
    }

    /// Whether `key` is `#t` in `context` or its nearest parent.
    pub fn is_true(&self, context: ContextId, key: Symbol) -> bool {
        self.get(context, key) == Some(&Value::Bool(true))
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
    pub fn make_item(&mut self, name: &str, cause: Option<Value>) -> GrobId {
        self.make_grob(name, GrobKind::Item, cause, self.running)
    }

    pub fn make_spanner(&mut self, name: &str, cause: Option<Value>) -> GrobId {
        self.make_grob(name, GrobKind::Spanner, cause, self.running)
    }

    /// Makes an item of kind `name` as if `source` had made it.
    pub fn make_item_for(&mut self, source: Source, name: &str, cause: Option<Value>) -> GrobId {
        self.make_grob(name, GrobKind::Item, cause, Some((source.context, source.index)))
    }

    pub fn command_column(&self, context: ContextId) -> GrobId {
        self.column(context, "currentCommandColumn")
    }

    /// The musical column of the current timestep.
    pub fn musical_column(&self, context: ContextId) -> GrobId {
        self.column(context, "currentMusicalColumn")
    }

    /// Starts a spanner of kind `name` at the command column of the current timestep.
    pub fn start_spanner(&mut self, name: &str, context: ContextId) -> GrobId {
        let spanner = self.make_spanner(name, None);
        let column = self.command_column(context);
        self.grobs.set_bound(spanner, Side::Left, column);
        spanner
    }

    /// Ends `spanner` at the command column of the current timestep.
    pub fn end_spanner(&mut self, spanner: GrobId, context: ContextId) {
        let column = self.command_column(context);
        self.grobs.set_bound(spanner, Side::Right, column);
    }

    pub fn column(&self, context: ContextId, key: &str) -> GrobId {
        match self.get(context, Symbol::new(key)) {
            Some(&Value::Grob(column)) => column,
            _ => panic!("the Score makes the columns"),
        }
    }

    fn make_grob(
        &mut self,
        name: &str,
        kind: GrobKind,
        cause: Option<Value>,
        maker: Option<Maker>
    ) -> GrobId {
        let maker = maker.expect("only translators make grobs");
        let grob = self.grobs.add(name);
        assert_eq!(self.grobs.def(grob).kind, kind, "{name} is the wrong kind of grob");
        if let Some(cause) = cause {
            self.grobs.set(grob, Symbol::new("cause"), cause);
        }
        self.made.push(grob);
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
            origins: HashMap::new(),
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
        if let Some(found) = self.ancestors(from).find(|&id| self.answers_to(id, name)) {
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
    /// acknowledges the grobs made in it or below it, with `process_acknowledged` before
    /// and after, until its translators make no more.
    pub(super) fn acknowledge_grobs(&mut self) {
        loop {
            for id in self.tree(true) {
                loop {
                    self.with_translators(id, |translator, cx| translator.process_acknowledged(cx, id));
                    if self.contexts[id.0].pending.is_empty() {
                        break;
                    }
                    while let Some((grob, maker)) = self.contexts[id.0].pending.pop_front() {
                        let (context, index) = maker;
                        let translator = self.contexts[context.0].translators[index].0;
                        let source = Source { context, translator, index };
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
            if self.contexts.iter().all(|context| context.pending.is_empty()){
                break;
            }
        }
    }

    /// Ends the timestep for the Score.
    pub(super) fn hang_from_system(&mut self, score:ContextId) {
        let Some(&Value::Grob(system)) = self.get(score, Symbol::new("rootSystem")) else {
            panic!("the Score made a System");
        };
        for grob in mem::take(&mut self.made) {
            if self.grobs.parent(grob, Axis::Y).is_none() {
                self.grobs.set_parent(grob, Axis::Y, system);
            }
        }
    }

    /// Finalizes and removes each context that isn't one of `used` or above one, children first.
    pub(super) fn remove_unused(&mut self, used: &[ContextId]) {
        let kept: Vec<ContextId> = used.iter().flat_map(|&id| self.ancestors(id)).collect();
        for id in self.tree(true) {
            if kept.contains(&id) {
                continue;
            }
            self.with_translators(id, |translator, cx| translator.finalize(cx, id));
            if let Some(parent) = self.parent(id) {
                self.contexts[parent.0].children.retain(|&child| child != id);
            }
            self.contexts[id.0].translators.clear();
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
            if self.answers_to(child, name) { Some(child) } else { self.find_below(child, name) }
        })
    }

    /// `context`, then each context above it.
    fn ancestors(&self, context: ContextId) -> impl Iterator<Item = ContextId> {
        iter::successors(Some(context), |&id| self.parent(id))
    }

    /// Makes default children below `context` until one is of kind `name` or has no default child.\
    fn make_below(&mut self, mut context: ContextId, name: Option<Symbol>) -> ContextId {
        let layout = self.layout;
        while !name.is_some_and(|name| self.answers_to(context, name))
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

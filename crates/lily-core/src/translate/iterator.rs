use std::rc::Rc;

use super::timing::measure_length;
use super::{ContextId, Translation};
use crate::value::Call;
use crate::{Moment, Music, Procedure, Rational, Symbol, Value};

pub(super) trait MusicIterator {
    fn pending(&self) -> Option<Moment>;

    fn process(&mut self, cx: &mut Translation, now: Moment);

    fn outlet(&self) -> ContextId;

    /// Adds the outlet of this iterator and of each one below it, if still unfinished.
    fn outlets(&self, out: &mut Vec<ContextId>) {
        if self.pending().is_some() {
            out.push(self.outlet());
        }
    }
}

type Constructor = fn(&Music, &mut Translation, ContextId) -> Box<dyn MusicIterator>;

/// The iterator for each kind of music
const ITERATORS: &[(&str, Constructor)] = &[
    ("SequentialMusic", |music, cx, outlet| Box::new(Sequential::new(music, cx, outlet))),
    ("SimultaneousMusic", |music, cx, outlet| Box::new(Simultaneous::new(music, cx, outlet))),
    ("RelativeOctaveMusic", element),
    ("ContextSpeccedMusic", context_specced),
    ("NoteEvent", event),
    ("RestEvent", event),
    ("SkipEvent", event),
    ("BarEvent", event),
    ("KeyChangeEvent", event),
    ("TimeSignatureMusic", |music, _, outlet| simple(music, outlet, time_signature)),
    ("PartialSet", |music, _, outlet| simple(music, outlet, partial)),
    ("BarCheck", |music, _, outlet| simple(music, outlet, bar_check)),
    ("PropertySet", |music, _, outlet| simple(music, outlet, set_property)),
    ("ApplyContext", |music, _, outlet| simple(music, outlet, apply_context)),
];

/// An iterator for `music`, starting in `outlet`.
pub(super) fn iterate(
    music: &Music,
    cx: &mut Translation,
    outlet: ContextId,
) -> Box<dyn MusicIterator> {
    let name = music.name().name();
    let constructor = match ITERATORS.iter().find(|(kind, _)| *kind == name) {
        Some(&(_, constructor)) => constructor,
        None => nothing,
    };
    constructor(music, cx, outlet)
}

/// Music with no iterator of its own does nothing for its length.
fn nothing(music: &Music, _: &mut Translation, outlet: ContextId) -> Box<dyn MusicIterator> {
    simple(music, outlet, |_, _, _| {})
}

/// Music that wraps an element plays the element.
fn element(music: &Music, cx: &mut Translation, outlet: ContextId) -> Box<dyn MusicIterator> {
    match music.element() {
        Some(element) => iterate(&element, cx, outlet),
        None => nothing(music, cx, outlet),
    }
}

/// `\context Staff ...` plays its element in the Staff it finds or makes.
fn context_specced(music: &Music, cx: &mut Translation, outlet: ContextId) -> Box<dyn MusicIterator> {
    let Some(Value::Symbol(kind)) = music.get(Symbol::new("context-type")) else {
        return element(music, cx, outlet);
    };
    let context = cx.find_or_create(outlet, kind);
    element(music, cx, context)
}

/// Events that need a bottom context are sent to one.
fn event(music: &Music, cx: &mut Translation, outlet: ContextId) -> Box<dyn MusicIterator> {
    simple(music, cx.bottom(outlet), send)
}

type Action = fn(&Music, &mut Translation, ContextId);

/// Performs its action at the start, then waits out the music's length.
struct Simple {
    music: Music,
    outlet: ContextId,
    action: Action,
    length: Moment,
    next: Option<Moment>,
}

fn simple(music: &Music, outlet: ContextId, action: Action) -> Box<dyn MusicIterator> {
    let length = music.length().expect("translate checked the length");
    Box::new(Simple { music: music.clone(), outlet, action, length, next: Some(Moment::ZERO) })
}

impl MusicIterator for Simple {
    fn pending(&self) -> Option<Moment> {
        self.next
    }

    fn process(&mut self, cx: &mut Translation, now: Moment) {
        if now == Moment::ZERO {
            cx.playing = self.music.origin();
            (self.action)(&self.music, cx, self.outlet);
            cx.playing = None;
        }
        self.next = (now < self.length).then_some(self.length);
    }

    fn outlet(&self) -> ContextId {
        self.outlet
    }
}

/// Plays its elements one after another.
struct Sequential {
    elements: Vec<Music>,
    index: usize,
    start: Moment,
    current: Option<Box<dyn MusicIterator>>,
    outlet: ContextId,
}

impl Sequential {
    fn new(music: &Music, cx: &mut Translation, outlet: ContextId) -> Sequential {
        let elements = music.elements();
        let current = elements.first().map(|first| iterate(first, cx, outlet));
        let start = Moment::ZERO;
        let mut sequential = Sequential { elements, index: 0, start, current, outlet };
        sequential.skip_finished(cx);
        sequential
    }

    /// Moves past elements that are done.
    fn skip_finished(&mut self, cx: &mut Translation) {
        while let Some(current) = &self.current && current.pending().is_none() {
            let length = self.elements[self.index].length().expect("translate checked the length");
            self.start = self.start + length;
            self.index += 1;
            let next = self.elements.get(self.index);
            self.current = next.map(|music| iterate(music, cx, self.outlet));
        }
    }
}

impl MusicIterator for Sequential {
    fn pending(&self) -> Option<Moment> {
        Some(self.start + self.current.as_ref()?.pending()?)
    }

    fn process(&mut self, cx: &mut Translation, now: Moment) {
        while self.pending() == Some(now)
            && let Some(current) = &mut self.current
        {
            current.process(cx, now - self.start);
            if cx.is_below(current.outlet(), self.outlet) {
                self.outlet = current.outlet();
            }
            self.skip_finished(cx);
        }
    }

    fn outlet(&self) -> ContextId {
        self.outlet
    }

    fn outlets(&self, out: &mut Vec<ContextId>) {
        if let Some(current) = &self.current {
            out.push(self.outlet);
            current.outlets(out);
        }
    }
}

/// Plays its elements together, each starting in its outlet
struct Simultaneous {
    elements: Vec<Box<dyn MusicIterator>>,
    outlet: ContextId,
}

impl Simultaneous {
    fn new(music: &Music, cx: &mut Translation, outlet: ContextId) -> Simultaneous {
        let elements = music.elements().iter().map(|music| iterate(music, cx, outlet)).collect();
        Simultaneous { elements, outlet }
    }
}

impl MusicIterator for Simultaneous {
    fn pending(&self) -> Option<Moment> {
        self.elements.iter().filter_map(|element| element.pending()).min()
    }

    fn process(&mut self, cx: &mut Translation, now: Moment) {
        for element in &mut self.elements {
            if element.pending() == Some(now) {
                element.process(cx, now);
            }
        }
    }

    fn outlet(&self) -> ContextId {
        self.outlet
    }

    fn outlets(&self, out: &mut Vec<ContextId>) {
        if self.pending().is_some() {
            out.push(self.outlet);
        }
        for element in &self.elements {
            element.outlets(out);
        }
    }
}

fn send(music: &Music, cx: &mut Translation, outlet: ContextId) {
    cx.send(outlet, music);
}

fn time_signature(music: &Music, cx: &mut Translation, outlet: ContextId) {
    if let (Some(numerator), Some(denominator)) =
        (music.get(Symbol::new("numerator")), music.get(Symbol::new("denominator")))
    {
        let timing = cx.find_or_create(outlet, Symbol::new("Timing"));
        let fraction = Value::Pair(Rc::new((numerator, denominator)));
        let length = measure_length(Some(&fraction));
        cx.set(timing, Symbol::new("measureLength"), Value::Moment(length));
        cx.set(timing, Symbol::new("timeSignatureFraction"), fraction);
    }
    cx.send(outlet, music);
}

fn partial(music: &Music, cx: &mut Translation, outlet: ContextId) {
    let left = music.duration().expect("a PartialSet has a duration").length();
    let partial = Symbol::new("partialLength");
    if cx.now() == Moment::ZERO {
        cx.set(outlet, Symbol::new("measurePosition"), Value::Moment(Moment::ZERO - left));
    } else if cx.get(outlet, partial).is_none() {
        cx.set(outlet, partial, Value::Moment(left));
    }
}

/// Warns unless the bar check is at the start of a measure.
fn bar_check(music: &Music, cx: &mut Translation, outlet: ContextId) {
    let Some(&Value::Moment(position)) = cx.get(outlet, Symbol::new("measurePosition")) else {
        return;
    };
    if position == Moment::ZERO {
        return;
    }
    let last_fail = Symbol::new("barCheckLastFail");
    if cx.get(outlet, last_fail) != Some(&Value::Moment(position)) {
        let origin = music.origin().expect("lowered music has an origin");
        cx.warning(origin, format!("barcheck failed at: {:?}", position.main()))
    }
    cx.set(outlet, last_fail, Value::Moment(position));
}

/// `\set`, in the outlet.
fn set_property(music: &Music, cx: &mut Translation, outlet: ContextId) {
    if let (Some(Value::Symbol(key)), Some(value)) =
        (music.get(Symbol::new("symbol")), music.get(Symbol::new("value")))
    {
        cx.set(outlet, key, value);
    }
}

fn apply_context(music: &Music, cx: &mut Translation, outlet: ContextId) {
    if let Some(Value::Procedure(&Procedure { call: Call::Context(call), .. })) = music.get(Symbol::new("procedure")) {
        call(cx, outlet);
    }
}

pub(crate) static SET_MIDDLE_C: Procedure = Procedure::context("ly:set-middle-C!", set_middle_c);

fn set_middle_c(cx: &mut Translation, context: ContextId) {
    let position = |key| match cx.get(context, Symbol::new(key)) {
        Some(&Value::Exact(n)) => n,
        _ => Rational::ZERO
    };
    let middle_c = position("middleCClefPosition") + position("middleCOffset");
    cx.set(context, Symbol::new("middleCPosition"), Value::Exact(middle_c));
}

mod accidental;
mod axis_group;
mod bar;
mod barnumber;
mod break_align;
mod clef;
mod context;
mod dot_column;
mod dots;
mod iterator;
mod ledger_line;
mod key;
mod note_spacing;
mod noteheads;
mod paper_column;
mod rest;
mod rhythmic_column;
mod stem;
mod timing;
mod separating_line_group;
mod spacing;
mod staff_collecting;
mod staff_symbol;
mod system_start_delimiter;
mod timesignature;
mod vertical_align;

use lily_syntax::Diagnostics;

pub use context::{ContextDef, ContextId, Layout, Source, Translation};
pub(crate) use iterator::SET_MIDDLE_C;

use crate::{GrobId, Grobs, Moment, Music, Pitch, Symbol, Value};

/// Something that lives in a context and acts on what happens there
pub trait Translator {
    /// The event classes being listened for.
    fn listens_to(&self) -> &'static [&'static str] {
        &[]
    }

    /// The grob interfaces it acknowledges.
    fn acknowledges(&self) -> &'static [&'static str] {
        &[]
    }

    /// When its context is made.
    fn initialize(&mut self, _cx: &mut Translation, _context: ContextId) {}

    /// At the start of each timestep after the one its context was made in.
    fn start_timestep(&mut self, _cx: &mut Translation, _context: ContextId) {}

    /// For each event sent to its context or to a context below it.
    fn listen(
        &mut self,
        _cx: &mut Translation,
        _context: ContextId,
        _event: &Music,
        _class: &'static str,
    ) {}

    /// Once all of the timestep's events have been sent.
    fn pre_process_music(&mut self, _cx: &mut Translation, _context: ContextId) {}

    /// After `pre_process_music`.
    fn process_music(&mut self, _cx: &mut Translation, _context: ContextId) {}

    /// For each grob made in its context or a context below it, except its own, once for
    /// each interface it acknowledges that the grob has.
    fn acknowledge(
        &mut self,
        _cx: &mut Translation,
        _context: ContextId,
        _grob: GrobId,
        _interface: &'static str,
        _source: Source,
    ) {}

    /// Before and after each round of acknowledging in its context.
    fn process_acknowledged(&mut self, _cx: &mut Translation, _context: ContextId) {}

    /// At the end of each timestep.
    fn stop_timestep(&mut self, _cx: &mut Translation, _context: ContextId) {}

    /// Once the music is over.
    fn finalize(&mut self, _cx: &mut Translation, _context: ContextId) {}
}

pub fn translate(music: &Music, layout: &Layout, diagnostics: &mut Diagnostics) -> Option<Grobs> {
    let origin = music.origin().expect("lowered music has an origin");
    match music.length() {
        None => {
            diagnostics.error(origin, "music too long");
            return None;
        },
        Some(Moment::ZERO) => {
            diagnostics.warning(origin, "skipping zero-duration score");
            diagnostics.warning(origin, "to suppress this, consider adding a spacer rest");
            return None;
        },
        Some(_) => {},
    }
    let music = music.deep_copy();
    fill_lone_pitches(&music, &mut None);

    let mut cx = Translation::new(layout, diagnostics);
    let global = cx.create(None, Symbol::new("Global"));
    let score = cx.create(Some(global), Symbol::new("Score"));
    let mut iterator = iterator::iterate(&music, &mut cx, score);
    loop {
        let now = cx.now();
        iterator.process(&mut cx, now);
        cx.each_child_first(|translator, cx, context| translator.pre_process_music(cx, context));
        cx.each_child_first(|translator, cx, context| translator.process_music(cx, context));
        cx.acknowledge_grobs();
        cx.each_child_first(|translator, cx, context| translator.stop_timestep(cx, context));
        cx.hang_from_system(score);
        let mut used = vec![score];
        iterator.outlets(&mut used);
        cx.remove_unused(&used);
        let Some(next) = iterator.pending() else {
            break;
        };
        cx.advance(next);
        cx.each_parent_first(|translator, cx, context| translator.start_timestep(cx, context));
    }
    cx.each_child_first(|translator, cx, context| translator.finalize(cx, context));
    Some(cx.finish())
}

const EVENT_CLASSES: &[(&str, &[&str])] = &[
    ("NoteEvent", &["note-event", "melodic-event", "rhythmic-event", "music-event", "StreamEvent"]),
    ("RestEvent", &["rest-event", "general-rest-event", "rhythmic-event", "music-event", "StreamEvent"]),
    ("SkipEvent", &["skip-event", "rhythmic-event", "music-event", "StreamEvent"]),
    ("BarEvent", &["bar-event", "music-event", "StreamEvent"]),
    ("TimeSignatureMusic", &["time-signature-event", "music-event", "StreamEvent"]),
    ("KeyChangeEvent", &["key-change-event", "music-event", "StreamEvent"]),
];

pub fn event_classes(event: &Music) -> &'static [&'static str] {
    let name = event.name().name();
    match EVENT_CLASSES.iter().find(|(music, _)| *music == name) {
        Some(&(_, classes)) => classes,
        None => &[],
    }
}

fn fill_lone_pitches(music: &Music, last: &mut Option<Pitch>) {
    if music.name() == Symbol::new("NoteEvent") {
        match (music.pitch(), *last) {
            (Some(pitch), _) => *last = Some(pitch),
            (None, Some(pitch)) => music.set(Symbol::new("pitch"), Value::Pitch(pitch)),
            (None, None) => {},
        }
    }
    for child in music.element().into_iter().chain(music.elements()) {
        fill_lone_pitches(&child, last);
    }
}

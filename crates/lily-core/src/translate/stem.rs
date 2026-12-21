use super::{ContextId, Source, Translation, Translator};
use crate::{Axis, GrobId, Rational, Symbol, Value};

/// Gives the note heads and rests of each timestep a stem.
#[derive(Default)]
pub(super) struct Stems {
    /// This timestep's stem, and the duration log of the head it was made for.
    stem: Option<(GrobId, i8)>,
}

impl Translator for Stems {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["rhythmic-head-interface"]
    }

    /// The first note head or rest of the timestep gets a new stem. Warns about each
    /// head that needs another kind of stem.
    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        head: GrobId,
        _: &'static str,
        _: Source
    ) {
        let rest = cx.grobs().has_interface(head, "rest-interface");
        let event = cx.grobs().event(head).expect("note heads and rests are caused by events");
        let log = event.duration().expect("rhythmic events have durations").log();
        let (stem, stem_log) = match self.stem {
            Some(stem) => stem,
            None => *self.stem.insert((make_stem(cx, head, log, rest), log)),
        };
        if kind(log) != kind(stem_log) {
            let kind = 1 << kind(stem_log);
            warn(cx, head, &format!("adding note head to incompatible stem (type = 1/{kind})"));
            warn(cx, head, "maybe input should specify polyphonic voices");
        }
        let heads = if rest { "rests" } else { "note-heads" };
        cx.grobs_mut().push_object(stem, Symbol::new(heads), head);
        cx.grobs_mut().set_object(head, Symbol::new("stem"), stem);
        if rest && cx.grobs().object(stem, Symbol::new("note-heads")).is_some() {
            warn(cx, stem, "cannot have note heads and rests together on a stem");
        }
    }

    fn stop_timestep(&mut self, _: &mut Translation, _: ContextId) {
        self.stem = None;
    }
}

///  The kind of stem a head of duration log `log` needs.
fn kind(log: i8) -> i8 {
    if log <= 0 { 0 } else { log.max(2) }
}

/// Warns at the event `grob` comes from.
fn warn(cx: &mut Translation, grob: GrobId, message: &str) {
    let origin = cx.grobs().event(grob).and_then(|event| event.origin());
    cx.warning(origin.expect("events have origins"), message);
}

/// A stem for `head`, with a stub, and a flag if `head` is a note shorter than a quarter.
fn make_stem(cx: &mut Translation, head: GrobId, log: i8, rest: bool) -> GrobId {
    let stem = cx.make_item("Stem", Some(Value::Grob(head)));
    let log_value = Value::Exact(Rational::from(i64::from(log)));
    cx.grobs_mut().set(stem, Symbol::new("duration-log"), log_value);
    cx.make_item("StemStub", Some(Value::Grob(head)));
    if log >= 3 && !rest {
        let flag = cx.make_item("Flag", Some(Value::Grob(stem)));
        cx.grobs_mut().set_parent(flag, Axis::X, stem);
        cx.grobs_mut().set_object(stem, Symbol::new("flag"), flag);
    }
    stem
}

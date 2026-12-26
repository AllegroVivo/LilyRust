use std::collections::HashMap;

use super::{ContextId, Source, Translation, Translator};
use crate::key::{self, Sign};
use crate::{Axis, GrobId, Moment, Music, Rational, Symbol, Value};

/// Makes an accidental for each note that needs one.
#[derive(Default)]
pub(super) struct Accidentals {
    /// This timestep's note heads and what made them.
    heads: Vec<(GrobId, Source)>,
    /// This timestep's note columns.
    columns: Vec<GrobId>,
    /// Holds this timestep's accidentals.
    placement: Option<GrobId>,
    /// The last alteration at each staff step in this measure. `None` where a new clef
    /// leaves the reader unsure.
    memory: HashMap<i32, Option<Rational>>,
    /// Whether this timestep has a `\key`.
    has_key: bool,
    /// The measure `memory` is for.
    measure: (Option<Value>, bool),
    key: Vec<Sign>,
    clef: [Option<Value>; 3],
}

impl Translator for Accidentals {
    fn listens_to(&self) -> &'static [&'static str] {
        &["key-change-event"]
    }

    fn acknowledges(&self) -> &'static [&'static str] {
        &["note-head-interface", "note-column-interface"]
    }

    fn listen(&mut self, _: &mut Translation, _: ContextId, _: &Music, _: &'static str) {
        self.has_key = true;
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let get = |key| cx.get(context, Symbol::new(key)).cloned();
        let is_pickup = matches!(
            get("measurePosition"),
            Some(Value::Moment(position)) if position < Moment::ZERO
        );
        let measure = (get("currentBarNumber"), is_pickup);
        let key = key::signs(get("keyAlterations").as_ref());
        let clef = ["clefGlyph", "clefPosition", "clefTransposition"].map(get);
        let has_signs = !key.is_empty() || !self.key.is_empty();
        if measure != self.measure || (self.has_key && has_signs) {
            self.memory.clear();
        }
        if clef != self.clef {
            for (&steps, last) in &mut self.memory {
                let in_key = key::alteration(&key, i64::from(steps.rem_euclid(7)));
                if *last != Some(in_key) {
                    *last = None;
                }
            }
        }
        (self.measure, self.key, self.clef, self.has_key) = (measure, key, clef, false);
    }

    fn acknowledge(
        &mut self,
        _: &mut Translation,
        _: ContextId,
        grob: GrobId,
        interface: &'static str,
        source: Source,
    ) {
        match interface {
            "note-head-interface" => self.heads.push((grob, source)),
            _ => self.columns.push(grob),
        }
    }

    fn process_acknowledged(&mut self, cx: &mut Translation, _: ContextId) {
        let mut heard = Vec::new();
        for (head, source) in std::mem::take(&mut self.heads) {
            let event = cx.grobs().event(head).expect("a note head has an event").clone();
            let Some(pitch) = event.pitch() else {
                continue;
            };
            let (steps, alteration) = (pitch.steps(), pitch.alteration());
            heard.push((steps, alteration));
            let in_key = key::alteration(&self.key, pitch.step().into());
            let last = self.memory.get(&steps).copied().unwrap_or(Some(in_key));
            let is_set = |key| event.get(Symbol::new(key)) == Some(Value::Bool(true));
            let is_forced = is_set("force-accidental");
            if last == Some(alteration) && !is_forced {
                continue;
            }
            let name = if is_set("cautionary") { "AccidentalCautionary" } else { "Accidental" };
            let sign = cx.make_item_for(source, name, Some(Value::Grob(head)));
            let placement = *self.placement.get_or_insert_with(|| {
                cx.make_item("AccidentalPlacement", Some(Value::Grob(sign)))
            });
            let grobs = cx.grobs_mut();
            grobs.set_parent(sign, Axis::X, placement);
            grobs.set_parent(sign, Axis::Y, head);
            grobs.set_object(head, Symbol::new("accidental-grob"), sign);
            grobs.push_object(placement, Symbol::new("accidental-grobs"), sign);
            if is_forced {
                grobs.set(sign, Symbol::new("forced"), Value::Bool(true));
            }
            if last.is_some_and(|last| is_less(alteration, last)) {
                grobs.set(sign, Symbol::new("restore-first"), Value::Bool(true));
            }
        }
        for (steps, alteration) in heard.into_iter().rev() {
            self.memory.insert(steps, Some(alteration));
        }
    }

    fn stop_timestep(&mut self, cx: &mut Translation, _: ContextId) {
        let columns = std::mem::take(&mut self.columns);
        if let Some(placement) = self.placement.take() {
            for column in columns {
                cx.grobs_mut().push_object(column, Symbol::new("conditional-elements"), placement);
            }
        }
    }
}

fn is_less(new: Rational, last: Rational) -> bool {
    let zero = Rational::ZERO;
    (zero < new && new < last) || (last < new && new < zero)
}

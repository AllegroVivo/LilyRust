use super::{ContextId, Source, Translation, Translator};
use crate::key::{self, Sign};
use crate::{GrobId, Music, Rational, Symbol, Value};

/// The order flats come in. Sharps are in the reversed order.
const FLATS: [i64; 7] = [6, 2, 5, 1, 4, 0, 3];


/// Makes a key signature wherever the line may break, to start the next line.
#[derive(Default)]
pub(super) struct KeySignatures {
    /// This timestep's `\key`, if this context heard it.
    event: Option<Music>,
    /// The signs in effect before it.
    last: Vec<Sign>,
    /// Whether it has warned about a note that needs an accidental.
    warned: bool,
}

impl Translator for KeySignatures {
    fn listens_to(&self) -> &'static [&'static str] {
        &["key-change-event"]
    }

    fn acknowledges(&self) -> &'static [&'static str] {
        &["note-head-interface"]
    }

    fn listen(
        &mut self,
        cx: &mut Translation,
        context: ContextId,
        event: &Music,
        class: &'static str,
    ) {
        if let Some(first) = &self.event {
            if first != event {
                for (event, problem) in [(first, "conflict with"), (event, "discarding")] {
                    let origin = event.origin().expect("lowered music has an origin");
                    cx.warning(origin, format!("{problem} event: `{class}'"));
                }
            }
            return;
        }
        let property = Symbol::new("keyAlterations");
        self.last = key::signs(cx.get(context, property));
        let mut signs = key::signs(event.get(Symbol::new("pitch-alist")).as_ref());
        signs.retain(|sign| sign.1 != Rational::ZERO);
        signs.sort_by_key(order);
        cx.set(context, property, key::alist(signs));
        self.event = Some(event.clone());
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let event = self.event.take();
        if event.is_none() && cx.is_true(context, Symbol::new("forbidBreak")) {
            return;
        }
        let property = Symbol::new("keyAlterations");
        let signs = key::signs(cx.get(context, property));
        let origin = cx.origin(context, property);
        let visibility = cx.get(context, Symbol::new("explicitKeySignatureVisibility")).cloned();
        let changed = event.is_some();
        let signature = make(cx, context, "KeySignature", &signs, event.clone());
        let grobs = cx.grobs_mut();
        grobs.set_origin(signature, origin);
        if !changed {
            return;
        }
        grobs.set(signature, Symbol::new("non-default"), Value::Bool(true));
        if let Some(visibility) = visibility {
            grobs.set(signature, Symbol::new("break-visibility"), visibility);
        }
        self.last.retain(|&(step, old)| {
            let new = key::alteration(&signs, step);
            if old > Rational::ZERO { new < old } else { new > old }
        });
        if !self.last.is_empty() {
            make(cx, context, "KeyCancellation", &self.last, event);
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        context: ContextId,
        head: GrobId,
        _: &'static str,
        _: Source,
    ) {
        let Some(pitch) = cx.grobs().event(head).and_then(Music::pitch) else {
            return;
        };
        let signs = key::signs(cx.get(context, Symbol::new("keyAlterations")));
        if self.warned || pitch.alteration() == key::alteration(&signs, pitch.step().into()) {
            return;
        }
        self.warned = true;
        if let Some(origin) = cx.grobs().origin(head) {
            cx.warning(origin, "accidentals aren't drawn yet")
        }
    }
}

fn order(&(step, alteration): &Sign) -> (usize, usize) {
    let kinds = [(-1, 2), (1, 2), (-1, 1), (1, 1)];
    let kind = kinds.iter().position(|&(num, den)| alteration == Rational::new(num, den));
    match (kind, FLATS.iter().position(|&flat| flat == step)) {
        (Some(kind), Some(place)) if alteration < Rational::ZERO => (kind, place),
        (Some(kind), Some(place)) => (kind, FLATS.len() - place),
        _ => (kinds.len(), 0),
    }
}

fn make(
    cx: &mut Translation,
    context: ContextId,
    name: &str,
    signs: &[Sign],
    event: Option<Music>,
) -> GrobId {
    let position = cx.get(context, Symbol::new("middleCClefPosition")).cloned();
    let item = cx.make_item(name, event.map(Value::Music));
    let grobs = cx.grobs_mut();
    if let Some(position) = position {
        grobs.set(item, Symbol::new("c0-position"), position);
    }
    if !signs.is_empty() {
        let alist = key::alist(signs.iter().rev().copied());
        grobs.set(item, Symbol::new("alteration-alist"), alist);
    }
    item
}

use std::rc::Rc;

use super::{ContextId, Translation, Translator};
use crate::{Moment, Music, Symbol, Value};

/// Makes a time signature wherever the time signature is set.
#[derive(Default)]
pub(super) struct TimeSignatures {
    /// The fraction of the time signature in effect.
    last: Option<Value>,
    /// This timestep's `\time`, if this context heard it.
    event: Option<Music>,
}

impl Translator for TimeSignatures {
    fn listens_to(&self) -> &'static [&'static str] {
        &["time-signature-event"]
    }

    fn listen(&mut self, _: &mut Translation, _: ContextId, event: &Music, _: &'static str) {
        self.event = Some(event.clone());
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let event = self.event.take();
        if let Some(event) = &event && is_mid_measure(cx, context) {
            let origin = event.origin().expect("lowered music has an origin");
            cx.warning(origin, "mid-measure time signature without \\partial");
        }
        let fraction = cx.get(context, Symbol::new("timeSignatureFraction")).cloned();
        if same(&fraction, &self.last) {
            return;
        }
        let visibility = cx.get(context, Symbol::new("initialTimeSignatureVisibility")).cloned();
        let origin = cx.origin(context, Symbol::new("timeSignatureFraction"));
        let time = cx.make_item("TimeSignature", event.map(Value::Music));
        let grobs = cx.grobs_mut();
        grobs.set_origin(time, origin);
        if let Some(fraction) = &fraction {
            grobs.set(time, Symbol::new("fraction"), fraction.clone());
        }
        if self.last.is_none() && let Some(visibility) = visibility {
            grobs.set(time, Symbol::new("break-visibility"), visibility);
        }
        self.last = fraction;
    }
}

/// Whether a measure has started.
fn is_mid_measure(cx: &Translation, context: ContextId) -> bool {
    let position = cx.get(context, Symbol::new("measurePosition"));
    matches!(position, Some(&Value::Moment(position)) if position > Moment::ZERO)
        && cx.get(context, Symbol::new("partialLength")).is_none()
}

/// Whether `a` is the exact same fraction `b`.
fn same(a: &Option<Value>, b: &Option<Value>) -> bool {
    match (a, b) {
        (Some(Value::Pair(a)), Some(Value::Pair(b))) => Rc::ptr_eq(a, b),
        (a, b) => a == b,
    }
}

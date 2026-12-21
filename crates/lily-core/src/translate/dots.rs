use super::{ContextId, Source, Translation, Translator};
use crate::{Axis, GrobId, Symbol, Value};

pub(super) struct Dots;

impl Translator for Dots {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["rhythmic-head-interface"]
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        head: GrobId,
        _: &'static str,
        _: Source,
    ) {
        let duration = cx.grobs().event(head).and_then(|event| event.duration());
        if duration.is_some_and(|duration| duration.dots() > 0) {
            let dots = cx.make_item("Dots", Some(Value::Grob(head)));
            cx.grobs_mut().set_parent(dots, Axis::Y, head);
            cx. grobs_mut().set_object(head, Symbol::new("dot"), dots);
        }
    }
}

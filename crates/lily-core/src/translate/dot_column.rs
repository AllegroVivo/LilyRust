use super::{ContextId, Source, Translation, Translator};
use crate::layout::X_PARENT_POSITIONING;
use crate::{Axis, GrobId, Object, Symbol, Value};

/// Puts the dots of each timestep's note heads and rests in a column
#[derive(Default)]
pub(super) struct DotColumns {
    column: Option<GrobId>,
}

impl Translator for DotColumns {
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
        let Some(&Object::Grob(dots)) = cx.grobs().object(head, Symbol::new("dot")) else {
            return;
        };
        let column = *self.column.get_or_insert_with(|| cx.make_item("DotColumn", None));
        let grobs = cx.grobs_mut();
        grobs.add_element(column, dots, &[Axis::X]);
        grobs.push_object(column, Symbol::new("dots"), dots);
        grobs.push_object(column, Symbol::new("side-support-elements"), head);
        let positioning = Value::Procedure(&X_PARENT_POSITIONING);
        if !grobs.has_interface(head, "rest-interface") {
            grobs.set(dots, Symbol::new("X-offset"), positioning.clone());
        }
        grobs.set(dots, Symbol::new("Y-offset"), positioning);
    }

    fn stop_timestep(&mut self, _: &mut Translation, _: ContextId) {
        self.column = None;
    }
}

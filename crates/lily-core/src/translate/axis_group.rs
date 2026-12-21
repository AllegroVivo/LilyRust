use super::{ContextId, Source, Translation, Translator};
use crate::{Axis, GrobId, Object, Symbol, Value};

/// Puts a staff's grobs in a VerticalAxisGroup, which becomes their Y parent.
#[derive(Default)]
pub(super) struct AxisGroups {
    group: Option<GrobId>,
}

impl AxisGroups {
    fn group(&self) -> GrobId {
        self.group.expect("the group starts in the first process_music")
    }
}

impl Translator for AxisGroups {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["grob-interface"]
    }

    fn initialize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.set(context, Symbol::new("hasAxisGroup"), Value::Bool(true));
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if self.group.is_none() {
            self.group = Some(cx.start_spanner("VerticalAxisGroup", context));
        }
    }

    /// A grob that its Y parent already groups stays out. Dots go in.
    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        _: &'static str,
        _: Source,
    ) {
        let grobs = cx.grobs();
        let grouped = grobs.parent(grob, Axis::Y).is_some_and(|parent| {
            matches!(grobs.object(parent, Symbol::new("elements")),
                Some(Object::Array(elements)) if elements.contains(&grob))
        });
        if !grouped {
            cx.grobs_mut().add_element(self.group(), grob, &[Axis::Y]);
        }
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.end_spanner(self.group(), context);
    }
}

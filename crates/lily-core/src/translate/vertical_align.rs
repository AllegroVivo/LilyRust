use super::{ContextId, Source, Translation, Translator};
use crate::layout::Y_PARENT_POSITIONING;
use crate::{Axis, GrobId, GrobKind, Symbol, Value};

/// Stacks the staves' axis groups in a VerticalAlignment
#[derive(Default)]
pub(super) struct VerticalAlignments {
    alignment: Option<GrobId>,
}

impl VerticalAlignments {
    fn alignment(&self) -> GrobId {
        self.alignment.expect("the alignment start in the first process_music")
    }
}

impl Translator for VerticalAlignments {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["axis-group-interface"]
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if self.alignment.is_none() {
            self.alignment = Some(cx.start_spanner("VerticalAlignment", context));
        }
    }

    /// Only spanners.
    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        group: GrobId,
        _: &'static str,
        _: Source,
    ) {
        if cx.grobs().def(group).kind != GrobKind::Spanner {
            return;
        }
        let alignment = self.alignment();
        let grobs = cx.grobs_mut();
        grobs.add_element(alignment, group, &[Axis::Y]);
        let positioning = Value::Procedure(&Y_PARENT_POSITIONING);
        grobs.set(group, Symbol::new("Y-offset"), positioning);
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.end_spanner(self.alignment(), context)
    }
}

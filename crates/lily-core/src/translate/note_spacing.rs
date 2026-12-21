use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Symbol, Value};

/// Makes a NoteSpacing for each timestep with note heads or a rest.
#[derive(Default)]
pub(super) struct NoteSpacings {
    spacing: Option<GrobId>,
    last: Option<GrobId>,
}

impl Translator for NoteSpacings {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["rhythmic-head-interface", "note-column-interface"]
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        _: &'static str,
        _: Source,
    ) {
        let cause = Some(Value::Grob(grob));
        let spacing = *self.spacing.get_or_insert_with(|| cx.make_item("NoteSpacing", cause));
        let grobs = cx.grobs_mut();
        grobs.push_object(spacing, Symbol::new("left-items"), grob);
        if let Some(last) = self.last {
            grobs.push_object(last, Symbol::new("right-items"), grob);
        }
    }

    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        if let Some(last) = self.last
            && cx.is_true(context, Symbol::new("hasStaffSpacing"))
        {
            let column = cx.command_column(context);
            cx.grobs_mut().push_object(last, Symbol::new("right-items"), column);
        }
        self.last = self.spacing.take().or(self.last)
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        if let Some(last) = self.last
            && cx.grobs().object(last, Symbol::new("right-items")).is_none()
        {
            let column = cx.command_column(context);
            cx.grobs_mut().push_object(last, Symbol::new("right-items"), column);
        }
    }


}

use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Symbol, Value};

#[derive(Default)]
pub(super) struct StaffSpacings {
    /// This timestep's StaffSpacing.
    spacing: Option<GrobId>,
    /// Whether the staff has musical items in this timestep.
    musical: bool,
    /// A StaffSpacing from a timestep where the staff had no musical items
    /// until the staff has items again.
    waiting: Option<(GrobId, GrobId)>,
}

impl Translator for StaffSpacings {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["item-interface"]
    }

    fn start_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        cx.unset(context, Symbol::new("hasStaffSpacing"));
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        context: ContextId,
        item: GrobId,
        _: &'static str,
        _: Source,
    ) {
        if !cx.grobs().is_non_musical(item) {
            self.musical = true;
            return;
        }
        if self.spacing.is_some() {
            return;
        }
        let spacing = cx.make_item("StaffSpacing", None);
        let command = cx.command_column(context);
        cx.grobs_mut().push_object(spacing, Symbol::new("left-items"), command);
        self.spacing = Some(spacing);
        cx.set(context, Symbol::new("hasStaffSpacing"), Value::Bool(true));
    }

    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        let (command, musical) = (cx.command_column(context), cx.musical_column(context));
        let right = Symbol::new("right-items");
        if let Some((waiting, column)) = self.waiting.take() {
            match (self.spacing, self.musical) {
                (Some(_), _) => cx.grobs_mut().push_object(waiting, right, command),
                (None, true) => cx.grobs_mut().push_object(waiting, right, column),
                (None, false) => self.waiting = Some((waiting, column)),
            }
        }
        if let Some(spacing) = self.spacing.take() {
            match self.musical {
                true => cx.grobs_mut().push_object(spacing, right, musical),
                false => self.waiting = Some((spacing, musical)),
            }
        }
        self.musical = false;
    }

    fn finalize(&mut self, cx: &mut Translation, _: ContextId) {
        if let Some((waiting, column)) = self.waiting {
            cx.grobs_mut().push_object(waiting, Symbol::new("right-items"), column);
        }
    }
}

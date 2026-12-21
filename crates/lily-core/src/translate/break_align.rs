use super::{ContextId, Source, Translation, Translator};
use crate::layout::X_PARENT_POSITIONING;
use crate::{Axis, GrobId, Symbol, Value};

#[derive(Default)]
pub(super) struct BreakAlignments {
    alignment: Option<GrobId>,
    left_edge: Option<GrobId>,
    /// This timestep's groups, and the break-align-symbol of each.
    groups: Vec<(Symbol, GrobId)>,
}

impl Translator for BreakAlignments {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["break-aligned-interface", "break-alignable-interface"]
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        context: ContextId,
        item: GrobId,
        interface: &'static str,
        source: Source,
    ) {
        if Some(item) == self.left_edge {
            return;
        }
        let alignment = self.alignment(cx, context);
        if interface == "break-alignable-interface" {
            cx.grobs_mut().set_parent(item, Axis::X, alignment);
            return;
        }
        if self.left_edge.is_none() {
            let left_edge = cx.make_item_for(source, "LeftEdge", None);
            self.left_edge = Some(left_edge);
            self.add_to_group(cx, left_edge, alignment);
        }
        self.add_to_group(cx, item, alignment);
    }

    fn stop_timestep(&mut self, _: &mut Translation, _: ContextId) {
        *self = BreakAlignments::default();
    }
}

impl BreakAlignments {
    fn alignment(&mut self, cx: &mut Translation, context: ContextId) -> GrobId {
        if let Some(alignment) = self.alignment {
            return alignment;
        }
        let alignment = cx.make_item("BreakAlignment", None);
        let column = cx.command_column(context);
        cx.grobs_mut().set_object(column, Symbol::new("break-alignment"), alignment);
        self.alignment = Some(alignment);
        alignment
    }

    /// Puts `item` in the group for its break-align-symbol.
    fn add_to_group(&mut self, cx: &mut Translation, item: GrobId, alignment: GrobId) {
        let symbol = match cx.grobs().get(item, Symbol::new("break-align-symbol")) {
            Some(&Value::Symbol(symbol)) => symbol,
            _ => panic!("break-aligned items have a break-align-symbol"),
        };
        let group = match self.groups.iter().find(|(kind, _)| *kind == symbol) {
            Some(&(_, group)) => group,
            None => {
                let group = cx.make_item("BreakAlignGroup", Some(Value::Grob(item)));
                let grobs = cx.grobs_mut();
                grobs.set(group, Symbol::new("break-align-symbol"), Value::Symbol(symbol));
                let positioning = Value::Procedure(&X_PARENT_POSITIONING);
                grobs.set(group, Symbol::new("X-offset"), positioning);
                grobs.add_element(alignment, group, &[Axis::X, Axis::Y]);
                self.groups.push((symbol, group));
                group
            },
        };
        cx.grobs_mut().add_element(group, item, &[Axis::X]);
    }
}

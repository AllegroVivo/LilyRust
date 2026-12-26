use std::rc::Rc;

use super::{ContextId, Source, Translation, Translator};
use crate::{Axis, GrobId, Moment, Side, Symbol, Value};

/// Makes two columns at each timestep, one for musical items such as notes and one for
/// the remainder, such as clefs and bar lines.
#[derive(Default)]
pub(super) struct PaperColumns {
    columns: Option<(GrobId, GrobId)>,
    /// The items made this timestep.
    items: Vec<GrobId>,
}

impl PaperColumns {
    fn columns(&self) -> (GrobId, GrobId) {
        self.columns.expect("the columns are made in pre_process_music")
    }
}

impl Translator for PaperColumns {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["item-interface", "spacing-interface"]
    }

    fn pre_process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let system = system(cx, context);
        let command = cx.make_item("NonMusicalPaperColumn", None);
        let musical = cx.make_item("PaperColumn", None);
        let grobs = cx.grobs_mut();
        for column in [command, musical] {
            grobs.set_parent(column, Axis::X, system);
            grobs.set_parent(column, Axis::Y, system);
        }
        if self.columns.is_none() {
            grobs.set_bound(system, Side::Left, command);
        }
        self.columns = Some((command, musical));
        cx.set(context, Symbol::new("currentCommandColumn"), Value::Grob(command));
        cx.set(context, Symbol::new("currentMusicalColumn"), Value::Grob(musical));
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let (command, _) = self.columns();
        if let Some(&Value::Moment(position)) = cx.get(context, Symbol::new("measurePosition"))
            && let Some(&Value::Moment(length)) = cx.get(context, Symbol::new("measureLength"))
            && position <= Moment::ZERO
            && (position.main() / length.main()).den() == 1
        { 
            let length = Value::Moment(length);
            cx.grobs_mut().set(command, Symbol::new("measure-length"), length);
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        interface: &'static str,
        _: Source
    ) {
        match interface { 
            "spacing-interface" => {
                let (command, musical) = self.columns();
                let column = if cx.grobs().is_non_musical(grob) { command } else { musical };
                cx.grobs_mut().push_object(column, Symbol::new("spacing-wishes"), grob);
            },
            _ => self.items.push(grob),
        }
    }

    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        let (command, musical) = self.columns();
        let forbidden = cx.is_true(context, Symbol::new("forbidBreak")) && cx.now() > Moment::ZERO;
        cx.unset(context, Symbol::new("forbidBreak"));
        let bar = cx.get(context, Symbol::new("currentBarNumber")).cloned();
        let position = cx.get(context, Symbol::new("measurePosition")).cloned();
        let when = Value::Moment(cx.now());
        let grobs = cx.grobs_mut();
        for item in self.items.drain(..) {
            let column = if grobs.is_non_musical(item) { command } else { musical };
            if grobs.has_interface(item, "accidental-placement-interface") {
                grobs.set_parent(item, Axis::X, column);
                grobs.push_object(column, Symbol::new("conditional-elements"), item);
            } else if !grobs.has_interface(item, "accidental-interface") {
                grobs.add_element(column, item, &[Axis::X]);
            }
        }
        if forbidden {
            let never = Value::List(Rc::from([]));
            grobs.set(command, Symbol::new("line-break-permission"), never.clone());
            grobs.set(command, Symbol::new("page-break-permission"), never);
        }
        for column in [command, musical] {
            grobs.set(column, Symbol::new("when"), when.clone());
            if let (Some(bar), Some(position)) = (&bar, &position) {
                let location = Value::Pair(Rc::new((bar.clone(), position.clone())));
                grobs.set(column, Symbol::new("rhythmic-location"), location);
            }
        }
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        let (command, _) = self.columns();
        let system = system(cx, context);
        let grobs = cx.grobs_mut();
        grobs.set_bound(system, Side::Right, command);
        let allow = Value::Symbol(Symbol::new("allow"));
        grobs.set(command, Symbol::new("line-break-permission"), allow.clone());
        grobs.set(command, Symbol::new("page-break-permission"), allow.clone());
        grobs.set(command, Symbol::new("page-turn-permission"), allow);
    }
}

fn system(cx: &Translation, context: ContextId) -> GrobId {
    match cx.get(context, Symbol::new("rootSystem")) {
        Some(&Value::Grob(system)) => system,
        _ => panic!("the Score made a System"),
    }
}

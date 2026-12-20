use std::rc::Rc;

use super::{ContextId, Translation, Translator};
use crate::{Axis, GrobId, Moment, Side, Symbol, Value};

/// Makes two columns at each timestep, one for musical items such as notes and one for
/// the remainder, such as clefs and bar lines.
#[derive(Default)]
pub(super) struct PaperColumns {
    columns: Option<(GrobId, GrobId)>,
}

impl PaperColumns {
    fn columns(&self) -> (GrobId, GrobId) {
        self.columns.expect("the columns are made in pre_process_music")
    }
}

impl Translator for PaperColumns {
    fn pre_process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let system = system(cx, context);
        let command = cx.make_item("NonMusicalPaperColumn");
        let musical = cx.make_item("PaperColumn");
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
        let at_start = Some(&Value::Moment(Moment::ZERO));
        if cx.get(context, Symbol::new("measurePosition")) == at_start
            && let Some(length) = cx.get(context, Symbol::new("measureLength")).cloned()
        {
            cx.grobs_mut().set(command, Symbol::new("measure-length"), length);
        }
    }

    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        let (command, musical) = self.columns();
        let bar = cx.get(context, Symbol::new("currentBarNumber")).cloned();
        let position = cx.get(context, Symbol::new("measurePosition")).cloned();
        let when = Value::Moment(cx.now());
        let grobs = cx.grobs_mut();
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
        grobs.set(command, Symbol::new("page-turn-permission"), allow)
    }
}

fn system(cx: &Translation, context: ContextId) -> GrobId {
    match cx.get(context, Symbol::new("rootSystem")) {
        Some(&Value::Grob(system)) => system,
        _ => panic!("the Score made a System"),
    }
}

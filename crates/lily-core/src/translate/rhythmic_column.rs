use super::{ContextId, Source, Translation, Translator};
use crate::{Axis, GrobId, Grobs, Symbol, Value};

/// Puts each timestep's note heads or rest in a column with their stem.
#[derive(Default)]
pub(super) struct RhythmicColumns {
    heads: Vec<GrobId>,
    stem: Option<GrobId>,
    flag: Option<GrobId>,
    column: Option<GrobId>,
}

impl Translator for RhythmicColumns {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["rhythmic-head-interface", "stem-interface", "flag-interface"]
    }

    fn acknowledge(
        &mut self,
        _: &mut Translation,
        _: ContextId,
        grob: GrobId,
        interface: &'static str,
        _: Source
    ) {
        match interface {
            "stem-interface" => self.stem = Some(grob),
            "flag-interface" => self.flag = Some(grob),
            _ => self.heads.push(grob),
        }
    }

    fn process_acknowledged(&mut self, cx: &mut Translation, _: ContextId) {
        if self.heads.is_empty() || self.column.is_some() {
            return;
        }
        let column = cx.make_item("NoteColumn", Some(Value::Grob(self.heads[0])));
        let grobs = cx.grobs_mut();
        let rest = |grobs: &Grobs, head| grobs.has_interface(head, "rest-interface");
        let notes = self.heads.iter().any(|&head| !rest(grobs, head));
        for &head in &self.heads {
            if !rest(grobs, head) {
                grobs.add_element(column, head, &[Axis::X, Axis::Y]);
                grobs.push_object(column, Symbol::new("note-heads"), head);
            } else if !notes {
                grobs.add_element(column, head, &[Axis::X, Axis::Y]);
                grobs.set_object(column, Symbol::new("rest"), head);
            }
        }
        if let Some(stem) = self.stem {
            grobs.add_element(column, stem, &[Axis::X, Axis::Y]);
            grobs.set_object(column, Symbol::new("stem"), stem);
        }
        if let Some(flag) = self.flag {
            grobs.add_element(column, flag, &[Axis::X, Axis::Y]);
        }
        self.column = Some(column);
    }

    fn stop_timestep(&mut self, _: &mut Translation, _: ContextId) {
        *self = RhythmicColumns::default();
    }
}

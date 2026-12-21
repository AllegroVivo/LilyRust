use std::mem;

use super::{ContextId, Translation, Translator};
use crate::{Music, Rational, Symbol, Value};

/// Makes a note head for each note.
#[derive(Default)]
pub(super) struct NoteHeads {
    notes: Vec<Music>,
}

impl Translator for NoteHeads {
    fn listens_to(&self) -> &'static [&'static str] {
        &["note-event"]
    }

    fn listen(&mut self, _: &mut Translation, _: ContextId, event: &Music, _: &'static str) {
        self.notes.push(event.clone());
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let Some(&Value::Exact(middle_c)) = cx.get(context, Symbol::new("middleCPosition")) else {
            panic!("the Score sets middleCPosition");
        };
        for note in mem::take(&mut self.notes) {
            let steps = note.pitch().map_or(0, |pitch| pitch.steps());
            let head = cx.make_item("NoteHead", Some(Value::Music(note)));
            let position = Value::Exact(middle_c + Rational::from(i64::from(steps)));
            cx.grobs_mut().set(head, Symbol::new("staff-position"), position);
        }
    }
}

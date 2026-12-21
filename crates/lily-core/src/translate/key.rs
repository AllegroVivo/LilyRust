use super::{ContextId, Translation, Translator};
use crate::Symbol;

/// Makes a key signature wherever the line may break, to start the next line.
#[derive(Default)]
pub(super) struct KeySignatures;

impl Translator for KeySignatures {
    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if cx.is_true(context, Symbol::new("forbidBreak")) {
            return;
        }
        let position = cx.get(context, Symbol::new("middleCClefPosition")).cloned();
        let key = cx.make_item("KeySignature", None);
        if let Some(position) = position {
            cx.grobs_mut().set(key, Symbol::new("c0-position"), position);
        }
    }
}

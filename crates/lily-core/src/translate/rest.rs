use super::{ContextId, Translation, Translator};
use crate::{Music, Value};

/// Makes a rest for each rest event.
#[derive(Default)]
pub(super) struct Rests {
    rest: Option<Music>,
}

impl Translator for Rests {
    fn listens_to(&self) -> &'static [&'static str] {
        &["rest-event"]
    }

    fn listen(&mut self, cx: &mut Translation, _: ContextId, event: &Music, _: &'static str) {
        match &self.rest {
            None => self.rest = Some(event.clone()),
            Some(rest) if rest == event => {},
            Some(rest) => {
                let origin = |music: &Music| music.origin().expect("events have origins");
                cx.warning(origin(rest), "conflict with event: `rest-event'");
                cx.warning(origin(event), "discarding event: `rest-event'");
            },
        }
    }

    fn process_music(&mut self, cx: &mut Translation, _: ContextId) {
        if let Some(rest) = self.rest.take() {
            cx.make_item("Rest", Some(Value::Music(rest)));
        }
    }
}

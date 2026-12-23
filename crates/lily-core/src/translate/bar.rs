use super::{ContextId, Translation, Translator};
use crate::{Symbol, Value};

/// Makes a bar line at the start of each measure and at each `\bar`, and forbids line
/// breaks everywhere else.
#[derive(Default)]
pub(super) struct BarLines;

impl Translator for BarLines {
    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let glyph = match cx.get(context, Symbol::new("whichBar")) {
            Some(glyph) => Some(glyph.clone()),
            None if cx.is_true(context, Symbol::new("measureStartNow")) => {
                cx.get(context, Symbol::new("measureBarType")).cloned()
            },
            None => None,
        };
        match glyph {
            Some(glyph) => {
                let origin = cx.origin(context, Symbol::new("whichBar"));
                let bar = cx.make_item("BarLine", None);
                let grobs = cx.grobs_mut();
                grobs.set_origin(bar, origin);
                grobs.set(bar, Symbol::new("glyph"), glyph.clone());
                grobs.set(bar, Symbol::new("glyph-left"), glyph);
            },
            None if cx.is_true(context, Symbol::new("forbidBreakBetweenBarLines")) => {
                let score = cx.find_or_create(context, Symbol::new("Score"));
                cx.set(score, Symbol::new("forbidBreak"), Value::Bool(true));
            },
            None => {},
        }
    }
}

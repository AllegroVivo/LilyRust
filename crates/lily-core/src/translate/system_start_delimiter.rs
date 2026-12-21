use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Symbol};

/// Makes the bar that joins the staves at the start of each system.
#[derive(Default)]
pub(super) struct SystemStartDelimiters {
    delimiter: Option<GrobId>,
}

impl SystemStartDelimiters {
    fn delimiter(&self) -> GrobId {
        self.delimiter.expect("the delimiter starts in the first process_music")
    }
}

impl Translator for SystemStartDelimiters {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["staff-symbol-interface"]
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if self.delimiter.is_none() {
            self.delimiter = Some(cx.start_spanner("SystemStartBar", context));
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        symbol: GrobId,
        _: &'static str,
        _: Source,
    ) {
        cx.grobs_mut().push_object(self.delimiter(), Symbol::new("elements"), symbol);
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.end_spanner(self.delimiter(), context);
    }
}

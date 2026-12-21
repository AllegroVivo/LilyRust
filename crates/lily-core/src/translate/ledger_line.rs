use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Symbol};

/// Gathers a staff's note heads into one spanner for their ledger lines.
#[derive(Default)]
pub(super) struct LedgerLines {
    spanner: Option<GrobId>,
}

impl LedgerLines {
    fn spanner(&self) -> GrobId {
        self.spanner.expect("the spanner starts in the first process_music")
    }
}

impl Translator for LedgerLines {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["ledgered-interface"]
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if self.spanner.is_none() {
            self.spanner = Some(cx.start_spanner("LedgerLineSpanner", context));
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        head: GrobId,
        _: &'static str,
        _: Source,
    ) {
        cx.grobs_mut().push_object(self.spanner(), Symbol::new("note-heads"), head);
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.end_spanner(self.spanner(), context);
    }
}

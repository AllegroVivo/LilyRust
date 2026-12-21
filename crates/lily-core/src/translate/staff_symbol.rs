use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Symbol};

/// Makes a staff's StaffSymbol, and points every grob in the staff to it.
#[derive(Default)]
pub(super) struct StaffSymbols {
    symbol: Option<GrobId>,
}

impl StaffSymbols {
    fn symbol(&self) -> GrobId {
        self.symbol.expect("the staff symbol starts in the first process_music")
    }
}

impl Translator for StaffSymbols {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["grob-interface"]
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if self.symbol.is_none() {
            let symbol = cx.start_spanner("StaffSymbol", context);
            cx.grobs_mut().set_object(symbol, Symbol::new("staff-symbol"), symbol);
            self.symbol = Some(symbol);
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        _: &'static str,
        _: Source,
    ) {
        cx.grobs_mut().set_object(grob, Symbol::new("staff-symbol"), self.symbol());
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.end_spanner(self.symbol(), context);
    }
}

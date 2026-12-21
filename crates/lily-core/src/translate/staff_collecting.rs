use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Symbol, Value};

#[derive(Default)]
pub(super) struct StavesFound;

impl Translator for StavesFound {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["staff-symbol-interface"]
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        context: ContextId,
        symbol: GrobId,
        _: &'static str,
        _: Source,
    ) {
        let key = Symbol::new("stavesFound");
        let mut staves = vec![Value::Grob(symbol)];
        if let Some(Value::List(found)) = cx.get(context, key) {
            staves.extend(found.iter().cloned());
        }
        cx.set(context, key, Value::List(staves.into()));
    }


}

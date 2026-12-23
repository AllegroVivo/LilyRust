use crate::{Procedure, Symbol, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:clef::print", |ts, clef| {
    match ts.property(clef, Symbol::new("glyph")) {
        Some(Value::String(glyph)) => ts.glyph(&glyph).into(),
        _ => Value::Bool(false),
    }
});

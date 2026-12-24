use crate::{smufl_name, GrobId, Procedure, Symbol, Typesetter, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:clef::print", print);

fn print(ts: &mut Typesetter<'_>, clef: GrobId) -> Value {
    let Some(Value::String(glyph)) = ts.property(clef, Symbol::new("glyph")) else {
        return Value::Bool(false);
    };
    let small = format!("{glyph}_change");
    if ts.place(clef) == 2 {
        ts.glyph(&glyph).into()
    } else if smufl_name(&small).is_some() {
        ts.glyph(&small).into()
    } else {
        ts.glyph(&glyph).scaled(0.8).into()
    }
}

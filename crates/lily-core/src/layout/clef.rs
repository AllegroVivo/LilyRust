//! Draws clefs. They're smaller anywhere but at the start of a line.
//!
//! The number on a clef is in `clef_modifier.rs`. See D38 in `docs/decisions.md`.

use crate::{smufl_name, GrobId, Procedure, Symbol, Typesetter, Value};

/// Draws the clef.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:clef::print", print);

/// The clef's `glyph` at the start of a line and a smaller one anywhere else.
///
/// LilyPond's smaller glyphs have names ending in `_change`. A clef without one in our table
/// is drawn as the normal glyph at 0.8 of its size.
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

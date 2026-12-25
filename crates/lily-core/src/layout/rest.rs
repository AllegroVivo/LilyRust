//! Rests and how high they sit on the staff.

use super::{Typesetter, log_name};
use crate::{GrobId, Procedure, Value};

/// Draws the rest.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:rest::print", |ts, rest| {
    let glyph = format!("rests.{}", log_name(log(ts, rest)));
    ts.glyph(&glyph).into()
});
/// The `Y-offset` of a rest in staff spaces.
///
/// A whole rest hangs from the line above the middle one. Every other rest has its glyph's
/// origin on the middle line.
pub(crate) static Y_OFFSET_CALLBACK: Procedure =
    Procedure::grob("ly:rest::y-offset-callback", |ts, rest| {
        Value::Inexact(if log(ts, rest) == 0 { 1.0 } else { 0.0 })
    });

/// The duration log of `rest`. It's 0 for a whole rest and 2 for a quarter.
///
/// A rest with no duration counts as a quarter.
pub(super) fn log(ts: &Typesetter<'_>, rest: GrobId) -> i8 {
    ts.grobs().event(rest).and_then(|event| event.duration()).map_or(2, |d| d.log())
}

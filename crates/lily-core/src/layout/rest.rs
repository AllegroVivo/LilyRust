use super::{Typesetter, log_name};
use crate::{GrobId, Procedure, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:rest::print", |ts, rest| {
    let glyph = format!("rests.{}", log_name(log(ts, rest)));
    ts.glyph(&glyph).into()
});
pub(crate) static Y_OFFSET_CALLBACK: Procedure =
    Procedure::grob("ly:rest::y-offset-callback", |ts, rest| {
        Value::Inexact(if log(ts, rest) == 0 { 1.0 } else { 0.0 })
    });

pub(super) fn log(ts: &Typesetter<'_>, rest: GrobId) -> i8 {
    ts.grobs().event(rest).and_then(|event| event.duration()).map_or(2, |d| d.log())
}

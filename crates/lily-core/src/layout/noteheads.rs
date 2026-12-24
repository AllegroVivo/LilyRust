use super::{Typesetter, log_name, smufl_name};
use crate::{Axis, GrobId, Procedure, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:note-head::print", |ts, head| {
    let glyph = glyph_name(ts, head);
    ts.glyph(&glyph).into()
});
pub(crate) static CALC_STEM_ATTACHMENT: Procedure =
    Procedure::grob("ly:note-head::calc-stem-attachment", calc_stem_attachment);

fn glyph_name(ts: &Typesetter<'_>, head: GrobId) -> String {
    let log = ts.grobs().event(head).and_then(|event| event.duration()).map_or(2, |d| d.log());
    format!("noteheads.s{}", log_name(log.min(2)))
}

/// Where the stem meets the head, for the stem's direction.
fn calc_stem_attachment(ts: &mut Typesetter<'_>, head: GrobId) -> Value {
    let up = ts.object(head, "stem").is_none_or(|stem| ts.number(stem, "direction") != Some(-1.0));
    let (x, y) = (ts.extent(head, Axis::X), ts.extent(head, Axis::Y));
    let glyph = smufl_name(&glyph_name(ts, head)).unwrap_or_default();
    let anchor = ts.metrics().anchor(glyph, if up { "stemUpSE" } else { "stemDownNW" });
    let (along, across) = match anchor {
        Some(point) => (
            (point.x - (x.start + x.end) / 2.0) / (x.length() / 2.0),
            (point.y - (y.start + y.end) / 2.0) / (y.length() / 2.0),
        ),
        None => (if up { 1.0 } else { -1.0 }, 0.0),
    };
    Value::pair(Value::Inexact(along), Value::Inexact(across))
}

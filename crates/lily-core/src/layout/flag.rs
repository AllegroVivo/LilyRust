//! Draws flags and hangs them from the tips of their stems.
//!
//! The font says where a flag meets its stem. SMuFL gives each flag an anchor for the corner at
//! the stem's tip, on the left side.
//!
//! See D42 in `docs/decisions.md`.

use super::{Typesetter, smufl_name, stem};
use crate::{Axis, GrobId, Procedure, Value};

/// Draws the flag.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:flag::print", |ts, flag| {
    let glyph = glyph_name(ts, flag);
    ts.glyph(&glyph).into()
});
/// The `X-offset` that puts the flag at the side of its stem.
pub(crate) static CALC_X_OFFSET: Procedure =
    Procedure::grob("ly:flag::calc-x-offset", |ts, flag| offset(ts, flag, Axis::X));
/// The `Y-offset` that puts the flag at the tip of its stem.
pub(crate) static CALC_Y_OFFSET: Procedure =
    Procedure::grob("ly:flag::calc-y-offset", |ts, flag| offset(ts, flag, Axis::Y));

/// The stem that `flag` hangs from.
fn stem_of(ts: &mut Typesetter<'_>, flag: GrobId) -> GrobId {
    ts.grobs().parent(flag, Axis::X).expect("a flag hangs from its stem")
}

/// LilyPond's name for the glyph of `flag`. An eighth's is `flags.u3` or `flags.d3`.
fn glyph_name(ts: &mut Typesetter<'_>, flag: GrobId) -> String {
    let stem = stem_of(ts, flag);
    let direction = if stem::direction(ts, stem) > 0.0 { 'u' } else { 'd' };
    let log = ts.number(stem, "duration-log").unwrap_or(3.0);
    format!("flags.{direction}{log}")
}

/// How far to move `flag` so that its anchor is at the corner of the stem's tip.
///
/// X is counted from the stem. Y is counted from the NoteColumn that holds them both. If the
/// font has no anchor for the flag, its origin goes there.
fn offset(ts: &mut Typesetter<'_>, flag: GrobId, axis: Axis) -> Value {
    let stem = stem_of(ts, flag);
    let is_up = stem::direction(ts, stem) > 0.0;
    let glyph = smufl_name(&glyph_name(ts, flag)).unwrap_or_default();
    let anchor = ts.metrics().anchor(glyph, if is_up { "stemUpNW" } else { "stemDownSW" });
    let (x, y) = anchor.map_or((0.0, 0.0), |point| (point.x, point.y));
    let extent = ts.extent(stem, axis);
    Value::Inexact(match axis {
        Axis::X => extent.start - x,
        Axis::Y if is_up => extent.end - y,
        Axis::Y => extent.start - y,
    })
}

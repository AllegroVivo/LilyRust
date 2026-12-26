//! Ledger lines. One spanner draws all of them for a staff.
//!
//! LilyPond says how far they reach past a head as a fraction of the head's width. SMuFL gives
//! a length instead. [`LENGTH_FRACTION`] turns one into the other.
//!
//! See D33, D41 in `docs/decisions.md`.

use super::{Interval, LINE_THICKNESS, Stencil, Typesetter, smufl_name};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

/// Draws the ledger lines for every head in the spanner's `note-heads`.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:ledger-line-spanner::print", print);
/// How far a ledger line reaches past each side of a head as a fraction of the head's width.
///
/// This is the font's extension over the width of its black head. A black head's lines reach
/// exactly as far as the font says and a wider head's reach further. It's LilyPond's 0.25 if
/// the font doesn't give an extension or has no black head.
pub(crate) static LENGTH_FRACTION: Procedure =
    Procedure::grob("smufl::leger-line-extension", |ts, _| {
        let extension = ts.metrics().engraving_defaults().leger_line_extension;
        let black = smufl_name("noteheads.s2").and_then(|name| ts.metrics().bbox(name));
        Value::Inexact(match extension.zip(black) {
            Some((extension, bbox)) => extension / (bbox.ne.x - bbox.sw.x),
            None => 0.25,
        })
    });

/// The ledger lines as boxes with round ends.
///
/// Each head gets its own lines, so the notes of a chord can draw the same one more than once.
/// Nothing is drawn if the spanner has no staff.
///
/// The line nearest to a head stops halfway to the head's accidental if it would go past that.
fn print(ts: &mut Typesetter<'_>, spanner: GrobId) -> Value {
    let Some(staff) = ts.object(spanner, "staff-symbol") else {
        return Value::Bool(false);
    };
    // The staff position of the top line. The bottom line is as far below the middle.
    let top = ts.number(staff, "line-count").unwrap_or(5.0) - 1.0;
    // `ledger-line-thickness` is a pair. The first part is a multiple of `LINE_THICKNESS` and
    // the second is in staff spaces.
    let thickness = ts.property(staff, Symbol::new("ledger-line-thickness"))
        .and_then(|value| value.interval())
        .map_or(0.0, |pair| pair.start * LINE_THICKNESS + pair.end);
    let fraction = ts.number(spanner, "length-fraction").unwrap_or(0.25);
    let mut stencil = Stencil::empty();
    for head in ts.array(spanner, "note-heads") {
        let position = ts.number(head, "staff-position").unwrap_or(0.0);
        let at = ts.coordinate(head, spanner, Axis::X);
        let extent = ts.extent(head, Axis::X).shifted(at);
        let reach = fraction * extent.length();
        let x = Interval::new(extent.start - reach, extent.end + reach);
        let halfway = ts.object(head, "accidental-grob").map(|sign| {
            let at = ts.coordinate(sign, spanner, Axis::X);
            (ts.extent(sign, Axis::X).end + at + extent.start) / 2.0
        });
        // Staff positions two apart from the first ledger line out to the head.
        let mut line = top + 2.0;
        while line <= position.abs() {
            let y = position.signum() * line / 2.0;
            let y = Interval::new(y - thickness / 2.0, y + thickness / 2.0);
            let mut x = x;
            if line + 2.0 > position.abs() && let Some(halfway) = halfway {
                x.start = x.start.max(halfway);
            }
            stencil = stencil.combined(Stencil::round_box(x, y, thickness));
            line += 2.0;
        }
    }
    stencil.into()
}

//! Staff lines and the font's weights for them and for ledger lines.
//!
//! The middle of the staff is at y = 0. A staff with an even number of lines has no line
//! there.
//!
//! See D33 and D40 in `docs/decisions.md`.

use super::spacing::bar;
use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{Axis, GrobId, Procedure, Side, Value};

/// Draws the staff lines.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:staff-symbol::print", print);
/// The font's staff line thickness as a multiple of [`LINE_THICKNESS`].
pub(crate) static THICKNESS: Procedure = Procedure::grob("smufl::staff-line-thickness", |ts, _| {
    ts.line_weight(|d| d.staff_line_thickness, 1.0)
});
/// The staff's `ledger-line-thickness` from the font.
///
/// It's a pair whose parts are added together. The first is a multiple of [`LINE_THICKNESS`]
/// and the second is in staff spaces. A font that doesn't give a thickness gets LilyPond's.
pub(crate) static LEDGER_LINE_THICKNESS: Procedure =
    Procedure::grob("smufl::leger-line-thickness", |ts, _| {
        let thickness = ts.metrics().engraving_defaults().leger_line_thickness;
        let (lines, spaces) = match thickness {
            Some(thickness) => (thickness / LINE_THICKNESS, 0.0),
            None => (1.0, 0.1),
        };
        Value::pair(Value::Inexact(lines), Value::Inexact(spaces))
    });

/// The lines from the staff's left end to the right edge of its last bar line.
///
/// If the staff doesn't end with a bar line, they go to its last column. The X extent stops
/// half a line's thickness inside each end, so it leaves out the lines' round ends.
fn print(ts: &mut Typesetter<'_>, staff: GrobId) -> Value {
    let right = ts.grobs().bound(staff, Side::Right).expect("a staff ends");
    let thickness = line_thickness(ts, staff);
    let half = thickness / 2.0;
    let width = match bar(ts, right) {
        Some(bar) => ts.coordinate(bar, staff, Axis::X) + ts.extent(bar, Axis::X).end,
        None => ts.coordinate(right, staff, Axis::X),
    };
    let x = Interval::new(0.0, width);
    let mut stencil = Stencil::empty();
    for y in heights(ts, staff) {
        let y = Interval::new(y - half, y + half);
        stencil = stencil.combined(Stencil::round_box(x, y, thickness));
    }
    stencil.with_extent(Axis::X, Interval::new(half, width - half)).into()
}

/// The staff's extent on the Y axis including the thickness of its lines.
///
/// This doesn't draw the staff, so it's safe to use before the columns have been placed.
pub(super) fn height(ts: &mut Typesetter<'_>, staff: GrobId) -> Interval {
    let half = line_thickness(ts, staff) / 2.0;
    let lines = heights(ts, staff).into_iter().map(|y| Interval::new(y - half, y + half));
    lines.fold(Interval::EMPTY, Interval::union)
}

/// How thick the staff's lines are in staff spaces.
fn line_thickness(ts: &mut Typesetter<'_>, staff: GrobId) -> f64 {
    ts.number(staff, "thickness").unwrap_or(1.0) * LINE_THICKNESS
}

/// The height of each staff line from the bottom up in staff spaces.
pub(super) fn heights(ts: &mut Typesetter<'_>, staff: GrobId) -> Vec<f64> {
    let lines = ts.number(staff, "line-count").unwrap_or(5.0) as i32;
    (0..lines).map(|line| f64::from(line) - f64::from(lines - 1) / 2.0).collect()
}

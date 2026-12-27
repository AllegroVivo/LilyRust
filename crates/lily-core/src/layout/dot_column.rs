//! Places augmentation dots to the right of the heads and clear of the staff lines.
//!
//! A DotColumn holds the dots of every note and rest on a staff at one moment, so they line
//! up. The dots themselves are drawn in `dots.rs`.
//!
//! D33, D38, D42 in `docs/decisions.md` have the rules.

use super::{Typesetter, rest};
use crate::{Axis, GrobId, Procedure, Value};

/// The `X-offset` that puts the column to the right of the heads.
pub(crate) static SIDE_POSITION: Procedure = 
    Procedure::grob("ly:dot-column::side-position", side_position);
/// Places the dots at the right height when the column's `positioning-done` is read.
pub(crate) static CALC_POSITIONING_DONE: Procedure = 
    Procedure::grob("ly:dot-column::calc-positioning-done", calc_positioning_done);
/// The column's `padding`. It's as wide as one dot.
pub(crate) static PAD_BY_ONE_DOT_WIDTH: Procedure = 
    Procedure::grob("dot-column-interface::pad-by-one-dot-width", |ts, _| {
        Value::Inexact(ts.glyph("dots.dot").extent(Axis::X).length())
    });

/// How far the column is from its paper column.
///
/// It's `padding` to the right of the head that reaches farthest. Only heads and rests with
/// dots count.
fn side_position(ts: &mut Typesetter<'_>, column: GrobId) -> Value {
    let parent = ts.grobs().parent(column, Axis::X).expect("a column hangs from a paper column");
    let dots = ts.array(column, "dots");
    let mut right = f64::NEG_INFINITY;
    for head in ts.array(column, "side-support-elements") {
        let at = ts.coordinate(head, parent, Axis::X);
        right = right.max(at + ts.extent(head, Axis::X).end);
        let flag = ts.object(head, "stem").and_then(|stem| ts.object(stem, "flag"));
        if let Some(flag) = flag && dots.iter().any(|&dots| is_level(ts, dots, flag)) {
            let at = ts.coordinate(flag, parent, Axis::X);
            right = right.max(at + ts.extent(flag, Axis::X).end);
        }
    }
    Value::Inexact(right + ts.number(column, "padding").unwrap_or(0.0))
}

/// Whether `dots` and `flag` share some height.
fn is_level(ts: &mut Typesetter<'_>, dots: GrobId, flag: GrobId) -> bool {
    let at = ts.coordinate(dots, flag, Axis::Y);
    let height = ts.extent(dots, Axis::Y).shifted(at);
    !height.overlap(ts.extent(flag, Axis::Y)).is_empty()
}

/// Moves each head's dots up or down from the head's own height by translating them.
///
/// The dots of a head on a staff line go up into the space above. The dots of a head in a
/// space stay level with it. A rest's dots depend on its duration.
///
/// This doesn't check whether two heads' dots end up in the same space. The result is always
/// true, since `positioning-done` only has to be read for its effect.
fn calc_positioning_done(ts: &mut Typesetter<'_>, column: GrobId) -> Value {
    for dots in ts.array(column, "dots") {
        let head = ts.grobs().parent(dots, Axis::Y).expect("dots hang from their head");
        let staff = ts.object(dots, "staff-symbol").expect("dots are on a staff");
        // The head's staff position. The lines of a five-line staff are at even positions.
        let position = (2.0 * ts.coordinate(head, staff, Axis::Y)).round();
        let up = if ts.grobs().has_interface(head, "rest-interface") {
            match rest::log(ts, head) {
                // Just below the line that a whole rest hangs from.
                0 => -0.5,
                // Beside the top hook. Every two hooks after the first put it a space higher.
                log => 0.5 + f64::from((log - 3).max(0) / 2),
            }
        } else if position % 2.0 == 0.0 {
            0.5
        } else {
            0.0
        };
        ts.grobs.translate(dots, Axis::Y, up);
    }
    Value::Bool(true)
}

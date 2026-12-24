use super::{Typesetter, rest};
use crate::{Axis, GrobId, Procedure, Value};

pub(crate) static SIDE_POSITION: Procedure = 
    Procedure::grob("ly:dot-column::side-position", side_position);
pub(crate) static CALC_POSITIONING_DONE: Procedure = 
    Procedure::grob("ly:dot-column::calc-positioning-done", calc_positioning_done);
pub(crate) static PAD_BY_ONE_DOT_WIDTH: Procedure = 
    Procedure::grob("dot-column-interface::pad-by-one-dot-width", |ts, _| {
        Value::Inexact(ts.glyph("dots.dot").extent(Axis::X).length())
    });

/// `padding` to the right of the heads the dots belong to.
fn side_position(ts: &mut Typesetter<'_>, column: GrobId) -> Value {
    let parent = ts.grobs().parent(column, Axis::X).expect("a column hangs from a paper column");
    let mut right = f64::NEG_INFINITY;
    for head in ts.array(column, "side-support-elements") {
        let at = ts.coordinate(head, parent, Axis::X);
        right = right.max(at + ts.extent(head, Axis::X).end);
    }
    Value::Inexact(right + ts.number(column, "padding").unwrap_or(0.0))
}

/// Moves each dot whose head is on a staff line up into the space above.
fn calc_positioning_done(ts: &mut Typesetter<'_>, column: GrobId) -> Value {
    for dots in ts.array(column, "dots") {
        let head = ts.grobs().parent(dots, Axis::Y).expect("dots hang from their head");
        let staff = ts.object(dots, "staff-symbol").expect("dots are on a staff");
        let position = (2.0 * ts.coordinate(head, staff, Axis::Y)).round();
        let up = if ts.grobs().has_interface(head, "rest-interface") {
            match rest::log(ts, head) {
                0 => -0.5,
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

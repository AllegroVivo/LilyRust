use super::spacing::bar;
use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{Axis, GrobId, Procedure, Side, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:staff-symbol::print", print);
pub(crate) static THICKNESS: Procedure = Procedure::grob("smufl::staff-line-thickness", |ts, _| {
    ts.line_weight(|d| d.staff_line_thickness, 1.0)
});
pub(crate) static LEDGER_LINE_THICKNESS: Procedure =
    Procedure::grob("smufl::leger-line-thickness", |ts, _| {
        let thickness = ts.metrics().engraving_defaults().leger_line_thickness;
        let (lines, spaces) = match thickness {
            Some(thickness) => (thickness / LINE_THICKNESS, 0.0),
            None => (1.0, 0.1),
        };
        Value::pair(Value::Inexact(lines), Value::Inexact(spaces))
    });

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

pub(super) fn height(ts: &mut Typesetter<'_>, staff: GrobId) -> Interval {
    let half = line_thickness(ts, staff) / 2.0;
    let lines = heights(ts, staff).into_iter().map(|y| Interval::new(y - half, y + half));
    lines.fold(Interval::EMPTY, Interval::union)
}

fn line_thickness(ts: &mut Typesetter<'_>, staff: GrobId) -> f64 {
    ts.number(staff, "thickness").unwrap_or(1.0) * LINE_THICKNESS
}

pub(super) fn heights(ts: &mut Typesetter<'_>, staff: GrobId) -> Vec<f64> {
    let lines = ts.number(staff, "line-count").unwrap_or(5.0) as i32;
    (0..lines).map(|line| f64::from(line) - f64::from(lines - 1) / 2.0).collect()
}

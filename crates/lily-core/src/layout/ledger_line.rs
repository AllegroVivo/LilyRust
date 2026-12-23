use super::{Interval, LINE_THICKNESS, Stencil, Typesetter, smufl_name};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:ledger-line-spanner::print", print);
pub(crate) static LENGTH_FRACTION: Procedure =
    Procedure::grob("smufl::leger-line-extension", |ts, _| {
        let extension = ts.metrics().engraving_defaults().leger_line_extension;
        let black = smufl_name("noteheads.s2").and_then(|name| ts.metrics().bbox(name));
        Value::Inexact(match extension.zip(black) {
            Some((extension, bbox)) => extension / (bbox.ne.x - bbox.sw.x),
            None => 0.25,
        })
    });

fn print(ts: &mut Typesetter<'_>, spanner: GrobId) -> Value {
    let Some(staff) = ts.object(spanner, "staff-symbol") else {
        return Value::Bool(false);
    };
    let top = ts.number(staff, "line-count").unwrap_or(5.0) - 1.0;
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
        let mut line = top + 2.0;
        while line <= position.abs() {
            let y = position.signum() * line / 2.0;
            let y = Interval::new(y - thickness / 2.0, y + thickness / 2.0);
            stencil = stencil.combined(Stencil::round_box(x, y, thickness));
            line += 2.0;
        }
    }
    stencil.into()
}

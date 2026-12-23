use super::{Stencil, Typesetter};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:time-signature::print", print);

const DIGITS: [&str; 10] =
    ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];

fn print(ts: &mut Typesetter<'_>, time: GrobId) -> Value {
    let Some(Value::Pair(fraction)) = ts.property(time, Symbol::new("fraction")) else {
        return Value::Bool(false);
    };
    let (Some(numerator), Some(denominator)) = (fraction.0.number(), fraction.1.number()) else {
        return Value::Bool(false);
    };
    let style = ts.property(time, Symbol::new("style"));
    if style == Some(Value::Symbol(Symbol::new("C")))
        && matches!((numerator, denominator), (4.0, 4.0) | (2.0, 2.0))
    {
        return ts.glyph(&format!("timesig.C{numerator}{denominator}")).into();
    }
    let (top, bottom) = (number(ts, numerator), number(ts, denominator));
    let width = top.extent(Axis::X).length().max(bottom.extent(Axis::X).length());
    let center = |stencil: Stencil| {
        let x = stencil.extent(Axis::X);
        stencil.translated(Axis::X, (width - x.length()) / 2.0 - x.start)
    };
    let top_y = top.extent(Axis::Y).start;
    let bottom_y = bottom.extent(Axis::Y).end;
    let top = center(top).translated(Axis::Y, -top_y);
    let bottom = center(bottom).translated(Axis::Y, -bottom_y);
    top.combined(bottom).into()
}

fn number(ts: &mut Typesetter<'_>, n: f64) -> Stencil {
    let mut row = Stencil::empty();
    for digit in (n as u64).to_string().bytes() {
        let glyph = ts.glyph(DIGITS[usize::from(digit - b'0')]);
        let x = if row.parts().is_empty() { 0.0 } else { row.extent(Axis::X).end };
        row = row.combined(glyph.translated(Axis::X, x));
    }
    row
}

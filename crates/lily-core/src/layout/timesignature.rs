//! Draws time signatures as a C symbol or as two rows of digits.
//!
//! The rows meet at the middle line of the staff. Digits are set side by side by their boxes
//! without the font's kerning. See D34 in `docs/decisions.md`.

use super::{Stencil, Typesetter};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

/// Draws the time signature.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:time-signature::print", print);

/// LilyPond's glyph names for the digits from 0 to 9.
const DIGITS: [&str; 10] =
    ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];

/// A C symbol for 4/4 and 2/2 if `style` is `C`, or else the two numbers one above the other.
///
/// The narrower number is centered on the wider one. Nothing is drawn if `fraction` isn't a
/// pair of numbers.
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
    // Moves a number so that it's centered between 0 and `width`.
    let center = |stencil: Stencil| {
        let x = stencil.extent(Axis::X);
        stencil.translated(Axis::X, (width - x.length()) / 2.0 - x.start)
    };
    // The top number sits on y = 0 and the bottom one hangs from it.
    let top_y = top.extent(Axis::Y).start;
    let bottom_y = bottom.extent(Axis::Y).end;
    let top = center(top).translated(Axis::Y, -top_y);
    let bottom = center(bottom).translated(Axis::Y, -bottom_y);
    top.combined(bottom).into()
}

/// The digits of `n` in a row from left to right.
fn number(ts: &mut Typesetter<'_>, n: f64) -> Stencil {
    let mut row = Stencil::empty();
    for digit in (n as u64).to_string().bytes() {
        let glyph = ts.glyph(DIGITS[usize::from(digit - b'0')]);
        let x = if row.parts().is_empty() { 0.0 } else { row.extent(Axis::X).end };
        row = row.combined(glyph.translated(Axis::X, x));
    }
    row
}

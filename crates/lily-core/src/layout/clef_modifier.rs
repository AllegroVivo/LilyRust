//! The small number above or below a clef such as the 8 of `treble_8`.
//!
//! The number hangs from its clef and only shows where the clef does. LilyRust can only draw
//! a plain 8 or 15 for now. `engraving.rs` warns about the rest.
//!
//! See D38 in `docs/decisions.md`.

use super::{Typesetter, staff_symbol};
use crate::{Axis, GrobId, Grobs, Markup, Procedure, Symbol, Value};

/// Draws the number.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:text-interface::print", print);
/// The number's `break-visibility`. It's the clef's.
pub(crate) static BREAK_VISIBILITY: Procedure =
    Procedure::grob("clef-modifier::inherit-break-visibility", |ts, number| {
        let clef = clef(ts, number);
        ts.property(clef, Symbol::new("break-visibility")).unwrap_or(Value::Bool(false))
    });
/// Works out `parent-alignment-X` from the kind of clef.
pub(crate) static PARENT_ALIGNMENT: Procedure =
    Procedure::grob("ly:clef-modifier::calc-parent-alignment", parent_alignment);
/// The `X-offset` that puts the number near the middle of the clef.
pub(crate) static ALIGNED_ON_PARENT: Procedure =
    Procedure::grob("ly:self-alignment-interface::aligned-on-x-parent", aligned_on_parent);
/// The `Y-offset` that puts the number above or below the clef.
pub(crate) static ALIGNED_SIDE: Procedure =
    Procedure::grob("ly:side-position-interface::y-aligned-side", aligned_side);

/// The clef that `number` hangs from.
fn clef(ts: &mut Typesetter<'_>, number: GrobId) -> GrobId {
    ts.grobs().parent(number, Axis::X).expect("a clefs number hangs from it")
}

/// The glyph for `number`, or `None` if it's anything but a plain 8 or 15.
pub(super) fn glyph(grobs: &Grobs, number: GrobId) -> Option<&'static str> {
    let Some(Value::Markup(Markup::VCenter(text))) = grobs.get(number, Symbol::new("text")) else {
        return None;
    };
    match &**text {
        Markup::Text(text) if **text == *"8" => Some("clefs.8"),
        Markup::Text(text) if **text == *"15" => Some("clefs.15"),
        _ => None,
    }
}

/// The number's glyph with its middle at y = 0.
fn print(ts: &mut Typesetter<'_>, number: GrobId) -> Value {
    let Some(glyph) = glyph(ts.grobs(), number) else {
        return Value::Bool(false);
    };
    let stencil = ts.glyph(glyph);
    let middle = stencil.extent(Axis::Y).center();
    stencil.translated(Axis::Y, -middle).into()
}

/// Whether `number` goes above the clef. It goes below if not.
fn is_above(ts: &mut Typesetter<'_>, number: GrobId) -> bool {
    ts.number(number, "direction") == Some(1.0)
}

/// How far the number goes from the middle of the clef as a part of half the clef's width.
///
/// -1 is the clef's left edge and 1 is its right edge. Only treble and bass clefs move it.
fn parent_alignment(ts: &mut Typesetter<'_>, number: GrobId) -> Value {
    let (clef, above) = (clef(ts, number), is_above(ts, number));
    let Some(Value::String(glyph)) = ts.property(clef, Symbol::new("glyph")) else {
        return Value::Inexact(0.0);
    };
    Value::Inexact(match (&*glyph, above) {
        ("clefs.G", false) => -0.2,
        ("clefs.G", true) => 0.1,
        ("clefs.F", false) => -0.3,
        ("clefs.F", true) => -0.2,
        _ => 0.0,
    })
}

/// How far the number is from the clef's origin on the X axis.
///
/// This centers the number on the clef and then moves it by `parent-alignment-X`.
fn aligned_on_parent(ts: &mut Typesetter<'_>, number: GrobId) -> Value {
    let clef = clef(ts, number);
    let along = ts.number(number, "parent-alignment-X").unwrap_or(0.0);
    let (clef, own) = (ts.extent(clef, Axis::X), ts.extent(number, Axis::X));
    Value::Inexact(clef.center() + along * clef.length() / 2.0 - own.center())
}

/// How far the number is from the clef's origin on the Y axis.
///
/// The number touches the clef's box unless that would leave it less than `staff-padding`
/// from the staff. In that case it moves farther away.
fn aligned_side(ts: &mut Typesetter<'_>, number: GrobId) -> Value {
    let clef = clef(ts, number);
    let staff = ts.object(clef, "staff-symbol").expect("a clef is on a staff");
    let padding = ts.number(number, "staff-padding").unwrap_or(0.0);
    let clef_at = ts.coordinate(clef, staff, Axis::Y);
    let staff = staff_symbol::height(ts, staff);
    let [clef, own] = [clef, number].map(|grob| ts.extent(grob, Axis::Y));
    Value::Inexact(if is_above(ts, number) {
        (clef.end - own.start).max(staff.end + padding - clef_at)
    } else {
        (clef.start - own.end).min(staff.start - padding - clef_at)
    })
}

use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{GrobId, Procedure, Symbol, Value};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:bar-line::print", print);
pub(crate) static CALC_BREAK_VISIBILITY: Procedure =
    Procedure::grob("bar-line::calc-break-visibility", |ts, bar| {
        let shown = ["glyph-left", "glyph", "glyph-right"].map(|key| glyph(ts, bar, key).is_some());
        Value::Vector(shown.map(Value::Bool).into())
    });
pub(crate) static HAIR_THICKNESS: Procedure =
    Procedure::grob("smufl::thin-barline-thickness", |ts, _| {
        ts.line_weight(|d| d.thin_barline_thickness, 1.9)
    });
pub(crate) static THICK_THICKNESS: Procedure =
    Procedure::grob("smufl::thick-barline-thickness", |ts, _| {
        ts.line_weight(|d| d.thick_barline_thickness, 6.0)
    });
pub(crate) static KERN: Procedure =
    Procedure::grob("smufl::barline-separation", |ts, _| {
        ts.line_weight(|d| d.barline_separation, 3.0)
    });

fn glyph(ts: &mut Typesetter<'_>, bar: GrobId, key: &str) -> Option<String> {
    match ts.property(bar, Symbol::new(key))? {
        Value::String(glyph) if !glyph.is_empty() => Some(glyph.to_string()),
        _ => None,
    }
}

fn print(ts: &mut Typesetter<'_>, bar: GrobId) -> Value {
    let key = ["glyph-left", "glyph", "glyph-right"][ts.place(bar)];
    let Some(glyph) = glyph(ts, bar, key) else {
        return Value::Bool(false);
    };
    let lines = ts.object(bar, "staff-symbol").and_then(|staff| ts.number(staff, "line-count"));
    let half = (lines.unwrap_or(5.0) - 1.0) / 2.0;
    let y = Interval::new(-half, half);
    let width = |ts: &mut Typesetter<'_>, key| {
        ts.number(bar, key).unwrap_or(0.0) * LINE_THICKNESS
    };
    let (thin, thick, kern) =
        (width(ts, "hair-thickness"), width(ts, "thick-thickness"), width(ts, "kern"));
    let line = |from: f64, width: f64| {
        Stencil::round_box(Interval::new(from, from + width), y, 0.0)
    };
    match glyph.as_str() {
        "|" => line(0.0, thin).into(),
        "|." => line(0.0, thin).combined(line(thin + kern, thick)).into(),
        _ => {
            ts.warning(format!("bar line {glyph:?} isn't drawn yet"));
            Value::Bool(false)
        }
    }
}

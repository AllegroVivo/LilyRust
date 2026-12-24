use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{Axis, GrobId, Grobs, Procedure, Symbol, Value};

/// Mapping of bar lines LilyRust can draw. As `(barline, end-of-system-barline,
/// start-of-system-barline)`
const BAR_LINES: &[(&str, &str, Option<&str>)] = &[
    ("", "", None),
    ("|", "|", None),
    ("||", "||", None),
    ("|.", "|.", None),
    (".|", "", Some(".|")),
    (".", ".", None),
    ("..", "..", None),
    ("|.|", "|.|", None),
    (";", ";", None),
    ("!", "!", None),
    ("'", "'", None),
    (":|.", ":|.", None),
    (".|:", "", Some(".|:")),
    (".|:-||", "||", Some(".|:-||")),
    (":|.|:", ":|.", Some(".|:")),
    (":|.:", ":|.", Some(".|:")),
    (":..:", ":|.", Some(".|:")),
    (":.|.:", ":|.", Some(".|:")),
];

const PLACES: [&str; 3] = ["glyph-left", "glyph", "glyph-right"];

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

/// What shows of the bar line `kind` where a line breaks.
pub(crate) fn at_break(kind: &str) -> (&str, Option<&'static str>) {
    match BAR_LINES.iter().find(|&&(name, ..)| name == kind) {
        Some(&(_, end, start)) => (end, start),
        None => (kind, None),
    }
}

pub(super) fn is_drawn(grobs: &Grobs, bar: GrobId) -> bool {
    let kind = grobs.get(bar, Symbol::new("glyph"));
    BAR_LINES.iter().any(|&(name, ..)| kind == Some(&Value::String(name.into())))
}

/// How high the bar line is next to a stem.
pub(super) fn solid_height(ts: &mut Typesetter<'_>, bar: GrobId) -> Interval {
    match glyph(ts, bar, PLACES[ts.place(bar)]) { 
        Some(glyph) if glyph.starts_with(['|', '.']) => ts.extent(bar, Axis::Y),
        _ => Interval::EMPTY,
    }
}


fn glyph(ts: &mut Typesetter<'_>, bar: GrobId, key: &str) -> Option<String> {
    match ts.property(bar, Symbol::new(key))? {
        Value::String(glyph) => Some(glyph.to_string()),
        _ => None,
    }
}

fn print(ts: &mut Typesetter<'_>, bar: GrobId) -> Value {
    let Some(glyph) = glyph(ts, bar, PLACES[ts.place(bar)]) else {
        return Value::Bool(false);
    };
    let lines = ts.object(bar, "staff-symbol").and_then(|staff| ts.number(staff, "line-count"));
    let lines = lines.unwrap_or(5.0) as i32;
    let half = f64::from(lines - 1) / 2.0;
    let staff = Interval::new(-half, half);
    let mut width = |key| ts.number(bar, key).unwrap_or(0.0) * LINE_THICKNESS;
    let (thin, thick, kern) = (width("hair-thickness"), width("thick-thickness"), width("kern"));
    let gap = ts.number(bar, "gap").unwrap_or(0.0);
    let by_dots = ts.metrics().engraving_defaults().repeat_barline_dot_separation.unwrap_or(kern);
    let dot = ts.glyph("dots.dot");

    let line = |width, y| Stencil::round_box(Interval::new(0.0, width), y, 0.0);
    let dots = |heights: Vec<f64>| {
        let dots = heights.into_iter().map(|y| dot.clone().translated(Axis::Y, y));
        dots.fold(Stencil::empty(), Stencil::combined)
    };
    let dashes = || {
        let dash = Interval::new((gap - 1.0) / 2.0, (1.0 - gap) / 2.0);
        let dashes = (0..lines).map(|i| {
            let y = dash.shifted(f64::from(i) - half).overlap(staff);
            Stencil::round_box(Interval::new(0.0, thin), y, thin)
        });
        dashes.fold(Stencil::empty(), Stencil::combined)
    };

    let mut stencil = Stencil::empty();
    let (mut end, mut last) = (0.0, None);
    for shape in glyph.chars().take_while(|&shape| shape != '-') {
        let drawn = match shape {
            '|' => line(thin, staff),
            '.' => line(thick, staff),
            ':' => dots(vec![-0.5, 0.5]),
            ';' => dots((1..lines).map(|i| f64::from(i) - half - 0.5).collect()),
            '!' => dashes(),
            '\'' => line(thin, Interval::new(half - 0.5, half + 0.5)),
            _ => continue,
        };
        if let Some(last) = last {
            end += if last == ':' || shape == ':' { by_dots } else { kern };
        }
        stencil = stencil.combined(drawn.translated(Axis::X, end));
        end = stencil.extent(Axis::X).end;
        last = Some(shape);
    }
    if last.is_none() {
        stencil = stencil.with_extent(Axis::X, Interval::new(0.0, 0.0)).with_extent(Axis::Y, staff);
    }
    if glyph.starts_with(':') {
        stencil = stencil.translated(Axis::X, -dot.extent(Axis::X).end - by_dots);
    }
    stencil.into()
}

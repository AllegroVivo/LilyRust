//! Bar lines. This has the kinds there are, what shows where a line breaks, and the drawing.
//!
//! A bar line's name is drawn one character at a time from left to right. `:|.` is dots, then
//! a thin line, then a thick one. The engraver in `translate/bar.rs` uses the same table
//! through [`at_break`], so a new kind only has to be added here.
//!
//! See D38 in `docs/decisions.md`.

use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{Axis, GrobId, Grobs, Procedure, Symbol, Value};

/// The kinds of bar line LilyRust can draw as `(kind, end of a line, start of a line)`.
///
/// The last two are what shows where a line breaks at the bar line. An empty string draws
/// nothing and `None` means there's no bar line at all.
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

/// The properties that hold what a bar line shows at the end of a line, in the middle and at
/// the start. [`Typesetter::place`] gives the index.
const PLACES: [&str; 3] = ["glyph-left", "glyph", "glyph-right"];

/// Draws the bar line.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:bar-line::print", print);
/// The bar line's `break-visibility`. It shows in each place where it has a glyph.
pub(crate) static CALC_BREAK_VISIBILITY: Procedure =
    Procedure::grob("bar-line::calc-break-visibility", |ts, bar| {
        let shown = ["glyph-left", "glyph", "glyph-right"].map(|key| glyph(ts, bar, key).is_some());
        Value::Vector(shown.map(Value::Bool).into())
    });
/// The font's thin bar line as a multiple of [`LINE_THICKNESS`].
pub(crate) static HAIR_THICKNESS: Procedure =
    Procedure::grob("smufl::thin-barline-thickness", |ts, _| {
        ts.line_weight(|d| d.thin_barline_thickness, 1.9)
    });
/// The font's thick bar line as a multiple of [`LINE_THICKNESS`].
pub(crate) static THICK_THICKNESS: Procedure =
    Procedure::grob("smufl::thick-barline-thickness", |ts, _| {
        ts.line_weight(|d| d.thick_barline_thickness, 6.0)
    });
/// The font's space between two bar lines as a multiple of [`LINE_THICKNESS`].
pub(crate) static KERN: Procedure =
    Procedure::grob("smufl::barline-separation", |ts, _| {
        ts.line_weight(|d| d.barline_separation, 3.0)
    });

/// What shows of the bar line `kind` at the end of a line and at the start of the next.
///
/// A kind that isn't in [`BAR_LINES`] shows as it is at the end and not at all at the start.
pub(crate) fn at_break(kind: &str) -> (&str, Option<&'static str>) {
    match BAR_LINES.iter().find(|&&(name, ..)| name == kind) {
        Some(&(_, end, start)) => (end, start),
        None => (kind, None),
    }
}

/// Whether `bar` is one of the kinds in [`BAR_LINES`].
pub(super) fn is_drawn(grobs: &Grobs, bar: GrobId) -> bool {
    let kind = grobs.get(bar, Symbol::new("glyph"));
    BAR_LINES.iter().any(|&(name, ..)| kind == Some(&Value::String(name.into())))
}

/// The bar line's extent on the Y axis for spacing it from a stem.
///
/// It's empty for a bar line that doesn't start with a solid line, so stems next to dots and
/// dashes get no correction.
pub(super) fn solid_height(ts: &mut Typesetter<'_>, bar: GrobId) -> Interval {
    match glyph(ts, bar, PLACES[ts.place(bar)]) { 
        Some(glyph) if glyph.starts_with(['|', '.']) => ts.extent(bar, Axis::Y),
        _ => Interval::EMPTY,
    }
}


/// What `bar` shows according to `key`, or `None` if that isn't a string.
///
/// `key` is one of [`PLACES`].
fn glyph(ts: &mut Typesetter<'_>, bar: GrobId, key: &str) -> Option<String> {
    match ts.property(bar, Symbol::new(key))? {
        Value::String(glyph) => Some(glyph.to_string()),
        _ => None,
    }
}

/// The shapes in the bar line's glyph from left to right.
///
/// Anything after a `-` only tells two kinds with the same shapes apart, so it isn't drawn.
/// A bar line with no shapes draws nothing but is still as high as the staff.
///
/// Unknown characters are skipped. A kind that isn't in [`BAR_LINES`] still draws any shapes
/// it has.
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
    // The space between dots and a line. LilyPond uses the same space as between two lines.
    let by_dots = ts.metrics().engraving_defaults().repeat_barline_dot_separation.unwrap_or(kern);
    let dot = ts.glyph("dots.dot");

    // Each of these starts at x = 0.
    let line = |width, y| Stencil::round_box(Interval::new(0.0, width), y, 0.0);
    let dots = |heights: Vec<f64>| {
        let dots = heights.into_iter().map(|y| dot.clone().translated(Axis::Y, y));
        dots.fold(Stencil::empty(), Stencil::combined)
    };
    let dashes = || {
        // One dash for each staff line with `gap` between them. None goes past the staff.
        let dash = Interval::new((gap - 1.0) / 2.0, (1.0 - gap) / 2.0);
        let dashes = (0..lines).map(|i| {
            let y = dash.shifted(f64::from(i) - half).overlap(staff);
            Stencil::round_box(Interval::new(0.0, thin), y, thin)
        });
        dashes.fold(Stencil::empty(), Stencil::combined)
    };

    let mut stencil = Stencil::empty();
    // Where the last shape ends and which one it was.
    let (mut end, mut last) = (0.0, None);
    for shape in glyph.chars().take_while(|&shape| shape != '-') {
        let drawn = match shape {
            '|' => line(thin, staff),
            '.' => line(thick, staff),
            ':' => dots(vec![-0.5, 0.5]),
            // A dot in every space.
            ';' => dots((1..lines).map(|i| f64::from(i) - half - 0.5).collect()),
            '!' => dashes(),
            // A short tick through the top line.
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
        // Puts the first line at the origin and the dots to the left of it.
        stencil = stencil.translated(Axis::X, -dot.extent(Axis::X).end - by_dots);
    }
    stencil.into()
}

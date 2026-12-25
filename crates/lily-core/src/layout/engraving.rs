//! The result of the `layout()` function.
//!
//! An [`Engraving`] is plain data with no `Music` or property values in it, so it can be
//! sent to another thread. Backends need only this and the font.
//!
//! Music that can't be drawn yet is warned about in [`not_drawn`]. When a feature arrives,
//! its arm should be removed.
//!
//! See D33, D34 and D36 in `docs/decisions.md`.

use lily_syntax::{Diagnostics, Severity, Span};

use std::rc::Rc;

use super::{Interval, Typesetter, bar, clef_modifier, staff_symbol};
use crate::{
    Axis, GrobId, Grobs, Layout, Moment, Music, Object, Rational, Stencil, Symbol, Value,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Engraving {
    pub extent: [Interval; 2],
    pub staff_lines: Vec<f64>,
    pub columns: Vec<PlacedColumn>,
    pub grobs: Vec<PlacedGrob>, // In the order they're drawn
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedColumn {
    pub id: GrobId,
    pub when: Moment,
    pub x: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedGrob {
    pub id: GrobId,
    pub name: &'static str,
    /// The origin of the placed grob.
    pub at: [f64; 2],
    // The box around the placed grob.
    pub extent: [Interval; 2],
    /// Where the grob is located in its source music.
    pub span: Option<Span>,
    /// What it draws, counted from `at`.
    pub stencil: Option<Stencil>,
}

/// What's missing from the drawing of `grob`, if we're unable to draw it entirely yet.
fn not_drawn(grobs: &Grobs, grob: GrobId) -> Option<&'static str> {
    let is_altered = |event: &Music| event.pitch().is_some_and(|p| p.alteration() != Rational::ZERO);
    let is_staff = |&id: &GrobId| grobs.def(id).name == "StaffSymbol";
    match grobs.def(grob).name {
        "NoteHead" if grobs.event(grob).is_some_and(is_altered) => {
            Some("accidentals aren't drawn yet")
        },
        "Flag" => Some("flags and beams aren't drawn yet"),
        "ClefModifier" if clef_modifier::glyph(grobs, grob).is_none() => {
            Some("clef modifier numbers other than a plain 8 or 15 aren't drawn yet")
        },
        "BarLine" if !bar::is_drawn(grobs, grob) => {
            Some("this kind of bar line isn't available yet")
        },
        "Stem" if has_second(grobs, grob) => {
            Some("notes a second or less apart are drawn as overlapping for now")
        },
        "StaffSymbol" if grobs.ids().find(is_staff) != Some(grob) => {
            Some("staves are drawn overlapping for now")
        },
        _ => None,
    }
}

fn has_second(grobs: &Grobs, stem: GrobId) -> bool {
    let Some(Object::Array(heads)) = grobs.object(stem, Symbol::new("note-heads")) else {
        return false;
    };
    let position = |&head: &GrobId| grobs.get(head, Symbol::new("staff-position"))?.number();
    let mut positions: Vec<f64> = heads.iter().filter_map(position).collect();
    positions.sort_by(f64::total_cmp);
    positions.windows(2).any(|pair| pair[1] - pair[0] < 2.0)
}

/// Warns once about each kind of music that isn't drawn yet.
fn warn_not_drawn(grobs: &Grobs, diagnostics: &mut Diagnostics) {
    let mut warned = Vec::new();
    for grob in grobs.ids() {
        let Some(message) = not_drawn(grobs, grob).filter(|message| !warned.contains(message)) else {
            continue;
        };
        warned.push(message);
        match grobs.origin(grob) {
            Some(origin) => diagnostics.warning(origin, message),
            None => diagnostics.push_unplaced(Severity::Warning, message.into()),
        }
    }
}

/// Lays out `grobs`.
pub fn engrave(grobs: Grobs, layout: &Layout, diagnostics: &mut Diagnostics) -> Engraving {
    warn_not_drawn(&grobs, diagnostics);
    let mut ts = Typesetter::new(grobs, layout, diagnostics);
    let system = ts.system();
    let mut extent = [Interval::EMPTY; 2];
    let (mut staff_lines, mut columns, mut grobs) = (Vec::new(), Vec::new(), Vec::new());
    let mut ids: Vec<_> = ts.grobs.ids().filter(|&id| !ts.grobs().is_dead(id)).collect();
    ids.sort_by_cached_key(|&id| ts.number(id, "layer").unwrap_or(1.0) as i64);
    for id in ids {
        let at = [Axis::X, Axis::Y].map(|axis| ts.coordinate(id, system, axis));
        let covers = [Axis::X, Axis::Y]
            .map(|axis| ts.extent(id, axis).shifted(at[axis as usize]));
        extent = [extent[0].union(covers[0]), extent[1].union(covers[1])];
        if ts.grobs().has_interface(id, "staff-symbol-interface") {
            staff_lines = staff_symbol::heights(&mut ts, id);
        }
        if ts.grobs().has_interface(id, "paper-column-interface")
            && let Some(Value::Moment(when)) = ts.property(id, Symbol::new("when"))
        {
            columns.push(PlacedColumn { id, when, x: at[0] });
        }
        let name = ts.grobs().def(id).name;
        let span = ts.grobs().origin(id);
        let stencil = ts.stencil(id).filter(|stencil| !stencil.parts().is_empty());
        let stencil = stencil.map(Rc::unwrap_or_clone);
        grobs.push(PlacedGrob { id, name, at, extent: covers, span, stencil });
    }
    Engraving { extent, staff_lines, columns, grobs }
}

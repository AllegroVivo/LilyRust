//! Runs layout with [`engrave`] and gathers the result into an [`Engraving`].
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

use super::{Interval, Typesetter, bar, clef_modifier, key, staff_symbol};
use crate::{Axis, GrobId, Grobs, Layout, Moment, Object, Stencil, Symbol, Value};

/// A laid out score that's ready for a backend to draw.
///
/// Distances are in staff spaces. Positions are counted from the System grob with y pointing
/// up. Arrays of two hold X and then Y.
#[derive(Clone, Debug, PartialEq)]
pub struct Engraving {
    /// The box around everything in `grobs`.
    pub extent: [Interval; 2],
    /// The height of each staff line from the bottom up. 0 is the middle of the staff.
    ///
    /// Only one staff's lines are kept. If there are more staves, the last one wins.
    pub staff_lines: Vec<f64>,
    /// The live paper columns that have a moment.
    pub columns: Vec<PlacedColumn>,
    /// Every live grob in the order they're drawn. Later ones go on top.
    pub grobs: Vec<PlacedGrob>,
}

/// Where a moment of the music falls across the system.
///
/// A moment can have two columns. One holds items such as clefs and bar lines and the other
/// holds the notes.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedColumn {
    /// The column's own entry in [`Engraving::grobs`] has the same id.
    pub id: GrobId,
    /// The column's moment in the score.
    pub when: Moment,
    /// The column's origin.
    pub x: f64,
}

/// A grob with its final position and what it draws.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedGrob {
    /// The grob's id in the [`Grobs`] that [`engrave`] was given.
    pub id: GrobId,
    /// LilyPond's name for this kind of grob such as `NoteHead`.
    pub name: &'static str,
    /// The origin of the placed grob.
    pub at: [f64; 2],
    /// The box around the placed grob. It's counted from the System and not from `at`. An
    /// axis the grob takes no room on is [`Interval::EMPTY`].
    pub extent: [Interval; 2],
    /// Where the grob is located in its source music, or `None` if nothing written led to it.
    pub span: Option<Span>,
    /// What it draws, or `None` if it draws nothing. Its parts are counted from `at`.
    pub stencil: Option<Stencil>,
}

/// A warning about what's missing from the drawing of `grob`, or `None` if nothing is.
///
/// This runs before layout, so it only sees the property values that translation left.
fn not_drawn(grobs: &Grobs, grob: GrobId) -> Option<&'static str> {
    let is_staff = |&id: &GrobId| grobs.def(id).name == "StaffSymbol";
    match grobs.def(grob).name {
        "NoteSpacing" if has_flags(grobs, grob) => {
            Some("beams aren't drawn yet, so short notes keep their flags")
        },
        "ClefModifier" if clef_modifier::glyph(grobs, grob).is_none() => {
            Some("clef modifier numbers other than a plain 8 or 15 aren't drawn yet")
        },
        "KeySignature" if !key::is_drawn(grobs, grob) => {
            Some("key signatures are drawn without signs past double sharps and flats")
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

/// Whether the notes on both sides of `spacing` have flags. They follow each other in one voice.
fn has_flags(grobs: &Grobs, spacing: GrobId) -> bool {
    let has_flag = |&item: &GrobId| match grobs.object(item, Symbol::new("stem")) {
        Some(&Object::Grob(stem)) => grobs.object(stem, Symbol::new("flag")).is_some(),
        _ => false,
    };
    ["left-items", "right-items"].iter().all(|side| {
        match grobs.object(spacing, Symbol::new(side)) {
            Some(Object::Array(items)) => items.iter().any(has_flag),
            _ => false,
        }
    })
}

/// Whether any two notes on `stem` are a second or less apart.
///
/// Staff positions are half staff spaces, so notes a third apart differ by 2.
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
///
/// The warning points to the first grob it applies to if that grob has a place in the source.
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

/// Lays out `grobs` and collects every live one into an [`Engraving`].
///
/// `layout` supplies the music font's metrics. `diagnostics` receives a warning for each kind
/// of music that can't be drawn yet and any problems found during layout.
///
/// # Panics
///
/// If `grobs` has no System. `translate` should always make one.
pub fn engrave(grobs: Grobs, layout: &Layout, diagnostics: &mut Diagnostics) -> Engraving {
    warn_not_drawn(&grobs, diagnostics);
    let mut ts = Typesetter::new(grobs, layout, diagnostics);
    let system = ts.system();
    let mut extent = [Interval::EMPTY; 2];
    let (mut staff_lines, mut columns, mut grobs) = (Vec::new(), Vec::new(), Vec::new());
    let mut ids: Vec<_> = ts.grobs.ids().filter(|&id| !ts.grobs().is_dead(id)).collect();
    // Lower layers are drawn first. Grobs on the same layer stay in the order they were made.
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

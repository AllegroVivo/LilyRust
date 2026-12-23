use lily_syntax::{Diagnostics, Span};

use super::{Interval, Typesetter, staff_symbol};
use crate::{Axis, GrobId, Grobs, Layout, Moment, Symbol, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Engraving {
    pub extent: [Interval; 2],
    pub staff_lines: Vec<f64>,
    pub columns: Vec<PlacedColumn>,
    pub grobs: Vec<PlacedGrob>,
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
}

/// Lays out `grobs`.
pub fn engrave(grobs: Grobs, layout: &Layout, diagnostics: &mut Diagnostics) -> Engraving {
    let mut ts = Typesetter::new(grobs, layout, diagnostics);
    let system = ts.system();
    let mut extent = [Interval::EMPTY; 2];
    let (mut staff_lines, mut columns, mut grobs) = (Vec::new(), Vec::new(), Vec::new());
    for id in ts.grobs.ids() {
        if ts.grobs.is_dead(id) {
            continue;
        }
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
        let span = ts.grobs().event(id).and_then(|event| event.origin());
        grobs.push(PlacedGrob { id, name, at, extent: covers, span });
    }
    Engraving { extent, staff_lines, columns, grobs }
}

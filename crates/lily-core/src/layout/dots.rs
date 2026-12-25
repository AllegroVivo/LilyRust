//! Draws augmentation dots. `dot_column.rs` places them.

use crate::{Axis, Procedure};

/// Draws all the dots of one note or rest in a row.
///
/// The gap between two dots is as wide as a dot. The number of dots comes from the duration.
/// At least one is always drawn, since only a dotted note or rest has a Dots grob.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:dots::print", |ts, dots| {
    let count = ts.grobs().event(dots).and_then(|event| event.duration()).map_or(0, |d| d.dots());
    let dot = ts.glyph("dots.dot");
    // From the start of one dot to the start of the next.
    let step = 2.0 * dot.extent(Axis::X).length();
    let mut stencil = dot.clone();
    for i in 1..count {
        stencil = stencil.combined(dot.clone().translated(Axis::X, step * f64::from(i)));
    }
    stencil.into()
});

use crate::{Axis, Procedure};

pub(crate) static PRINT: Procedure = Procedure::grob("ly:dots::print", |ts, dots| {
    let count = ts.grobs().event(dots).and_then(|event| event.duration()).map_or(0, |d| d.dots());
    let dot = ts.glyph("dots.dot");
    let step = 2.0 * dot.extent(Axis::X).length();
    let mut stencil = dot.clone();
    for i in 1..count {
        stencil = stencil.combined(dot.clone().translated(Axis::X, step * f64::from(i)));
    }
    stencil.into()
});

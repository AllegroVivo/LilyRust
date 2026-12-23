use crate::{Axis, Procedure};

pub(crate) static WIDTH: Procedure =
    Procedure::grob("ly:axis-group-interface::width", |ts, group| {
        ts.elements_extent(group, Axis::X).into()
    });
pub(crate) static HEIGHT: Procedure =
    Procedure::grob("ly:axis-group-interface::height", |ts, group| {
        ts.elements_extent(group, Axis::Y).into()
    });

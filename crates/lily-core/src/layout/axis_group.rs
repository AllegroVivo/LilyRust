//! The extents of grobs that group others.
//!
//! Both cover the group's live elements and are counted from the group's own position.

use crate::{Axis, Procedure};

/// The group's `X-extent`.
pub(crate) static WIDTH: Procedure =
    Procedure::grob("ly:axis-group-interface::width", |ts, group| {
        ts.elements_extent(group, Axis::X).into()
    });
/// The group's `Y-extent`.
pub(crate) static HEIGHT: Procedure =
    Procedure::grob("ly:axis-group-interface::height", |ts, group| {
        ts.elements_extent(group, Axis::Y).into()
    });

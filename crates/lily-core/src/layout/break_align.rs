//! Break alignment. This puts the clefs, key signatures, time signatures and bar lines of a
//! non-musical column in order and spaces them out.
//!
//! Each kind of item has a BreakAlignGroup, and a BreakAlignment holds the column's groups.
//! The order comes from the alignment's `break-align-orders`. The distance from one group to
//! the next comes from the `space-alist` of an item in the first of the two.
//!
//! [`next_start`] is also how `spacing.rs` finds the distance to the note after these items.
//!
//! See D33 in `docs/decisions.md`.

use super::{Interval, Typesetter};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

/// Places the groups of a BreakAlignment when its `positioning-done` is read.
pub(crate) static CALC_POSITIONING_DONE: Procedure =
    Procedure::grob("ly:break-alignment-interface::calc-positioning-done", calc_positioning_done);
/// The `break-visibility` of a BreakAlignGroup. It shows wherever any of its items does.
///
/// An item with no `break-visibility` shows everywhere.
pub(crate) static CALC_BREAK_VISIBILITY: Procedure =
    Procedure::grob("ly:break-aligned-interface::calc-break-visibility", |ts, group| {
        // At the end of a line, in the middle, and at the start.
        let mut shown = [false; 3];
        for element in ts.array(group, "elements") {
            let visibility = ts.property(element, Symbol::new("break-visibility"));
            for (place, shown) in shown.iter_mut().enumerate() {
                *shown |= match &visibility {
                    Some(Value::Vector(visible)) => visible[place] == Value::Bool(true),
                    _ => true,
                };
            }
        }
        Value::Vector(shown.map(Value::Bool).into())
    });

/// Places the groups of `alignment` from left to right by translating them.
///
/// The first group's left edge goes on the column. At the end of a line it's the right edge
/// of the last group that does, plus any space its `space-alist` asks for there.
///
/// Groups that `break-align-orders` doesn't list go last. The result is always true, since
/// `positioning-done` only has to be read for its effect.
fn calc_positioning_done(ts: &mut Typesetter<'_>, alignment: GrobId) -> Value {
    let place = ts.place(alignment);
    let orders = ts.property(alignment, Symbol::new("break-align-orders"));
    let order: &[Value] = match &orders {
        Some(Value::Vector(orders)) => match &orders[place] {
            Value::List(order) => order,
            _ => &[],
        },
        _ => &[],
    };
    // Each group with its place in the order, its `break-align-symbol` and its X extent.
    let mut groups = Vec::new();
    for group in ts.array(alignment, "elements") {
        if let Some(Value::Symbol(symbol)) = ts.property(group, Symbol::new("break-align-symbol")) {
            let rank = order.iter().position(|name| *name == Value::Symbol(symbol));
            let extent = ts.extent(group, Axis::X);
            groups.push((rank.unwrap_or(order.len()), group, symbol, extent));
        }
    }
    groups.sort_by_key(|&(rank, ..)| rank);
    let right_edge = Symbol::new("right-edge");
    let last_shown = groups.iter().rposition(|(.., extent)| !extent.is_empty());
    // The last group that takes up room. It's paired with where its origin and right edge are.
    let mut last = None;
    let mut placed = Vec::new();
    for (index, (_, group, symbol, extent)) in groups.into_iter().enumerate() {
        let offset = if !extent.is_empty() {
            let offset = start_after(ts, last, symbol) - extent.start;
            last = Some((group, Interval::new(offset, offset + extent.end)));
            offset
        } else if Some(index) > last_shown {
            // A group that takes no room goes at the right edge if nothing shows after it.
            start_after(ts, last, right_edge)
        } else {
            // Otherwise it goes at the origin of the last group that takes up room.
            last.map_or(0.0, |(_, reach)| reach.start)
        };
        placed.push((group, offset));
    }
    let shift = if place == 0 { -start_after(ts, last, right_edge) } else { 0.0 };
    for (group, offset) in placed {
        ts.grobs.translate(group, Axis::X, offset + shift);
    }
    Value::Bool(true)
}

/// Where `next` starts after the group in `last`, or 0 if there's no group before it.
///
/// The first item in the group decides the distance. If it has none for `next`, there's no
/// space between them.
fn start_after(ts: &mut Typesetter<'_>, last: Option<(GrobId, Interval)>, next: Symbol) -> f64 {
    let Some((group, reach)) = last else {
        return 0.0;
    };
    let item = ts.array(group, "elements")[0];
    next_start(ts, item, reach, next).unwrap_or(reach.end)
}

/// Where `next` starts after `item`, or `None` if its `space-alist` has no entry for that.
///
/// `reach` is what `item` covers, and the result is counted from the same point as `reach`.
/// `next` is a `break-align-symbol` or a name such as `first-note` or `right-edge`.
///
/// A `minimum-space` or `minimum-fixed-space` entry counts from the start of `reach` but never
/// lets the two overlap. Every other style counts from the end of `reach`.
pub(super) fn next_start(
    ts: &mut Typesetter<'_>,
    item: GrobId,
    reach: Interval,
    next: Symbol,
) -> Option<f64> {
    let alist = ts.property(item, Symbol::new("space-alist"))?;
    let Value::Pair(entry) = alist.assoc(next)? else {
        return None;
    };
    let distance = entry.1.number()?;
    let from_left_edge = ["minimum-space", "minimum-fixed-space"]
        .iter()
        .any(|style| entry.0 == Value::Symbol(Symbol::new(style)));
    Some(if from_left_edge {
        (reach.start + distance).max(reach.end)
    } else {
        reach.end + distance
    })
}

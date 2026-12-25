use super::{Interval, Typesetter};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

pub(crate) static CALC_POSITIONING_DONE: Procedure =
    Procedure::grob("ly:break-alignment-interface::calc-positioning-done", calc_positioning_done);
pub(crate) static CALC_BREAK_VISIBILITY: Procedure =
    Procedure::grob("ly:break-aligned-interface::calc-break-visibility", |ts, group| {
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
    let mut last = None;
    let mut placed = Vec::new();
    for (index, (_, group, symbol, extent)) in groups.into_iter().enumerate() {
        let offset = if !extent.is_empty() {
            let offset = start_after(ts, last, symbol) - extent.start;
            last = Some((group, Interval::new(offset, offset + extent.end)));
            offset
        } else if Some(index) > last_shown {
            start_after(ts, last, right_edge)
        } else {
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

/// Where `next` starts after `last`.
fn start_after(ts: &mut Typesetter<'_>, last: Option<(GrobId, Interval)>, next: Symbol) -> f64 {
    let Some((group, reach)) = last else {
        return 0.0;
    };
    let item = ts.array(group, "elements")[0];
    next_start(ts, item, reach, next).unwrap_or(reach.end)
}

/// Where `next` starts after `item`, which covers `reach`.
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

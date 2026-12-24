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
        let extent = ts.extent(group, Axis::X);
        if !extent.is_empty() {
            let symbol = ts.property(group, Symbol::new("break-align-symbol"));
            let rank = order.iter().position(|name| Some(name) == symbol.as_ref());
            groups.push((rank.unwrap_or(order.len()), group, symbol, extent));
        }
    }
    groups.sort_by_key(|&(rank, ..)| rank);
    let mut placed: Vec<(GrobId, f64, Interval)> = Vec::new();
    for (_, group, symbol, extent) in groups {
        let start = match placed.last() {
            None => 0.0,
            Some(&(left, _, reach)) => match (ts.array(left, "elements").first(), symbol) {
                (Some(&item), Some(Value::Symbol(next))) => {
                    next_start(ts, item, reach, next).unwrap_or(reach.end)
                },
                _ => reach.end,
            },
        };
        let offset = start - extent.start;
        placed.push((group, offset, Interval::new(offset, offset + extent.end)));
    }
    let shift = match placed.last() {
        Some(&(.., reach)) if place == 0 => -reach.end,
        _ => 0.0,
    };
    for (group, offset, _) in placed {
        ts.grobs.translate(group, Axis::X, offset + shift);
    }
    Value::Bool(true)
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

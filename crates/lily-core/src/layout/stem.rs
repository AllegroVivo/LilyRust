use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{Axis, GrobId, Procedure, Rational, Symbol, Value};

pub(crate) static CALC_DIRECTION: Procedure =
    Procedure::grob("ly:stem::calc-direction", calc_direction);
pub(crate) static CALC_LENGTH: Procedure = Procedure::grob("ly:stem::calc-length", calc_length);
pub(crate) static OFFSET_CALLBACK: Procedure =
    Procedure::grob("ly:stem::offset-callback", offset_callback);
pub(crate) static PRINT: Procedure = Procedure::grob("ly:stem::print", print);
pub(crate) static THICKNESS: Procedure =
    Procedure::grob("smufl::stem-thickness", |ts, _| ts.line_weight(|d| d.stem_thickness, 1.3));

const BLOT: f64 = 0.08;

/// The stem's note heads with their staff positions, lowest first.
pub(super) fn heads(ts: &mut Typesetter<'_>, stem: GrobId) -> Vec<(f64, GrobId)> {
    let mut heads: Vec<_> = ts.array(stem, "note-heads").into_iter()
        .map(|head| (ts.number(head, "staff-position").unwrap_or(0.0), head))
        .collect();
    heads.sort_by(|a, b| a.0.total_cmp(&b.0));
    heads
}

pub(super) fn direction(ts: &mut Typesetter<'_>, stem: GrobId) -> f64 {
    ts.number(stem, "direction").unwrap_or(1.0)
}

fn calc_direction(ts: &mut Typesetter<'_>, stem: GrobId) -> Value {
    let heads = heads(ts, stem);
    let balance = heads.first().zip(heads.last()).map_or(0.0, |(low, high)| low.0 + high.0);
    let direction = if balance > 0.0 {
        -1.0
    } else if balance < 0.0 {
        1.0
    } else {
        ts.number(stem, "neutral-direction").unwrap_or(-1.0)
    };
    Value::Exact(Rational::from(direction as i64))
}

/// The number at `index` in the `details` list `key`.
fn detail(ts: &mut Typesetter<'_>, stem: GrobId, key: &str, index: usize) -> Option<f64> {
    let details = ts.property(stem, Symbol::new("details"))?;
    let Value::List(numbers) = details.assoc(Symbol::new(key))? else {
        return None;
    };
    numbers.get(index).or(numbers.last())?.number()
}

/// The note head nearest the stem's tip.
fn ends(ts: &mut Typesetter<'_>, stem: GrobId) -> Option<(GrobId, GrobId)> {
    let heads = heads(ts, stem);
    let (low, high) = (heads.first()?.1, heads.last()?.1);
    Some(if direction(ts, stem) > 0.0 { (high, low) } else { (low, high) })
}

/// Where the stem starts, on its farthest head, in staff spaces from the heads' parent.
fn begin(ts: &mut Typesetter<'_>, head: GrobId) -> f64 {
    let y = ts.offset(head, Axis::Y);
    let extent = ts.extent(head, Axis::Y);
    let attachment = ts.property(head, Symbol::new("stem-attachment"));
    let across = attachment.and_then(|value| value.interval()).map_or(0.0, |pair| pair.end);
    y + (extent.start + extent.end) / 2.0 + across * extent.length() / 2.0
}

fn calc_length(ts: &mut Typesetter<'_>, stem: GrobId) -> Value {
    let Some((tip_head, begin_head)) = ends(ts, stem) else {
        return Value::Inexact(0.0);
    };
    let direction = direction(ts, stem);
    let flags = ts.number(stem, "duration-log").map_or(0, |log| (log as usize).saturating_sub(2));
    let length = 2.0 * detail(ts, stem, "lengths", flags).unwrap_or(3.5);
    let shorten = 2.0 * detail(ts, stem, "stem-shorten", flags).unwrap_or(1.0);
    let position = ts.number(tip_head, "staff-position").unwrap_or(0.0);
    let mut tip = position + direction * length;
    let beyond = direction * position;
    if beyond >= 0.0 {
        tip -= direction * ((beyond + 1.0) / 3.0).min(shorten);
    }
    if direction * tip < 0.0 {
        tip = 0.0;
    }
    let begin = 2.0 * begin(ts, begin_head);
    Value::Inexact(direction * (tip - begin))
}

/// Whether the stem shows.
fn visible(ts: &mut Typesetter<'_>, stem: GrobId) -> bool {
    let log = ts.number(stem, "duration-log").unwrap_or(2.0);
    log >= 1.0 && !ts.array(stem, "note-heads").is_empty()
}

/// From the stem's farthest head to its tip.
fn print(ts: &mut Typesetter<'_>, stem: GrobId) -> Value {
    if !visible(ts, stem) {
        return Value::Bool(false);
    }
    let Some((_, begin_head)) = ends(ts, stem) else {
        return Value::Bool(false);
    };
    let begin = begin(ts, begin_head);
    let tip = begin + direction(ts, stem) * ts.number(stem, "length").unwrap_or(0.0) / 2.0;
    let half = ts.number(stem, "thickness").unwrap_or(1.3) * LINE_THICKNESS / 2.0;
    let y = Interval::new(begin.min(tip), begin.max(tip));
    Stencil::round_box(Interval::new(-half, half), y, BLOT).into()
}

fn offset_callback(ts: &mut Typesetter<'_>, stem: GrobId) -> Value {
    let heads = [ts.array(stem, "note-heads"), ts.array(stem, "rests")].concat();
    let Some(&head) = heads.first() else {
        return Value::Inexact(0.0);
    };
    let x = ts.offset(head, Axis::X);
    let extent = ts.extent(head, Axis::X);
    let middle = x + (extent.start + extent.end) / 2.0;
    if !visible(ts, stem) {
        return Value::Inexact(middle);
    }
    let attachment = ts.property(head, Symbol::new("stem-attachment"));
    let along = attachment.and_then(|value| value.interval()).map_or(0.0, |pair| pair.start);
    let half = ts.number(stem, "thickness").unwrap_or(1.3) * LINE_THICKNESS / 2.0;
    Value::Inexact(middle + along * extent.length() / 2.0 - direction(ts, stem) * half)
}

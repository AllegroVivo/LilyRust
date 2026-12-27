//! The direction, length, position and drawing of stems.
//!
//! A stem begins at the head farthest from its tip. The other heads of a chord are between
//! that one and the tip. The engraver that makes the stems is in `translate/stem.rs`.
//!
//! Two units meet here. `staff-position` and `length` are in half staff spaces. Offsets,
//! extents, stencils and the entries in `details` are in staff spaces.
//!
//! D33, D42 in `docs/decisions.md` has the rules for shortening and stretching.

use super::{Interval, LINE_THICKNESS, Stencil, Typesetter};
use crate::{Axis, GrobId, Procedure, Rational, Symbol, Value};

/// Works out `direction` from the heads.
pub(crate) static CALC_DIRECTION: Procedure =
    Procedure::grob("ly:stem::calc-direction", calc_direction);
/// Works out `length` from the heads and the duration.
pub(crate) static CALC_LENGTH: Procedure = Procedure::grob("ly:stem::calc-length", calc_length);
/// The `X-offset` that puts the stem at the side of its head.
pub(crate) static OFFSET_CALLBACK: Procedure =
    Procedure::grob("ly:stem::offset-callback", offset_callback);
/// Draws the stem.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:stem::print", print);
/// The font's stem thickness as a multiple of [`LINE_THICKNESS`].
pub(crate) static THICKNESS: Procedure =
    Procedure::grob("smufl::stem-thickness", |ts, _| ts.line_weight(|d| d.stem_thickness, 1.3));

/// The diameter of the stem's rounded corners in staff spaces.
const BLOT: f64 = 0.08;

/// The stem's note heads with their staff positions. The lowest comes first.
pub(super) fn heads(ts: &mut Typesetter<'_>, stem: GrobId) -> Vec<(f64, GrobId)> {
    let mut heads: Vec<_> = ts.array(stem, "note-heads").into_iter()
        .map(|head| (ts.number(head, "staff-position").unwrap_or(0.0), head))
        .collect();
    heads.sort_by(|a, b| a.0.total_cmp(&b.0));
    heads
}

/// The stem's direction. 1 is up and -1 is down.
pub(super) fn direction(ts: &mut Typesetter<'_>, stem: GrobId) -> f64 {
    ts.number(stem, "direction").unwrap_or(1.0)
}

/// Points the stem toward the middle line from the head farthest from it.
///
/// If the highest and lowest heads are equally far from the line, `neutral-direction` decides.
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

/// The number at `index` in the `details` list `key`, or the last one if the list is shorter.
fn detail(ts: &mut Typesetter<'_>, stem: GrobId, key: &str, index: usize) -> Option<f64> {
    let details = ts.property(stem, Symbol::new("details"))?;
    let Value::List(numbers) = details.assoc(Symbol::new(key))? else {
        return None;
    };
    numbers.get(index).or(numbers.last())?.number()
}

/// The head nearest the stem's tip and the head where the stem begins.
///
/// They're the same head if there's only one. The result is `None` if there are no heads.
fn ends(ts: &mut Typesetter<'_>, stem: GrobId) -> Option<(GrobId, GrobId)> {
    let heads = heads(ts, stem);
    let (low, high) = (heads.first()?.1, heads.last()?.1);
    Some(if direction(ts, stem) > 0.0 { (high, low) } else { (low, high) })
}

/// The height where a stem that begins at `head` meets it.
///
/// It's in staff spaces from the head's parent. `stem-attachment` says where on the head that
/// is. It goes from -1 to 1 across the head in each direction with 0 in the center.
fn begin(ts: &mut Typesetter<'_>, head: GrobId) -> f64 {
    let y = ts.offset(head, Axis::Y);
    let extent = ts.extent(head, Axis::Y);
    let attachment = ts.property(head, Symbol::new("stem-attachment"));
    let across = attachment.and_then(|value| value.interval()).map_or(0.0, |pair| pair.end);
    y + (extent.start + extent.end) / 2.0 + across * extent.length() / 2.0
}

/// The stem's length from where it begins to its tip in half staff spaces.
///
/// The usual length is counted from the head nearest the tip and depends on the number of
/// flags. It then changes in two cases:
/// - A stem that points away from the middle line or starts on it is shortened. The farther
///   its head is from the line, the more it loses. `stem-shorten` is the most it can lose. A
///   stem with flags loses less for each step.
/// - A stem that would stop short of the middle line is stretched to reach it.
fn calc_length(ts: &mut Typesetter<'_>, stem: GrobId) -> Value {
    let Some((tip_head, begin_head)) = ends(ts, stem) else {
        return Value::Inexact(0.0);
    };
    let direction = direction(ts, stem);
    // A quarter's `duration-log` is 2, and each step past that adds a flag.
    let flags = ts.number(stem, "duration-log").map_or(0, |log| (log as usize).saturating_sub(2));
    let length = 2.0 * detail(ts, stem, "lengths", flags).unwrap_or(3.5);
    let shorten = 2.0 * detail(ts, stem, "stem-shorten", flags).unwrap_or(1.0);
    let position = ts.number(tip_head, "staff-position").unwrap_or(0.0);
    let mut tip = position + direction * length;
    // How far the head is past the middle line in the stem's direction.
    let beyond = direction * position;
    if beyond >= 0.0 {
        let steps = if flags == 0 { 3.0 } else { 4.0 };
        tip -= direction * ((beyond + 1.0) / steps).min(shorten);
    }
    if direction * tip < 0.0 {
        tip = 0.0;
    }
    let begin = 2.0 * begin(ts, begin_head);
    Value::Inexact(direction * (tip - begin))
}

/// Whether the stem shows. It doesn't for whole notes, breves and rests.
fn visible(ts: &mut Typesetter<'_>, stem: GrobId) -> bool {
    let log = ts.number(stem, "duration-log").unwrap_or(2.0);
    log >= 1.0 && !ts.array(stem, "note-heads").is_empty()
}

/// A box from where the stem begins to its tip. It's centered on the stem's X position.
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

/// The X position of the stem's center counted from the heads' parent.
///
/// The stem's outer edge lines up with where it meets the head. That's its right edge for an
/// up stem and its left edge for a down stem. A stem that doesn't show goes in the middle of
/// its head or rest.
///
/// The first head made decides this, whether or not it's the lowest.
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

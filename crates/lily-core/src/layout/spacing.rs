//! Horizontal spacing. This works out how far each column is from the one before it.
//!
//! The distance is the larger of two:
//! - The spring from [`ideal`] grows with the time between the columns. Stems, bar lines and
//!   clefs adjust it.
//! - The rod is [`gap`] plus [`PADDING`]. It keeps what's in the columns from touching.
//!
//! There's only one system for now, so springs are never stretched or squeezed. Rods compare
//! boxes where LilyPond follows the outlines of the glyphs.
//!
//! Each moment has a non-musical column for items such as clefs and bar lines. A musical one
//! for the notes comes after it. Distances are in staff spaces and lengths of time are in
//! whole notes.
//!
//! D33, D38, D40, D41, D42 in `docs/decisions.md` have the rules, how they were found, and
//! the known differences from LilyPond.

use super::{Interval, Typesetter, bar, break_align, staff_symbol, stem};
use crate::{Axis, GrobId, Moment, Procedure, Symbol, Value};

/// Works out the SpacingSpanner's `common-shortest-duration`.
pub(crate) static CALC_COMMON_SHORTEST_DURATION: Procedure = Procedure::grob(
    "ly:spacing-spanner::calc-common-shortest-duration",
    calc_common_shortest_duration
);

/// How far a rod keeps two boxes apart.
const PADDING: f64 = 0.3;
/// How far an item's box is widened first, unless `extra-spacing-width` specifies otherwise.
const EXTRA_WIDTH: Interval = Interval { start: -0.1, end: 0.1 };
/// How far a musical item's box is stretched up and down.
const EXTRA_HEIGHT: f64 = 0.23;
/// How far past its ends a bar line keeps accidentals and dots away.
const BAR_REACH: f64 = 1.0;
/// How far past its ends a clef keeps accidentals away.
const CLEF_REACH: f64 = 0.1;
/// The height of the first ledger line above the middle of the staff.
const LEDGER: f64 = 3.0;
/// The length of stem that corrections are counted in.
const STEM: f64 = 3.5;
/// How far a column that draws nothing goes before the next one.
const LOOSE: f64 = 0.7;
/// How much of the spacing increment a measure of skips gets for each common shortest
/// duration in it.
const SKIPS: f64 = 0.8;

/// The note length that the spacing of the whole score is based on.
///
/// This finds the shortest note or rest that starts in each measure and takes the length that
/// comes up most often. A measure counts as several if the line can break inside it. The
/// shorter length wins a tie. The result is never longer than `base-shortest-duration`.
fn calc_common_shortest_duration(ts: &mut Typesetter<'_>, spanner: GrobId) -> Value {
    // The shortest length in each measure. The first is for anything before the first measure.
    let mut measures = vec![Moment::INFINITY];
    for column in columns(ts) {
        if ts.grobs().is_non_musical(column) && can_break(ts, column) {
            measures.push(Moment::INFINITY);
        }
        if let Some(starter) = moment(ts, column, "shortest-starter-duration")
            && let Some(shortest) = measures.last_mut()
        {
            *shortest = starter.min(*shortest);
        }
    }
    measures.retain(|&shortest| shortest != Moment::INFINITY);
    measures.sort();
    // `max_by_key` keeps the last of equals. Reversing makes that the shortest.
    let common = measures.chunk_by(|a, b| a == b).rev().max_by_key(|same| same.len());
    let common = common.map_or(Moment::INFINITY, |same| same[0]);
    let base = moment(ts, spanner, "base-shortest-duration").unwrap_or(Moment::INFINITY);
    Value::Moment(common.min(base))
}

/// Every paper column in the order they were made, including dead ones.
fn columns(ts: &mut Typesetter<'_>) -> Vec<GrobId> {
    let grobs = ts.grobs();
    grobs.ids().filter(|&grob| grobs.has_interface(grob, "paper-column-interface")).collect()
}

/// The value of `key` on `grob`, or `None` if it isn't a moment.
fn moment(ts: &mut Typesetter<'_>, grob: GrobId, key: &str) -> Option<Moment> {
    match ts.property(grob, Symbol::new(key))? {
        Value::Moment(moment) => Some(moment),
        _ => None,
    }
}

/// `length` as a number of whole notes. It must be finite.
fn whole_notes(length: Moment) -> f64 {
    let main = length.main();
    main.num() as f64 / main.den() as f64
}

/// The measure that the columns being placed are in.
#[derive(Copy, Clone)]
struct Measure {
    /// The column it starts at, or `None` before the first one.
    start: Option<GrobId>,
    /// The measure's full length, or infinity before the first measure.
    length: Moment,
    /// Whether the first notes or rests last past the middle of the measure.
    is_full: bool,
}

/// Places the live columns along the line by translating them. The first one stays at 0.
///
/// Loose columns are skipped at first. Each goes [`LOOSE`] before the next column placed.
pub(super) fn place_columns(ts: &mut Typesetter<'_>) {
    let columns = columns(ts);
    let mut measure = Measure { start: None, length: Moment::INFINITY, is_full: false };
    // `left` is the last column placed and the measure that starts at it or holds it.
    let (mut left, mut x) = (None, 0.0);
    let mut loose = Vec::new();
    for (index, &column) in columns.iter().enumerate() {
        let is_loose = is_loose(ts, &columns, index);
        let is_placed = !is_loose && !ts.grobs().is_dead(column);
        if is_loose {
            loose.push(column);
        } else if is_placed {
            if let Some((left, measure)) = left {
                let gap = gap(ts, columns[left], column);
                x += ideal(ts, &columns[left..=index], measure).max(gap + PADDING);
                ts.grobs.translate(column, Axis::X, x);
            }
            for loose in loose.drain(..) {
                ts.grobs.translate(loose, Axis::X, x - LOOSE);
            }
        }
        if let Some(length) = moment(ts, column, "measure-length") {
            // Command columns alternate with musical ones, so the next one is two along.
            let next = columns.get(index + 2).filter(|&&next| !ts.grobs().is_dead(next));
            let half = whole_notes(length) / 2.0;
            let is_full = next.is_some_and(|&next| whole_notes(between(ts, column, next)) > half);
            measure = Measure { start: Some(column), length, is_full };
        }
        if is_placed {
            left = Some((index, measure));
        }
    }
}

/// Whether the column at `index` is a live one that draws nothing between two musical ones.
///
/// Dead columns are passed over to find the columns on either side.
fn is_loose(ts: &mut Typesetter<'_>, columns: &[GrobId], index: usize) -> bool {
    let (column, grobs) = (columns[index], ts.grobs());
    let is_live = |column: &&GrobId| !grobs.is_dead(**column);
    let before = columns[..index].iter().rfind(is_live);
    let after = columns[index + 1..].iter().find(is_live);
    let is_musical = |side: Option<&GrobId>| side.is_some_and(|&side| !grobs.is_non_musical(side));
    is_live(&&column)
        && is_musical(before)
        && is_musical(after)
        && ts.array(column, "elements").into_iter().all(|item| {
            ts.grobs.is_dead(item) || ts.stencil(item).is_none_or(|s| s.parts().is_empty())
        })
}

/// The spring from the first of `columns` to the last.
///
/// The ones between them are dead or loose. `measure` is the one at the first column.
///
/// NoteSpacing and StaffSpacing grobs on the first column each ask for a distance to the last
/// one, and the spring is their average. If none do, it's the room for the time between the
/// columns on top of what keeps them from overlapping. Skipped measures get room for the
/// length of the measure in place of the time.
fn ideal(ts: &mut Typesetter<'_>, columns: &[GrobId], measure: Measure) -> f64 {
    let (left, right) = (columns[0], columns[columns.len() - 1]);
    // No notes start between two non-musical columns that are next to each other.
    let is_skipped = ts.grobs().is_non_musical(left) && ts.grobs().is_non_musical(right);
    let wishes = if is_skipped { Vec::new() } else { ts.array(left, "spacing-wishes") };
    let mut asked = Vec::new();
    for wish in wishes {
        if ts.array(wish, "right-items").iter().any(|&item| ts.column(item) == right) {
            asked.extend(if ts.grobs().has_interface(wish, "note-spacing-interface") {
                note_spacing(ts, wish, right, measure)
            } else {
                staff_spacing(ts, wish, right, measure)
            });
        }
    }
    if !asked.is_empty() {
        return asked.iter().sum::<f64>() / asked.len() as f64;
    }
    let is_silent = moment(ts, columns[1], "shortest-playing-duration") == Some(Moment::INFINITY);
    let room = if is_skipped && is_silent && can_break(ts, left) && can_break(ts, right) {
        let length = if measure.start.is_some() { whole_notes(measure.length) } else { 1.0 };
        SKIPS * length / shortest(ts, left) * increment(ts, left)
    } else {
        let time = whole_notes(between(ts, left, right));
        room(ts, left, time)
    };
    gap(ts, left, right) + room
}

/// Whether the line could end at `column`.
fn can_break(ts: &mut Typesetter<'_>, column: GrobId) -> bool {
    let permission = ts.property(column, Symbol::new("line-break-permission"));
    !matches!(permission, Some(Value::List(never)) if never.is_empty())
}

/// The distance the NoteSpacing `wish` asks for from its own column to `right`.
///
/// The shortest note sounding gets room for its length. If it lasts past `right`, only the
/// share of the room up to `right` counts. The distance starts at the right edge of the heads
/// and is one increment less than that room.
///
/// It's then adjusted for what's in `right`. A stem with a flag in the first column counts as
/// no stem here:
/// - A bar line is measured to its left edge. An up stem before it adds a little room and a
///   down stem takes some away.
/// - Stems in opposite directions do the same by how much height they share. Stems in the same
///   direction get more room for a leap up and less for a leap down, unless `right` has an
///   accidental.
/// - A clef, key signature or time signature moves closer to the notes.
fn note_spacing(
    ts: &mut Typesetter<'_>,
    wish: GrobId,
    right: GrobId,
    measure: Measure,
) -> Option<f64> {
    let left = ts.column(wish);
    let mut heads = Interval::EMPTY;
    for item in ts.array(wish, "left-items") {
        if ts.grobs().has_interface(item, "rhythmic-head-interface") {
            heads = heads.union(reach(ts, item, left, Axis::X));
        }
    }
    let playing = moment(ts, left, "shortest-playing-duration")?.min(measure.length);
    let playing = whole_notes(playing);
    let share = whole_notes(between(ts, left, right).min(measure.length)) / playing;
    let mut space = heads.end + room(ts, left, playing) * share - increment(ts, left);
    let correction = ts.number(wish, "stem-spacing-correction").unwrap_or(0.0);
    let stem_before = stem(ts, left).filter(|stem| !stem.has_flag);
    let (stem, next) = (stem_before, stem(ts, right));
    if let Some(bar) = bar(ts, right) {
        space -= reach(ts, bar, right, Axis::X).start;
        if let Some(stem) = stem {
            let shared = stem.y.overlap(bar::solid_height(ts, bar)).length();
            space += stem.direction * correction * shared / (2.0 * STEM);
        }
    } else if let (Some(stem), Some(next)) = (stem, next) {
        let rise = next.position - stem.position;
        if stem.direction != next.direction {
            let shared = stem.y.overlap(next.y).length();
            space += stem.direction * correction * shared / STEM;
        } else if rise.abs() > 1.0 && signs(ts, right).is_empty() {
            let correction = ts.number(wish, "same-direction-correction").unwrap_or(0.0);
            space += correction * rise.signum();
        }
    } else if ts.grobs().is_non_musical(right) {
        let width = ts.extent(right, Axis::X);
        if !width.is_empty() {
            let mut items = ts.array(left, "elements");
            items.retain(|&item| !ts.grobs().has_interface(item, "dots-interface"));
            // Halfway between its usual place and touching the notes, or further along if all
            // of it still fits in the room for the note.
            let halfway = (space + gap_after(ts, &items, right)) / 2.0;
            space = halfway.max(space - width.end);
        }
    }
    Some(space)
}

/// The distance the StaffSpacing `wish` asks for from its own column to `right`.
///
/// It comes from the `space-alist` of the rightmost item in the column. The result is `None`
/// if no item has one or if it has no entry for a note.
///
/// A measure filled by its first notes gets `full-measure-extra-space`. A down stem after a
/// bar line gets a little more room too. Neither applies at the start of the line.
fn staff_spacing(
    ts: &mut Typesetter<'_>,
    wish: GrobId,
    right: GrobId,
    measure: Measure,
) -> Option<f64> {
    let left = ts.column(wish);
    let mut last: Option<(GrobId, Interval)> = None;
    for item in ts.array(left, "elements") {
        if ts.grobs().get(item, Symbol::new("space-alist")).is_some() {
            let reach = reach(ts, item, left, Axis::X);
            if !reach.is_empty() && last.is_none_or(|(_, last)| reach.end >= last.end) {
                last = Some((item, reach));
            }
        }
    }
    let (item, reach) = last?;
    let first = break_align::next_start(ts, item, reach, Symbol::new("first-note"));
    if ts.place(left) == 2 {
        return first;
    }
    let mut space = break_align::next_start(ts, item, reach, Symbol::new("next-note")).or(first)?;
    if measure.start == Some(left) && measure.is_full {
        space += ts.number(left, "full-measure-extra-space").unwrap_or(0.0);
    }
    if bar(ts, left) == Some(item)
        && let Some(stem) = stem(ts, right)
        && stem.direction < 0.0
    {
        let correction = ts.number(wish, "stem-spacing-correction").unwrap_or(0.0);
        let shared = stem.y.overlap(bar::solid_height(ts, item)).length();
        space += correction * shared / (2.0 * STEM);
    }
    Some(space)
}

/// How much room `time` gets in staff spaces. `time` is in whole notes.
///
/// The common shortest duration gets `shortest-duration-space` increments, and each doubling
/// adds one more. A shorter time loses room in proportion.
///
/// `column` can be any column. It's only used to find the SpacingSpanner.
fn room(ts: &mut Typesetter<'_>, column: GrobId, time: f64) -> f64 {
    let ratio = time / shortest(ts, column);
    let more = if ratio < 1.0 { ratio - 1.0 } else { ratio.log2() };
    let spanner = spanner(ts, column);
    let space = ts.number(spanner, "shortest-duration-space").unwrap_or(2.0);
    (space + more) * increment(ts, column)
}

/// The common shortest duration in whole notes.
fn shortest(ts: &mut Typesetter<'_>, column: GrobId) -> f64 {
    let spanner = spanner(ts, column);
    moment(ts, spanner, "common-shortest-duration").map_or(0.125, whole_notes)
}

/// The SpacingSpanner's `spacing-increment` in staff spaces.
fn increment(ts: &mut Typesetter<'_>, column: GrobId) -> f64 {
    let spanner = spanner(ts, column);
    ts.number(spanner, "spacing-increment").unwrap_or(1.2)
}

/// The SpacingSpanner that `column` belongs to.
fn spanner(ts: &mut Typesetter<'_>, column: GrobId) -> GrobId {
    ts.object(column, "spacing").expect("a column has a SpacingSpanner")
}

/// The time from one column to another.
fn between(ts: &mut Typesetter<'_>, left: GrobId, right: GrobId) -> Moment {
    let [left, right] = [left, right].map(|column| {
        moment(ts, column, "when").expect("a column has a time")
    });
    right - left
}

/// The extent of `grob` on `axis` counted from `from`.
fn reach(ts: &mut Typesetter<'_>, grob: GrobId, from: GrobId, axis: Axis) -> Interval {
    let at = ts.coordinate(grob, from, axis);
    ts.extent(grob, axis).shifted(at)
}

/// What the spacing needs to know about a stem.
struct Stem {
    /// 1 for up and -1 for down.
    direction: f64,
    /// The staff position of its lowest head.
    position: f64,
    /// Its extent on the Y axis.
    y: Interval,
    has_flag: bool,
}

/// The first stem that shows in `column`. A whole note's doesn't.
fn stem(ts: &mut Typesetter<'_>, column: GrobId) -> Option<Stem> {
    for item in ts.array(column, "elements") {
        if ts.grobs().has_interface(item, "stem-interface") {
            let y = ts.extent(item, Axis::Y);
            if !y.is_empty() {
                let position = stem::heads(ts, item).first()?.0;
                let direction = stem::direction(ts, item);
                let has_flag = ts.object(item, "flag").is_some();
                return Some(Stem { direction, position, y, has_flag });
            }
        }
    }
    None
}

/// The first bar line in `column` with an extent on the X axis. A dead one has none.
pub(super) fn bar(ts: &mut Typesetter<'_>, column: GrobId) -> Option<GrobId> {
    ts.array(column, "elements").into_iter().find(|&item| {
        ts.grobs().has_interface(item, "bar-line-interface")
            && !ts.extent(item, Axis::X).is_empty()
    })
}

/// How far apart `left` and `right` have to be for the items in them not to overlap.
fn gap(ts: &mut Typesetter<'_>, left: GrobId, right: GrobId) -> f64 {
    let items = ts.array(left, "elements");
    gap_after(ts, &items, right)
}

/// How far `right` has to be from the column that holds `items` for them not to overlap.
///
/// Only boxes that share some height count. The result is 0 if nothing is in the way.
fn gap_after(ts: &mut Typesetter<'_>, items: &[GrobId], right: GrobId) -> f64 {
    let mut next = ts.array(right, "elements");
    next.extend(signs(ts, right));
    let mut gap = 0.0;
    for &item in items {
        for &next in &next {
            if let Some([x, y]) = bounds(ts, item, next)
                && let Some([next_x, next_y]) = bounds(ts, next, item)
                && !y.overlap(next_y).is_empty()
            {
                gap = f64::max(gap, x.end - next_x.start);
            }
        }
    }
    gap
}

/// The accidentals in `column`.
fn signs(ts: &mut Typesetter<'_>, column: GrobId) -> Vec<GrobId> {
    let placements = ts.array(column, "conditional-elements");
    placements.into_iter().flat_map(|placement| ts.array(placement, "accidental-grobs")).collect()
}

/// The box that `item` keeps `other` out of, or `None` if it's dead or has no stencil.
///
/// X is counted from the item's column and includes its `extra-spacing-width`. Y is from
/// [`height`].
fn bounds(ts: &mut Typesetter<'_>, item: GrobId, other: GrobId) -> Option<[Interval; 2]> {
    if ts.grobs().is_dead(item) || ts.stencil(item).is_none() {
        return None;
    }
    let width = ts.property(item, Symbol::new("extra-spacing-width"));
    let width = width.and_then(|width| width.interval()).unwrap_or(EXTRA_WIDTH);
    let column = ts.column(item);
    let x = reach(ts, item, column, Axis::X).widened(width);
    Some([x, height(ts, item, other)])
}

/// The heights where `item` keeps `other` away, counted from the System.
///
/// A musical item keeps others away at its own height and a little past it. If it has ledger
/// lines, it does so all the way to the one nearest the staff.
///
/// Most non-musical items do so at every height. The exceptions are:
/// - A bar line keeps accidentals and dots away only up to [`BAR_REACH`] past its ends.
/// - Clefs and their numbers keep others away at their own height. If one sticks out of the
///   staff at the top or bottom, it has no limit in that direction. Accidentals are only kept
///   away up to [`CLEF_REACH`] past its ends.
fn height(ts: &mut Typesetter<'_>, item: GrobId, other: GrobId) -> Interval {
    let is = |grob, interface| ts.grobs().has_interface(grob, interface);
    let is_clef = is(item, "clef-interface") || is(item, "clef-modifier-interface");
    let is_sign = is(other, "accidental-interface");
    // An accidental's or a dot's own height already goes `EXTRA_HEIGHT` past its ends.
    let past = if !ts.grobs().is_non_musical(item) {
        EXTRA_HEIGHT
    } else if is(item, "bar-line-interface") && (is_sign || is(other, "dots-interface")) {
        BAR_REACH - EXTRA_HEIGHT
    } else if is_clef && is_sign {
        CLEF_REACH - EXTRA_HEIGHT
    } else if is_clef {
        0.0
    } else {
        return Interval::new(f64::NEG_INFINITY, f64::INFINITY);
    };
    let system = ts.system;
    let mut y = reach(ts, item, system, Axis::Y).widened(Interval::new(-past, past));
    let position = ts.number(item, "staff-position").unwrap_or(0.0) / 2.0;
    if position.abs() >= LEDGER {
        let middle = ts.coordinate(item, system, Axis::Y) - position;
        let line = middle + position.signum() * LEDGER;
        y = y.union(Interval::new(line, line));
    }
    if is_clef && !is_sign && let Some(staff) = ts.object(item, "staff-symbol") {
        let at = ts.coordinate(staff, system, Axis::Y);
        let staff = staff_symbol::height(ts, staff).shifted(at);
        if y.start < staff.start {
            y.start = f64::NEG_INFINITY;
        }
        if y.end > staff.end {
            y.end = f64::INFINITY;
        }
    }
    y
}

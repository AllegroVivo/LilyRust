use super::{Interval, Typesetter, bar, break_align, staff_symbol, stem};
use crate::{Axis, GrobId, Moment, Procedure, Symbol, Value};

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
/// The length of stem that corrections are counted in.
const STEM: f64 = 3.5;
/// How far a column that draws nothing goes before the next one.
const LOOSE: f64 = 0.7;
/// How much of the spacing increment a measure of skips gets for each common shortest
/// duration in it.
const SKIPS: f64 = 0.8;

fn calc_common_shortest_duration(ts: &mut Typesetter<'_>, spanner: GrobId) -> Value {
    let mut measures = vec![Moment::INFINITY];
    for column in columns(ts) {
        if moment(ts, column, "measure-length").is_some() {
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
    let common = measures.chunk_by(|a, b| a == b).rev().max_by_key(|same| same.len());
    let common = common.map_or(Moment::INFINITY, |same| same[0]);
    let base = moment(ts, spanner, "base-shortest-duration").unwrap_or(Moment::INFINITY);
    Value::Moment(common.min(base))
}

fn columns(ts: &mut Typesetter<'_>) -> Vec<GrobId> {
    let grobs = ts.grobs();
    grobs.ids().filter(|&grob| grobs.has_interface(grob, "paper-column-interface")).collect()
}

fn moment(ts: &mut Typesetter<'_>, grob: GrobId, key: &str) -> Option<Moment> {
    match ts.property(grob, Symbol::new(key))? {
        Value::Moment(moment) => Some(moment),
        _ => None,
    }
}

fn whole_notes(length: Moment) -> f64 {
    let main = length.main();
    main.num() as f64 / main.den() as f64
}

/// The measure that the columns being placed are in.
#[derive(Copy, Clone)]
struct Measure {
    /// The column it starts at, or `None` before the first one.
    start: Option<GrobId>,
    length: Moment,
    is_full: bool,
}

/// Places the live columns along the line.
pub(super) fn place_columns(ts: &mut Typesetter<'_>) {
    let columns = columns(ts);
    let mut measure = Measure { start: None, length: Moment::INFINITY, is_full: false };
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

/// The spring from one column to the next
fn ideal(ts: &mut Typesetter<'_>, columns: &[GrobId], measure: Measure) -> f64 {
    let (left, right) = (columns[0], columns[columns.len() - 1]);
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
    let (stem, next) = (stem(ts, left), stem(ts, right));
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
        } else if rise.abs() > 1.0 {
            let correction = ts.number(wish, "same-direction-correction").unwrap_or(0.0);
            space += correction * rise.signum();
        }
    } else if ts.grobs().is_non_musical(right) {
        let width = ts.extent(right, Axis::X);
        if !width.is_empty() {
            let mut items = ts.array(left, "elements");
            items.retain(|&item| !ts.grobs().has_interface(item, "dots-interface"));
            let halfway = (space + gap_after(ts, &items, right)) / 2.0;
            space = halfway.max(space - width.end);
        }
    }
    Some(space)
}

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

/// How much room `time` gets.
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

fn increment(ts: &mut Typesetter<'_>, column: GrobId) -> f64 {
    let spanner = spanner(ts, column);
    ts.number(spanner, "spacing-increment").unwrap_or(1.2)
}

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

/// The extent of `grob` counted from `from`.
fn reach(ts: &mut Typesetter<'_>, grob: GrobId, from: GrobId, axis: Axis) -> Interval {
    let at = ts.coordinate(grob, from, axis);
    ts.extent(grob, axis).shifted(at)
}

struct Stem {
    direction: f64,
    /// The staff position of its lowest head.
    position: f64,
    y: Interval,
}

/// The first stem that shows in `column`.
fn stem(ts: &mut Typesetter<'_>, column: GrobId) -> Option<Stem> {
    for item in ts.array(column, "elements") {
        if ts.grobs().has_interface(item, "stem-interface") {
            let y = ts.extent(item, Axis::Y);
            if !y.is_empty() {
                let position = stem::heads(ts, item).first()?.0;
                return Some(Stem { direction: stem::direction(ts, item), position, y });
            }
        }
    }
    None
}

pub(super) fn bar(ts: &mut Typesetter<'_>, column: GrobId) -> Option<GrobId> {
    ts.array(column, "elements").into_iter().find(|&item| {
        ts.grobs().has_interface(item, "bar-line-interface")
            && !ts.extent(item, Axis::X).is_empty()
    })
}

fn gap(ts: &mut Typesetter<'_>, left: GrobId, right: GrobId) -> f64 {
    let items = ts.array(left, "elements");
    gap_after(ts, &items, right)
}

fn gap_after(ts: &mut Typesetter<'_>, items: &[GrobId], right: GrobId) -> f64 {
    let next = ts.array(right, "elements");
    let (left, right) = (boxes(ts, items), boxes(ts, &next));
    let mut gap = 0.0;
    for [x, y] in &left {
        for [next_x, next_y] in &right {
            if !y.overlap(*next_y).is_empty() {
                gap = f64::max(gap, x.end - next_x.start);
            }
        }
    }
    gap
}

fn boxes(ts: &mut Typesetter<'_>, items: &[GrobId]) -> Vec<[Interval; 2]> {
    let mut boxes = Vec::new();
    for &item in items {
        if ts.grobs().is_dead(item) || ts.stencil(item).is_none() {
            continue;
        }
        let width = ts.property(item, Symbol::new("extra-spacing-width"));
        let width = width.and_then(|width| width.interval()).unwrap_or(EXTRA_WIDTH);
        let column = ts.column(item);
        let x = reach(ts, item, column, Axis::X).widened(width);
        boxes.push([x, height(ts, item)]);
    }
    boxes
}

/// The heights where `item` keeps other items away.
fn height(ts: &mut Typesetter<'_>, item: GrobId) -> Interval {
    let system = ts.system();
    if !ts.grobs().is_non_musical(item) {
        let extra = Interval::new(-EXTRA_HEIGHT, EXTRA_HEIGHT);
        return reach(ts, item, system, Axis::Y).widened(extra);
    }
    let is_clef = ts.grobs().has_interface(item, "clef-interface")
        || ts.grobs.has_interface(item, "clef-modifier-interface");
    if !is_clef {
        return Interval::new(f64::NEG_INFINITY, f64::INFINITY);
    }
    let mut y = reach(ts, item, system, Axis::Y);
    if let Some(staff) = ts.object(item, "staff-symbol") {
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

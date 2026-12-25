use super::{Interval, Typesetter, bar, break_align, stem};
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

/// Places the live columns along the line.
pub(super) fn place_columns(ts: &mut Typesetter<'_>) {
    let (mut left, mut x, mut measure) = (None, 0.0, Moment::INFINITY);
    let mut loose = Vec::new();
    for column in columns(ts) {
        if is_loose(ts, column) {
            loose.push(column);
        } else if !ts.grobs().is_dead(column) {
            if let Some(left) = left {
                x += ideal(ts, left, column, measure).max(gap(ts, left, column) + PADDING);
                ts.grobs.translate(column, Axis::X, x);
            }
            for loose in loose.drain(..) {
                ts.grobs.translate(loose, Axis::X, x - LOOSE);
            }
            left = Some(column);
        }
        measure = moment(ts, column, "measure-length").unwrap_or(measure);
    }
}

fn is_loose(ts: &mut Typesetter<'_>, column: GrobId) -> bool {
    !ts.grobs().is_dead(column)
        && ts.place(column) == 1
        && ts.array(column, "elements").into_iter().all(|item| {
            ts.grobs().is_dead(item) || ts.stencil(item).is_none_or(|s| s.parts().is_empty())
        })
}

/// The spring from one column to the next
fn ideal(ts: &mut Typesetter<'_>, left: GrobId, right: GrobId, measure: Moment) -> f64 {
    let mut asked = Vec::new();
    for wish in ts.array(left, "spacing-wishes") {
        if ts.array(wish, "right-items").iter().any(|&item| ts.column(item) == right) {
            asked.extend(if ts.grobs().has_interface(wish, "note-spacing-interface") {
                note_spacing(ts, wish, right, measure)
            } else {
                staff_spacing(ts, wish, right)
            });
        }
    }
    if asked.is_empty() {
        let time = between(ts, left, right);
        gap(ts, left, right) + room(ts, left, time)
    } else {
        asked.iter().sum::<f64>() / asked.len() as f64
    }
}

fn note_spacing(
    ts: &mut Typesetter<'_>,
    wish: GrobId,
    right: GrobId,
    measure: Moment,
) -> Option<f64> {
    let left = ts.column(wish);
    let mut heads = Interval::EMPTY;
    for item in ts.array(wish, "left-items") {
        if ts.grobs().has_interface(item, "rhythmic-head-interface") {
            heads = heads.union(reach(ts, item, left, Axis::X));
        }
    }
    let playing = whole_notes(moment(ts, left, "shortest-playing-duration")?.min(measure));
    let share = between(ts, left, right) / playing;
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
        let starts = boxes(ts, right).into_iter().map(|[x, _]| x.start);
        if let Some(start) = starts.min_by(f64::total_cmp) {
            let halfway = (space + heads.end + EXTRA_WIDTH.end - start) / 2.0;
            space = halfway.max(space - ts.extent(right, Axis::X).end);
        }
    }
    Some(space)
}

fn staff_spacing(ts: &mut Typesetter<'_>, wish: GrobId, right: GrobId) -> Option<f64> {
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
    if let Some(measure) = moment(ts, left, "measure-length")
        && moment(ts, right, "shortest-playing-duration")? >= measure
    {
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
    let spanner = spanner(ts, column);
    let shortest = moment(ts, spanner, "common-shortest-duration").map_or(0.125, whole_notes);
    let ratio = time / shortest;
    let more = if ratio < 1.0 { ratio - 1.0 } else { ratio.log2() };
    let space = ts.number(spanner, "shortest-duration-space").unwrap_or(2.0);
    (space + more) * increment(ts, column)
}

fn increment(ts: &mut Typesetter<'_>, column: GrobId) -> f64 {
    let spanner = spanner(ts, column);
    ts.number(spanner, "spacing-increment").unwrap_or(1.2)
}

fn spanner(ts: &mut Typesetter<'_>, column: GrobId) -> GrobId {
    ts.object(column, "spacing").expect("a column has a SpacingSpanner")
}

/// The time from one column to another.
fn between(ts: &mut Typesetter<'_>, left: GrobId, right: GrobId) -> f64 {
    let [left, right] = [left, right].map(|column| {
        moment(ts, column, "when").expect("a column has a time")
    });
    whole_notes(right - left)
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
    let (left, right) = (boxes(ts, left), boxes(ts, right));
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

fn boxes(ts: &mut Typesetter<'_>, column: GrobId) -> Vec<[Interval; 2]> {
    let system = ts.system();
    let mut boxes = Vec::new();
    for item in ts.array(column, "elements") {
        if ts.grobs().is_dead(item) || ts.stencil(item).is_none() {
            continue;
        }
        let width = ts.property(item, Symbol::new("extra-spacing-width"));
        let width = width.and_then(|width| width.interval()).unwrap_or(EXTRA_WIDTH);
        let x = reach(ts, item, column, Axis::X).widened(width);
        let y = if ts.grobs().is_non_musical(item) {
            Interval::new(f64::NEG_INFINITY, f64::INFINITY)
        } else {
            let height = Interval::new(-EXTRA_HEIGHT, EXTRA_HEIGHT);
            reach(ts, item, system, Axis::Y).widened(height)
        };
        boxes.push([x, y]);
    }
    boxes
}
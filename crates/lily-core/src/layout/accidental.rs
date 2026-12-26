//! Draws accidentals and places them to the left of the notes.
//!
//! The engraver in `translate/accidental.rs` decides which notes get one. An
//! AccidentalPlacement holds all of a staff's accidentals at one moment, so they can be
//! stacked. Their boxes decide how close they go. LilyPond follows the outlines of the
//! glyphs, which can put them a little closer.
//!
//! See D41 in `docs/decisions.md`.

use std::collections::VecDeque;
use super::{Interval, Stencil, Typesetter, key};
use crate::{Axis, GrobId, Procedure, Symbol, Value};

/// Draws an Accidental or an AccidentalCautionary.
pub(crate) static PRINT: Procedure = Procedure::grob("ly:accidental-interface::print", print);
/// Places the accidentals when the placement's `positioning-done` is read.
pub(crate) static CALC_POSITIONING_DONE: Procedure =
    Procedure::grob("ly:accidental-placement::calc-positioning-done", calc_positioning_done);

/// How far apart accidentals are kept. The heads are `right-padding` farther away than that.
const PADDING: f64 = 0.2;
/// The room between a natural and the sign it goes in front of.
const NATURAL_PADDING: f64 = 0.1;

/// The sign for the note's alteration with its origin where the glyph has it.
///
/// `restore-first` puts a natural in front of it. `parenthesized` puts parentheses around it
/// all. Nothing is drawn if there's no glyph.
fn print(ts: &mut Typesetter<'_>, sign: GrobId) -> Value {
    let pitch = ts.grobs().event(sign).and_then(|event| event.pitch());
    let Some(name) = pitch.and_then(|pitch| key::glyph(pitch.alteration())) else {
        return Value::Bool(false);
    };
    let [is_restored, is_parenthesized] = ["restore-first", "parenthesized"]
        .map(|key| ts.property(sign, Symbol::new(key)) == Some(Value::Bool(true)));
    let mut stencil = ts.glyph(name);
    if is_restored {
        stencil = before(ts.glyph("accidentals.natural"), stencil, NATURAL_PADDING);
    }
    if is_parenthesized {
        stencil = before(ts.glyph("accidentals.leftparen"), stencil, 0.0);
        let right = ts.glyph("accidentals.rightparen");
        let x = stencil.extent(Axis::X).end - right.extent(Axis::X).start;
        stencil = stencil.combined(right.translated(Axis::X, x));
    }
    stencil.into()
}

/// `stencil` with `left` added `padding` to the left of it.
fn before(left: Stencil, stencil: Stencil, padding: f64) -> Stencil {
    let x = stencil.extent(Axis::X).start - padding - left.extent(Axis::X).end;
    left.translated(Axis::X, x).combined(stencil)
}

/// Moves each accidental to the left of the heads by translating it.
///
/// The highest is placed first and then the lowest, the second highest, the second lowest and
/// so on. Each goes as far to the right as it can without coming too close to a head or to
/// one that's already placed. If two notes on the same step have the same sign, both are drawn
/// in the same place.
///
/// The result is always true, since `positioning-done` only has to be read for its effect.
fn calc_positioning_done(ts: &mut Typesetter<'_>, placement: GrobId) -> Value {
    let column = ts.column(placement);
    let padding = PADDING + ts.number(placement, "right-padding").unwrap_or(0.0);
    let (mut signs, mut right) = (Vec::new(), f64::INFINITY);
    for sign in ts.array(placement, "accidental-grobs") {
        let head = ts.grobs().parent(sign, Axis::Y).expect("an accidental hangs from its head");
        let at = ts.coordinate(head, column, Axis::X);
        right = right.min(at + ts.extent(head, Axis::X).start - padding);
        signs.push((sign, ts.number(head, "staff-position").unwrap_or(0.0) / 2.0));
    }
    signs.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (mut signs, mut from_top) = (VecDeque::from(signs), true);
    let mut placed: Vec<([Interval; 2], f64)> = Vec::new();
    while let Some((sign, y)) = if from_top { signs.pop_front() } else { signs.pop_back() } {
        from_top = !from_top;
        let own = [ts.extent(sign, Axis::X), ts.extent(sign, Axis::Y).shifted(y)];
        let twin = placed.iter().find(|(other, _)| *other == own).map(|&(_, by)| by);
        let by = twin.unwrap_or_else(|| {
            let beside = placed.iter().filter(|(other, _)| own[1].overlap(other[1]).length() > 0.0);
            let end = beside.map(|(other, by)| other[0].start + by - PADDING).fold(right, f64::min);
            end - own[0].end
        });
        ts.grobs.translate(sign, Axis::X, by);
        placed.push((own, by));
    }
    Value::Bool(true)
}

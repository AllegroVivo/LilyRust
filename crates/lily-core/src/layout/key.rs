use super::{Stencil, Typesetter};
use crate::key::{self, Sign};
use crate::{Axis, GrobId, Grobs, Procedure, Rational, Symbol, Value};

pub(crate) static PRINT: Procedure = 
    Procedure::grob("ly:key-signature-interface::print", print);

const TOP_FLAT: [i64; 7] = [2, 3, 4, 2, 1, 2, 1];
const TOP_SHARP: [i64; 7] = [4, 5, 4, 2, 3, 2, 3];

fn print(ts: &mut Typesetter<'_>, item: GrobId) -> Value {
    let alist = ts.property(item, Symbol::new("alteration-alist"));
    let middle_c = ts.number(item, "c0-position").unwrap_or(0.0) as i64;
    let cancels = ts.grobs().has_interface(item, "key-cancellation-interface");
    let mut row :Option<(Stencil, i64)> = None;
    for sign in key::signs(alist.as_ref()).into_iter().rev() {
        let Some(name) = glyph(if cancels { Rational::ZERO } else { sign.1 }) else {
            continue;
        };
        let position = position(sign, middle_c);
        let glyph = ts.glyph(name).translated(Axis::Y, position as f64 / 2.0);
        let start = glyph.extent(Axis::X).start;
        row = Some(match row {
            None => (glyph.translated(Axis::X, -start), position),
            Some((row, last)) => {
                let room = if cancels { room(position - last) } else { 0.0 };
                let x = row.extent(Axis::X).end + room;
                (row.combined(glyph.translated(Axis::X, x - start)), position)
            },
        });
    }
    row.map_or(Value::Bool(false), |(row, _)| row.into())
}

/// Whether there's a glyph for each sign.
pub(super) fn is_drawn(grobs: &Grobs, item: GrobId) -> bool {
    let signs = key::signs(grobs.get(item, Symbol::new("alteration-alist")));
    signs.into_iter().all(|(_, alteration)| glyph(alteration).is_some())
}

/// The glyph for an alteration, or `None` past a double sharp or flat.
fn glyph(alteration: Rational) -> Option<&'static str> {
    Some(match (alteration.num(), alteration.den()) {
        (-1, 1) => "accidentals.flatflat",
        (-3, 4) => "accidentals.mirroredflat.flat",
        (-1, 2) => "accidentals.flat",
        (-1, 4) => "accidentals.mirroredflat",
        (0, 1) => "accidentals.natural",
        (1, 4) => "accidentals.sharp.slashslash.stem",
        (1, 2) => "accidentals.sharp",
        (3, 4) => "accidentals.sharp.slashslash.stemstemstem",
        (1, 1) => "accidentals.doublesharp",
        _ => return None,
    })
}

/// The staff position of a sign, in the octave below the highest one for the clef.
fn position((step, alteration): Sign, middle_c: i64) -> i64 {
    let tops = if alteration < Rational::ZERO { TOP_FLAT } else { TOP_SHARP };
    let top = tops[middle_c.rem_euclid(7) as usize];
    top - (top - middle_c - step).rem_euclid(7)
}

/// The room between two naturals, the second `rise` staff positions above the first. A
/// natural's stems go up on the left and down on the right, so when the second is high
/// enough they pass each other.
fn room(rise: i64) -> f64 {
    match rise {
        4.. => 0.0,
        3 | ..=-6 => 0.15,
        _ => 0.3,
    }
}

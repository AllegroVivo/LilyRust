//! The steps of a key and how far each one is raised or lowered.
//!
//! Lowering uses this to turn a `\key` into a `KeyChangeEvent`.
//!
//! Alterations are in whole tones. A sharp is 1/2 and a flat is -1/2.

use crate::{Pitch, Rational, Value};

/// A step from 0 (C) to 6 (B) and its alteration. A natural has an alteration of 0.
pub(crate) type Sign = (i64, Rational);

/// Half steps from C up to each natural from C to B.
const HALF_STEPS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];

/// The seven steps of the key on `tonic` in order from the tonic up.
///
/// `mode` is how far the mode raises or lowers each step of the scale on C (all zeros
/// for major). The octave of `tonic` makes no difference.
///
/// G major starts with `(4, 0)` for G and ends with `(3, 1/2)` for F sharp.
pub(crate) fn steps(tonic: Pitch, mode: [Rational; 7]) -> [Sign; 7] {
    let start = usize::from(tonic.step());
    std::array::from_fn(|up| {
        // Half steps from the natural to the note in the major scale on the unaltered tonic.
        let halves = half_steps(start) + half_steps(up) - half_steps(start + up);
        let alteration = Rational::new(halves, 2) + tonic.alteration() + mode[up];
        (((start + up) % 7) as i64, alteration)
    })
}

/// Half steps from C up to the natural `step` steps above it. `step` can be over 6.
fn half_steps(step: usize) -> i64 {
    HALF_STEPS[step % 7] + 12 * (step / 7) as i64
}

/// `signs` as the alist in `pitch-alist`.
///
/// F sharp and C sharp are `((3 . 1/2) (0 . 1/2))`.
pub(crate) fn alist(signs: impl IntoIterator<Item = Sign>) -> Value {
    Value::List(signs.into_iter().map(|(step, alteration)| {
        Value::pair(Value::Exact(Rational::from(step)), Value::Exact(alteration))
    }).collect())
}

pub(crate) fn signs(alist: Option<&Value>) -> Vec<Sign> {
    let Some(Value::List(entries)) = alist else {
        return Vec::new();
    };
    entries.iter().filter_map(|entry| match entry {
        Value::Pair(pair) => match **pair {
            (Value::Exact(step), Value::Exact(alteration)) => Some((step.num(), alteration)),
            _ => None,
        },
        _ => None,
    }).collect()
}

pub(crate) fn alteration(signs: &[Sign], step: i64) -> Rational {
    signs.iter().find(|sign| sign.0 == step).map_or(Rational::ZERO, |sign| sign.1)
}

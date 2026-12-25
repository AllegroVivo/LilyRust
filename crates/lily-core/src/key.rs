use crate::{Pitch, Rational, Value};

/// (step from 0 to 6 (C to B), how far it's raised or lowered)
pub(crate) type Sign = (i64, Rational);

const HALF_STEPS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];

/// Each step of the key on `tonic`, from the tonic up. `mode` is how far the mode raises or
/// lowers each step of the scale on C.
pub(crate) fn steps(tonic: Pitch, mode: [Rational; 7]) -> [Sign; 7] {
    let start = usize::from(tonic.step());
    std::array::from_fn(|up| {
        let halves = half_steps(start) + half_steps(up) - half_steps(start + up);
        let alteration = Rational::new(halves, 2) + tonic.alteration() + mode[up];
        (((start + up) % 7) as i64, alteration)
    })
}

/// Half steps from C to the `step`th step above it.
fn half_steps(step: usize) -> i64 {
    HALF_STEPS[step % 7] + 12 * (step / 7) as i64
}

/// `signs` as LilyPond keeps them, `((3 . 1/2) (0 . 1/2))`.
pub(crate) fn alist(signs: impl IntoIterator<Item = Sign>) -> Value {
    Value::List(signs.into_iter().map(|(step, alteration)| {
        Value::pair(Value::Exact(Rational::from(step)), Value::Exact(alteration))
    }).collect())
}

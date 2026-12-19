use crate::Rational;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Pitch {
    octave: i32,  // octave 0 starts at c' and goes up
    step: u8,  // run from 0 (C) to 6 (B)
    alteration: Rational,  // in whole tones, e.g. sharp is 1/2
}

impl Pitch {
    /// Panics if `step` is over 6.
    pub fn new(octave: i32, step: u8, alteration: Rational) -> Pitch {
        assert!(step <= 6, "a step runs from 0 (C) to 6 (B)");
        Pitch { octave, step, alteration }
    }

    pub fn octave(self) -> i32 {
        self.octave
    }

    pub fn step(self) -> u8 {
        self.step
    }

    pub fn alteration(self) -> Rational {
        self.alteration
    }

    /// Staff steps up from c': c' is 0, the B below it -1, and c'' 7.
    pub fn steps(self) -> i32 {
        self.octave * 7 + i32::from(self.step)
    }
}

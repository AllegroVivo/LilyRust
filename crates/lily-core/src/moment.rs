use std::ops::{Add, Sub};

use crate::Rational;

/// A point in time or a length, in whole notes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment {
    main: Rational
}

impl Moment {
    pub const ZERO: Moment = Moment { main: Rational::ZERO };

    pub fn new(main: Rational) -> Moment {
        Moment { main }
    }

    pub fn main(self) -> Rational {
        self.main
    }

    pub fn checked_add(self, rhs: Moment) -> Option<Moment> {
        Some(Moment::new(self.main.checked_add(rhs.main)?))
    }
}

impl Add for Moment {
    type Output = Moment;

    fn add(self, rhs: Moment) -> Moment {
        Moment::new(self.main + rhs.main)
    }
}

impl Sub for Moment {
    type Output = Moment;

    fn sub(self, rhs: Moment) -> Moment {
        Moment::new(self.main - rhs.main)
    }
}

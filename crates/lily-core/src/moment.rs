use std::ops::{Add, Sub};

use crate::Rational;

/// A point in time or a length, in whole notes, or infinity. Arithmetic is
/// for finite moments only.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment {
    main: Main,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Main {
    Finite(Rational),
    /// Infinity must come after every finite value for ordering.
    Infinite,
}

impl Moment {
    pub const ZERO: Moment = Moment { main: Main::Finite(Rational::ZERO) };
    pub const INFINITY: Moment = Moment { main: Main::Infinite };

    pub fn new(main: Rational) -> Moment {
        Moment { main: Main::Finite(main) }
    }

    pub fn main(self) -> Rational {
        match self.main {
            Main::Finite(main) => main,
            Main::Infinite => panic!("an infinite moment has no main part"),
        }
    }

    pub fn checked_add(self, rhs: Moment) -> Option<Moment> {
        Some(Moment::new(self.main().checked_add(rhs.main())?))
    }
}

impl Add for Moment {
    type Output = Moment;

    fn add(self, rhs: Moment) -> Moment {
        Moment::new(self.main() + rhs.main())
    }
}

impl Sub for Moment {
    type Output = Moment;

    fn sub(self, rhs: Moment) -> Moment {
        Moment::new(self.main() - rhs.main())
    }
}

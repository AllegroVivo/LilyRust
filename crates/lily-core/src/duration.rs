use crate::{Moment, Rational};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Duration {
    log: i8,
    dots: u32,
    factor: Rational,
    length: Moment
}

impl Duration {
    /// `log` is 0 for a whole note, 2 for a quarter and -1 for a breve, etc... .
    /// `factor` is what multipliers such as `*3/2` multiply out to. `None` if the
    /// length doesn't fit in a `Rational`.
    pub fn new(log: i8, dots: u32, factor: Rational) -> Option<Duration> {
        // 2^-log × (2 - 2^-dots) × factor
        let dotted = Rational::from(2).checked_sub(power_of_two(-i64::from(dots))?)?;
        let length = power_of_two(-i64::from(log))?.checked_mul(dotted)?.checked_mul(factor)?;
        Some(Duration { log, dots, factor, length: Moment::new(length) })
    }

    pub fn log(self) -> i8 {
        self.log
    }

    pub fn dots(self) -> u32 {
        self.dots
    }

    pub fn factor(self) -> Rational {
        self.factor
    }

    /// Measured in whole notes. e.g. dotted-quarter = `3/8`.
    pub fn length(self) -> Moment {
        self.length
    }
}

fn power_of_two(exp: i64) -> Option<Rational> {
    let power = 2_i64.checked_pow(u32::try_from(exp.unsigned_abs()).ok()?)?;
    Some(if exp < 0 { Rational::new(1, power) } else { Rational::from(power) })
}

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

/// An exact fraction in lowest terms, with a positive denominator.
///
/// Operators panic if a result doesn't fit in i64. The `checked_` methods return `None`
/// instead, for arithmetic on numbers from the input.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub struct Rational {
    num: i64,
    den: i64
}

const OVERFLOW: &str = "rational overflow";

impl Rational {
    pub const ZERO: Rational = Rational { num: 0, den: 1 };
    pub const ONE: Rational = Rational { num: 1, den: 1 };

    /// `num/den` in lowest terms. Panics if `den` is 0, or if the result doesn't fit.
    pub fn new(num: i64, den: i64) -> Rational {
        assert_ne!(den, 0, "a rational needs a non-zero denominator");
        reduced(i128::from(num), i128::from(den)).expect(OVERFLOW)
    }

    pub fn num(self) -> i64 {
        self.num
    }

    pub fn den(self) -> i64 {
        self.den
    }

    pub fn checked_add(self, rhs: Rational) -> Option<Rational> {
        let ((a, b), (c, d)) = (self.wide(), rhs.wide());
        reduced(a * d + c * b, b * d)
    }

    pub fn checked_sub(self, rhs: Rational) -> Option<Rational> {
        let ((a, b), (c, d)) = (self.wide(), rhs.wide());
        reduced(a * d - c * b, b * d)
    }

    pub fn checked_mul(self, rhs: Rational) -> Option<Rational> {
        let ((a, b), (c, d)) = (self.wide(), rhs.wide());
        reduced(a * c, b * d)
    }

    pub fn checked_div(self, rhs: Rational) -> Option<Rational> {
        let ((a, b), (c, d)) = (self.wide(), rhs.wide());
        if c == 0 {
            return None;
        }
        reduced(a * d, b * c)
    }

    /// The numerator and denominator as i128.
    fn wide(self) -> (i128, i128) {
        (i128::from(self.num), i128::from(self.den))
    }
}

/// `num/den` in lowest terms with a positive denominator, or `None` if that doesn't fit
/// in an i64.
fn reduced(num: i128, den: i128) -> Option<Rational> {
    let divisor = gcd(num.unsigned_abs(), den.unsigned_abs()) as i128 * den.signum();
    let num = i64::try_from(num / divisor).ok()?;
    let den = i64::try_from(den / divisor).ok()?;
    Some(Rational { num, den })
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl From<i64> for Rational {
    fn from(n: i64) -> Rational {
        Rational { num: n, den: 1 }
    }
}

impl Add for Rational {
    type Output = Rational;

    fn add(self, rhs: Rational) -> Rational {
        self.checked_add(rhs).expect(OVERFLOW)
    }
}

impl Sub for Rational {
    type Output = Rational;

    fn sub(self, rhs: Rational) -> Rational {
        self.checked_sub(rhs).expect(OVERFLOW)
    }
}

impl Mul for Rational {
    type Output = Rational;

    fn mul(self, rhs: Rational) -> Rational {
        self.checked_mul(rhs).expect(OVERFLOW)
    }
}

impl Div for Rational {
    type Output = Rational;

    fn div(self, rhs: Rational) -> Rational {
        assert_ne!(rhs.num, 0, "division by zero");
        self.checked_div(rhs).expect(OVERFLOW)
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Rational) -> Ordering {
        // Denominators are positive, so cross-multiplying keeps the order.
        let ((a, b), (c, d)) = (self.wide(), other.wide());
        (a * d).cmp(&(c * b))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `3/4`, or `2` for a whole number.
impl fmt::Debug for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

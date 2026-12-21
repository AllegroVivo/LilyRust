//! Tests for the numeric core (D4, D20). Values marked "LilyPond" come from probing
//! LilyPond 2.24.4.

use std::collections::HashSet;

use lily_core::{Duration, Moment, Pitch, Rational};

fn r(num: i64, den: i64) -> Rational {
    Rational::new(num, den)
}

// Rational

#[test]
fn rationals_are_kept_in_lowest_terms() {
    assert_eq!((r(2, 4).num(), r(2, 4).den()), (1, 2));
    assert_eq!((r(3, -6).num(), r(3, -6).den()), (-1, 2));
    assert_eq!((r(-3, -6).num(), r(-3, -6).den()), (1, 2));
    assert_eq!((r(0, -5).num(), r(0, -5).den()), (0, 1));
    assert_eq!(r(0, 7), Rational::ZERO);
    assert_eq!(r(7, 7), Rational::ONE);
    assert_eq!(Rational::from(-3), r(6, -2));
    assert_eq!(r(i64::MIN, 2), r(i64::MIN / 2, 1));
}

#[test]
fn equal_values_hash_alike() {
    let set: HashSet<_> = [r(1, 2), r(2, 4), r(-3, -6)].into_iter().collect();
    assert_eq!(set.len(), 1);
}

#[test]
#[should_panic(expected = "non-zero denominator")]
fn a_zero_denominator_panics() {
    r(1, 0);
}

#[test]
#[should_panic(expected = "rational overflow")]
fn a_value_that_does_not_fit_panics() {
    r(i64::MIN, -1);
}

#[test]
fn arithmetic() {
    assert_eq!(r(1, 2) + r(1, 3), r(5, 6));
    assert_eq!(r(1, 2) - r(1, 3), r(1, 6));
    assert_eq!(r(1, 3) - r(1, 2), r(-1, 6));
    assert_eq!(r(2, 3) * r(3, 4), r(1, 2));
    assert_eq!(r(-2, 3) * r(3, -4), r(1, 2));
    assert_eq!(r(1, 2) / r(1, 4), Rational::from(2));
    assert_eq!(r(1, 2) / r(-1, 4), Rational::from(-2));
    assert_eq!(r(3, 8) + r(5, 8), Rational::ONE);
}

#[test]
fn intermediate_products_may_be_wider_than_i64() {
    // The cross products overflow i64, but the reduced results fit.
    assert_eq!(r(i64::MAX, 2) * r(2, i64::MAX), Rational::ONE);
    assert_eq!(r(1, 1 << 62) + r(1, 1 << 62), r(1, 1 << 61));
    assert_eq!(r(i64::MAX, 3) - r(i64::MAX, 3), Rational::ZERO);
    assert_eq!(r(i64::MAX, 7) / r(i64::MAX, 7), Rational::ONE);
}

#[test]
fn checked_arithmetic_returns_none_on_overflow() {
    let max = Rational::from(i64::MAX);
    assert_eq!(max.checked_add(Rational::ONE), None);
    assert_eq!(max.checked_add(Rational::ZERO), Some(max));
    assert_eq!(Rational::from(i64::MIN).checked_sub(Rational::ONE), None);
    assert_eq!(r(1, i64::MAX).checked_mul(r(1, 2)), None);
    assert_eq!(max.checked_div(r(1, 2)), None);
    assert_eq!(Rational::ONE.checked_div(Rational::ZERO), None);
    // LilyPond aborts the whole file on `c4*4294967295*4294967295`, reporting
    // 18446744065119617025 out of range.
    let big = Rational::from(4294967295);
    assert_eq!(big.checked_mul(big), None);
}

#[test]
#[should_panic(expected = "rational overflow")]
fn operators_panic_on_overflow() {
    let _ = Rational::from(i64::MAX) + Rational::ONE;
}

#[test]
#[should_panic(expected = "division by zero")]
fn dividing_by_zero_panics() {
    let _ = Rational::ONE / Rational::ZERO;
}

#[test]
fn ordering() {
    let mut values = vec![r(1, 2), Rational::ONE, r(-1, 2), r(1, 3), Rational::ZERO, r(2, 4)];
    values.sort();
    assert_eq!(values, [r(-1, 2), Rational::ZERO, r(1, 3), r(1, 2), r(1, 2), Rational::ONE]);
    // Close enough that the cross products need more than i64.
    assert!(r(i64::MAX - 1, i64::MAX) < Rational::ONE);
    assert!(r(i64::MIN, i64::MAX) < Rational::from(-1));
}

#[test]
fn debug_shows_the_fraction() {
    assert_eq!(format!("{:?}", r(3, 4)), "3/4");
    assert_eq!(format!("{:?}", r(-1, 2)), "-1/2");
    assert_eq!(format!("{:?}", Rational::from(2)), "2");
    assert_eq!(format!("{:?}", Rational::ZERO), "0");
}

// Moment

#[test]
fn moments_add_subtract_and_order() {
    let half = Moment::new(r(1, 2));
    let quarter = Moment::new(r(1, 4));
    assert_eq!(half + quarter, Moment::new(r(3, 4)));
    assert_eq!(quarter - half, Moment::new(r(-1, 4)));
    assert_eq!((half + quarter).main(), r(3, 4));
    assert!(Moment::ZERO < quarter && quarter < half);
    // `None` stands for "never" (D20); take the earliest of the real moments.
    let pending = [None, Some(half), Some(quarter)];
    assert_eq!(pending.into_iter().flatten().min(), Some(quarter));
}

#[test]
fn infinity_is_later_than_every_moment() {
    let latest = Moment::new(r(i64::MAX, 1));
    assert!(latest < Moment::INFINITY);
    assert_eq!([Moment::INFINITY, latest].into_iter().min(), Some(latest));
}

#[test]
#[should_panic(expected = "an infinite moment has no main part")]
fn infinity_has_no_main_part() {
    Moment::INFINITY.main();
}

// Duration

fn length(log: i8, dots: u32, factor: Rational) -> Rational {
    Duration::new(log, dots, factor).expect("fits").length().main()
}

#[test]
fn lengths() {
    let one = Rational::ONE;
    assert_eq!(length(0, 0, one), one);
    assert_eq!(length(2, 0, one), r(1, 4));
    assert_eq!(length(3, 0, one), r(1, 8));
    assert_eq!(length(31, 0, one), r(1, 1 << 31));
    assert_eq!(length(-1, 0, one), Rational::from(2));
    assert_eq!(length(-2, 0, one), Rational::from(4));
    assert_eq!(length(-3, 0, one), Rational::from(8));
}

#[test]
fn dotted_lengths() {
    let one = Rational::ONE;
    assert_eq!(length(2, 1, one), r(3, 8));
    assert_eq!(length(2, 2, one), r(7, 16));
    assert_eq!(length(1, 3, one), r(15, 16));
    assert_eq!(length(-1, 1, one), Rational::from(3));
    // LilyPond: (ly:duration-length (ly:make-duration 2 2 3/2)) is 21/32.
    assert_eq!(length(2, 2, r(3, 2)), r(21, 32));
}

#[test]
fn factors_scale_the_length() {
    assert_eq!(length(2, 0, Rational::from(6)), r(3, 2));
    assert_eq!(length(2, 0, r(3, 8)), r(3, 32));
    // `s1*0`, a common LilyPond idiom, has no length.
    assert_eq!(length(0, 0, Rational::ZERO), Rational::ZERO);
}

#[test]
fn a_duration_keeps_what_was_written() {
    let duration = Duration::new(-1, 2, r(2, 3)).unwrap();
    assert_eq!((duration.log(), duration.dots(), duration.factor()), (-1, 2, r(2, 3)));
    assert_eq!(duration.length(), Moment::new(r(7, 3)));
}

#[test]
fn a_length_that_does_not_fit_is_none() {
    let one = Rational::ONE;
    // A whole note takes 62 dots, a quarter 60; one more each is too many.
    assert!(Duration::new(0, 62, one).is_some());
    assert!(Duration::new(0, 63, one).is_none());
    assert!(Duration::new(2, 60, one).is_some());
    assert!(Duration::new(2, 61, one).is_none());
    assert!(Duration::new(2, u32::MAX, one).is_none());
    assert!(Duration::new(-3, 0, Rational::from(i64::MAX)).is_none());
    assert!(Duration::new(i8::MAX, 0, one).is_none());
    assert!(Duration::new(i8::MIN, 0, one).is_none());
}

// Pitch

#[test]
fn steps_count_from_middle_c() {
    let natural = Rational::ZERO;
    // LilyPond: (ly:pitch-steps (ly:make-pitch 0 0)) is 0 for c', and
    // (ly:pitch-steps (ly:make-pitch -1 6)) is -1 for the B below it.
    assert_eq!(Pitch::new(0, 0, natural).steps(), 0);
    assert_eq!(Pitch::new(-1, 6, natural).steps(), -1);
    assert_eq!(Pitch::new(1, 0, natural).steps(), 7);
    assert_eq!(Pitch::new(-1, 4, natural).steps(), -3);
    assert_eq!(Pitch::new(2, 5, natural).steps(), 19);
    // The alteration doesn't move a note on the staff.
    assert_eq!(Pitch::new(0, 3, r(1, 2)).steps(), Pitch::new(0, 3, r(-1, 2)).steps());
}

#[test]
fn a_pitch_keeps_its_parts() {
    let pitch = Pitch::new(-2, 6, r(-1, 2));
    assert_eq!((pitch.octave(), pitch.step(), pitch.alteration()), (-2, 6, r(-1, 2)));
}

#[test]
#[should_panic(expected = "a step runs from 0 (C) to 6 (B)")]
fn a_step_past_b_panics() {
    Pitch::new(0, 7, Rational::ZERO);
}

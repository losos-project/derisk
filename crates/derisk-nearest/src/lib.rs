//! Turns one kind of number into the nearest value of another.
//!
//! `as` changes numbers without a word: `-1_i32 as u32` is over four billion.
//! [`Nearest`] never wraps. Where a number should always fit, `try_from` says so
//! better, and where every value fits, `from` does.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use num_traits::{Bounded, NumCast, Zero};

/// Numbers that turn into the nearest number of the kind `T`.
pub trait Nearest<T> {
    /// The nearest `T`: a fraction is cut off, a number out of range becomes the
    /// end of the range, and NaN becomes 0. Round first where that matters.
    fn nearest(self) -> T;
}

impl<S, T> Nearest<T> for S
where
    S: NumCast + Zero + PartialOrd + Copy,
    T: NumCast + Zero + Bounded,
{
    #[inline]
    fn nearest(self) -> T {
        if let Some(fits) = T::from(self) {
            fits
        } else if self > S::zero() {
            T::max_value()
        } else if self < S::zero() {
            T::min_value()
        } else {
            T::zero()
        }
    }
}

//! The one number the overlay leads with: points of win rate.

use std::ops::{Add, Neg, Sub};

use super::Tone;
use crate::i18n::{Locale, Sign};

/// Points of win rate in tenths, as shown. It is rounded once, so the numbers on screen add and
/// subtract to each other exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Points(i32);

impl Points {
    /// `gain` is a share of games: `0.021` is 2.1 points. `None` for a number no backend means.
    pub fn of(gain: f64) -> Option<Self> {
        (gain.abs() <= 1.0).then(|| Self((gain * 1000.0).round() as i32))
    }

    pub(super) const fn tenths(self) -> i32 {
        self.0
    }

    pub(super) const fn from_tenths(tenths: i32) -> Self {
        Self(tenths)
    }

    /// The value on a scale, in points.
    pub fn value(self) -> f64 {
        f64::from(self.0) / 10.0
    }

    /// `+2,1`
    pub fn text(self, locale: Locale) -> String {
        locale.number(self.value(), 1, Sign::Always)
    }

    /// `2,1`, for a sentence that says itself whether it is more or less.
    pub fn size(self, locale: Locale) -> String {
        locale.number(self.value().abs(), 1, Sign::Negative)
    }

    pub fn tone(self) -> Tone {
        match self.0 {
            0 => Tone::Zero,
            1.. => Tone::Up,
            _ => Tone::Down,
        }
    }
}

impl Add for Points {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Points {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Points {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

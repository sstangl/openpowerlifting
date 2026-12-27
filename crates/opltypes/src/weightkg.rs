//! Defines fields that represent weights.

use crate::Points;

use arrayvec::ArrayString;
use serde::de::{self, Deserialize, Visitor};
use serde::ser::Serialize;

use std::fmt::{self, Write};
use std::num;
use std::ops;
use std::str::FromStr;

use crate::WeightUnits;

/// Represents numbers describing absolute weights in kilograms.
///
/// The database only tracks weights to two decimal places.
/// Instead of storing as `f32`, we can store as `i32 * 100`,
/// allowing the use of normal registers for what are effectively
/// floating-point operations, and removing all `dtoa()` calls.
///
/// ## Implementation
///
/// `WeightKg` values are stored as `i32 * 100`, allowing two decimal places.
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd, Ord, Eq)]
pub struct WeightKg(i32);
const KG32_FACTOR: i32 = 100;

/// Represents kilogram weights using 16-bits.
///
/// ## Range
///
/// The representable range of weights is from `-1638.40`kg to `1638.35`kg,
/// with values rounded up to the nearest `0.05`kg.
///
/// ## Implementation
///
/// The standard `WeightKg` tracks weights to two decimal places using a 32-bit integer.
///
/// This implementation tracks rounded values in order to halve memory requirements.
/// The increased accuracy of tracking to the nearest 0.05 versus the nearest 0.1 helps
/// with more accurate lbs -> kg -> lbs conversions, which are doubly lossy.
///
/// In general, `WeightKg16 is suitable for values that may be reported with imprecision,
/// so all weights except bodyweight and total, which must be accurate for points
/// calculations. The checker, requiring accuracy, should always use WeightKg.
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd, Ord, Eq)]
pub struct WeightKg16(i16);
const KG16_FACTOR: i32 = 20; // i32 since conversion math should be in i32-space.

/// Represents numbers describing absolute weights in pounds.
///
/// This type exists to facilitate easy conversion to `WeightKg` or `WeightAny`.
/// In general, weight values should be held in kilograms.
///
/// Conversion between kilograms and pounds is lossy due to rounding.
///
/// ## Implementation
///
/// `WeightLbs` values are stored as `i32 * 100`, allowing one decimal place.
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd, Ord, Eq)]
pub struct WeightLbs(i32);
const LBS_FACTOR: i32 = 100;

/// Represents unit-less numbers describing absolute weights (either Kg or Lbs).
///
/// Forgetting the unit is suitable for circumstances in which the value only
/// needs to be rendered to the user, for example when printing.
///
/// Because the type of the weight is forgotten, these weights
/// are incomparable with each other.
///
/// ## Implementation
///
/// `WeightAny` values are stored as `i32 * 100`, allowing two decimal places.
#[derive(Copy, Clone, Debug)]
pub struct WeightAny(i32);
const ANY_FACTOR: i32 = 100;

impl Serialize for WeightKg {
    /// Serialize with two decimal places, exactly as in the original.
    ///
    /// This is intended for use by the compiler when writing the entries.csv.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Zero serializes as the empty string.
        if self.0 == 0 {
            return serializer.serialize_str("");
        }

        // 10 characters for the non-decimal number (-536870912).
        // 3 characters for the '.' plus 2 fractional digits.
        let mut buf = ArrayString::<13>::new();

        let integer = self.0 / KG32_FACTOR;
        let fraction = self.0.abs() % KG32_FACTOR;

        write!(buf, "{integer}").expect("ArrayString overflow");
        if fraction != 0 {
            if fraction % 10 == 0 {
                // Serialize "50" as ".5".
                write!(buf, ".{}", fraction / 10).expect("ArrayString overflow");
            } else {
                // Serialize "5" as ".05".
                write!(buf, ".{fraction:0>2}").expect("ArrayString overflow");
            }
        }

        serializer.serialize_str(&buf)
    }
}

impl Serialize for WeightKg16 {
    /// Serialize with two decimal places, exactly as in the original.
    ///
    /// This is intended for use by the compiler when writing the entries.csv.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Zero serializes as the empty string.
        if self.0 == 0 {
            return serializer.serialize_str("");
        }

        // 10 characters for the non-decimal number (-536870912).
        // 3 characters for the '.' plus 2 fractional digits.
        let mut buf = ArrayString::<13>::new();

        let integer = self.0 / (KG16_FACTOR as i16);
        let fraction = self.0.abs() % (KG16_FACTOR as i16) * 5;

        write!(buf, "{integer}").expect("ArrayString overflow");
        if fraction != 0 {
            if fraction % 10 == 0 {
                // Serialize "50" as ".5".
                write!(buf, ".{}", fraction / 10).expect("ArrayString overflow");
            } else {
                // Serialize "5" as ".05".
                write!(buf, ".{fraction:0>2}").expect("ArrayString overflow");
            }
        }

        serializer.serialize_str(&buf)
    }
}

impl Serialize for WeightAny {
    /// Serialize with one decimal place, pretty-printed.
    ///
    /// This is valid since WeightAny is intended only for situations
    /// in which pretty weights should be displayed.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0 == 0 {
            return serializer.serialize_str("");
        }

        // Over-estimate of space required, just to future-proof it.
        let mut buf = ArrayString::<13>::new();
        write!(buf, "{self}").expect("ArrayString overflow");

        serializer.serialize_str(&buf)
    }
}

// Simple format conversions.
impl From<WeightKg> for f32 {
    #[inline]
    fn from(w: WeightKg) -> f32 {
        (w.0 as f32) / (KG32_FACTOR as f32)
    }
}
impl From<WeightKg> for f64 {
    #[inline]
    fn from(w: WeightKg) -> f64 {
        f64::from(w.0) / f64::from(KG32_FACTOR)
    }
}
impl From<WeightKg16> for f32 {
    #[inline]
    fn from(w: WeightKg16) -> f32 {
        (w.0 as f32) / (KG16_FACTOR as f32)
    }
}
impl From<WeightKg16> for f64 {
    #[inline]
    fn from(w: WeightKg16) -> f64 {
        f64::from(w.0) / f64::from(KG16_FACTOR)
    }
}
impl From<WeightLbs> for f32 {
    #[inline]
    fn from(w: WeightLbs) -> f32 {
        (w.0 as f32) / (LBS_FACTOR as f32)
    }
}
impl From<WeightLbs> for f64 {
    #[inline]
    fn from(w: WeightLbs) -> f64 {
        f64::from(w.0) / f64::from(LBS_FACTOR)
    }
}

// Conversions between different representations.
impl From<WeightKg16> for WeightKg {
    fn from(value: WeightKg16) -> WeightKg {
        let v: i32 = (value.0 as i32) * KG32_FACTOR / KG16_FACTOR;
        WeightKg(v)
    }
}
impl From<WeightKg> for WeightKg16 {
    fn from(value: WeightKg) -> WeightKg16 {
        let v: i32 = value.0 * KG16_FACTOR / KG32_FACTOR;
        WeightKg16(v as i16)
    }
}
impl From<WeightKg> for WeightLbs {
    fn from(value: WeightKg) -> WeightLbs {
        let f = (value.0.abs() as f32) * 2.2046225; // Max precision for f32.

        // Round to the hundredth place.
        // Half-way cases are rounded away from zero.
        let mut rounded = f.round() as i32;

        // Pounds values tend to be reported only to the nearest tenth.
        // If the fractional part is very close to another tenth, add a correction.
        if (rounded % 10) == 9 {
            rounded += 1;
        } else if (rounded % 10) == 1 {
            rounded -= 1;
        }

        if value.0.is_positive() {
            WeightLbs(rounded)
        } else {
            WeightLbs(-rounded)
        }
    }
}
impl From<WeightKg16> for WeightLbs {
    fn from(value: WeightKg16) -> WeightLbs {
        // Because of loss of precision, we will proceed operating on pounds as if
        // they are accurate only to tenths, rounding very heavily.

        // Convert the internal representation from kg-space to lbs-space (only a tenth position).
        let tenths: i32 = i32::from(value.0.abs()) * (LBS_FACTOR / 10) / KG16_FACTOR;

        // Convert that value to pounds.
        let f = (tenths as f32) * 2.2046225; // Max precision for f32.

        // Round to the tenth place.
        // Half-way cases are rounded away from zero.
        let mut rounded = f.round() as i32;

        // Pounds values tend to be reported only to the nearest tenth.
        // If the fractional part is very close to another whole integer, add a correction.
        if (rounded % 10) == 9 {
            rounded += 1;
        } else if (rounded % 10) == 1 {
            rounded -= 1;
        }

        // Convert back to the representation with hundredths, now always zero.
        let hundredths = rounded * 10;

        if value.0.is_positive() {
            WeightLbs(hundredths)
        } else {
            WeightLbs(-hundredths)
        }
    }
}
impl From<WeightLbs> for WeightKg {
    fn from(value: WeightLbs) -> Self {
        // Convert the internal representation from lbs-space to kg-space.
        let v: i32 = value.0.abs();

        let f = (v as f32) / 2.2046225; // Max precision for f32.
        let rounded = f.round() as i32; // Round to nearest hundredth.

        if value.0.is_positive() {
            WeightKg(rounded)
        } else {
            WeightKg(-rounded)
        }
    }
}
impl From<WeightLbs> for WeightKg16 {
    fn from(value: WeightLbs) -> Self {
        // Convert the internal representation from lbs-space to kg-space.
        let v: i32 = value.0.abs() * KG16_FACTOR / LBS_FACTOR;

        let f = (v as f32) / 2.2046225; // Max precision for f32.
        let rounded = f.ceil() as i16; // Round to next tenth.

        if value.0.is_positive() {
            WeightKg16(rounded)
        } else {
            WeightKg16(-rounded)
        }
    }
}

impl From<WeightKg> for WeightAny {
    #[inline]
    fn from(value: WeightKg) -> WeightAny {
        WeightAny(value.0)
    }
}
impl From<WeightKg16> for WeightAny {
    #[inline]
    fn from(value: WeightKg16) -> WeightAny {
        WeightAny(i32::from(value.0) * LBS_FACTOR / KG16_FACTOR)
    }
}
impl From<WeightLbs> for WeightAny {
    #[inline]
    fn from(value: WeightLbs) -> WeightAny {
        WeightAny(value.0)
    }
}

impl WeightKg {
    /// The highest representable value a `WeightKg` can have.
    pub const MAX: WeightKg = WeightKg(i32::MAX);
    /// The lowest (failed) representable value a `WeightKg` can have.
    pub const MIN: WeightKg = WeightKg(i32::MIN);

    #[inline]
    pub const fn from_i32(i: i32) -> WeightKg {
        WeightKg(i.saturating_mul(100))
    }

    #[inline]
    pub const fn from_f32(f: f32) -> WeightKg {
        if f.is_finite() {
            WeightKg((f * 100.0).round() as i32)
        } else {
            WeightKg(0)
        }
    }

    #[inline]
    pub const fn from_f64(f: f64) -> WeightKg {
        if f.is_finite() {
            WeightKg((f * 100.0).round() as i32)
        } else {
            WeightKg(0)
        }
    }

    /// Whether the weight is negative, representing a failed lift.
    #[inline]
    pub fn is_failed(self) -> bool {
        self < WeightKg(0)
    }

    /// Whether the weight is zero, representing a lift not taken.
    #[inline]
    pub fn is_zero(self) -> bool {
        self == WeightKg(0)
    }

    /// Whether the weight is not zero, representing a taken lift.
    #[inline]
    pub fn is_non_zero(self) -> bool {
        self != WeightKg(0)
    }

    /// Returns the weight as a `WeightKg16` with rounding.
    #[inline]
    pub fn as_kg16(self) -> WeightKg16 {
        WeightKg16::from(self)
    }

    /// Returns the weight in pounds.
    #[inline]
    pub fn as_lbs(self) -> WeightLbs {
        WeightLbs::from(self)
    }

    /// Returns the weight without units.
    #[inline]
    pub fn as_any(self) -> WeightAny {
        WeightAny::from(self)
    }

    /// Returns the weight without units, after converting to the given unit.
    pub fn as_type(self, unit: WeightUnits) -> WeightAny {
        match unit {
            WeightUnits::Kg => self.as_any(),
            WeightUnits::Lbs => self.as_lbs().as_any(),
        }
    }

    /// Calculates the absolute value of the weight.
    pub fn abs(self) -> WeightKg {
        // FIXME: This will panic with `WeightKg::MIN`.
        WeightKg(self.0.abs())
    }
}
impl WeightKg16 {
    /// The highest representable value a `WeightKg16` can have.
    pub const MAX: WeightKg16 = WeightKg16(i16::MAX);
    /// The lowest (failed) representable value a `WeightKg16` can have.
    pub const MIN: WeightKg16 = WeightKg16(i16::MIN);

    /// Returns a `WeightKg16` from an integer, such that `from_i32(10)` is `10kg`.
    #[inline]
    pub const fn from_i32(i: i32) -> WeightKg16 {
        WeightKg16(i.saturating_mul(KG16_FACTOR) as i16)
    }

    #[inline]
    pub const fn from_f32(f: f32) -> WeightKg16 {
        if f.is_finite() {
            WeightKg16((f * (KG16_FACTOR as f32)).round() as i16)
        } else {
            WeightKg16(0)
        }
    }

    #[inline]
    pub const fn from_f64(f: f64) -> WeightKg16 {
        if f.is_finite() {
            WeightKg16((f * (KG16_FACTOR as f64)).round() as i16)
        } else {
            WeightKg16(0)
        }
    }

    /// Whether the weight is negative, representing a failed lift.
    #[inline]
    pub fn is_failed(self) -> bool {
        self < WeightKg16(0)
    }

    /// Whether the weight is zero, representing a lift not taken.
    #[inline]
    pub fn is_zero(self) -> bool {
        self == WeightKg16(0)
    }

    /// Whether the weight is not zero, representing a taken lift.
    #[inline]
    pub fn is_non_zero(self) -> bool {
        self != WeightKg16(0)
    }

    /// Returns the weight as a `WeightKg`.
    #[inline]
    pub fn as_kg32(self) -> WeightKg {
        WeightKg::from(self)
    }

    /// Returns the weight in pounds.
    #[inline]
    pub fn as_lbs(self) -> WeightLbs {
        WeightLbs::from(self)
    }

    /// Returns the weight without units.
    #[inline]
    pub fn as_any(self) -> WeightAny {
        WeightAny::from(self)
    }

    /// Returns the weight without units, after converting to the given unit.
    pub fn as_type(self, unit: WeightUnits) -> WeightAny {
        match unit {
            WeightUnits::Kg => self.as_any(),
            WeightUnits::Lbs => self.as_lbs().as_any(),
        }
    }

    /// Calculates the absolute value of the weight.
    pub fn abs(self) -> WeightKg16 {
        // FIXME: This will panic with `WeightKg16::MIN`.
        WeightKg16(self.0.abs())
    }
}

impl WeightLbs {
    /// Returns a `WeightLbs` from an integer, such that `from_i32(10)` is `10lbs`.
    #[inline]
    pub const fn from_i32(i: i32) -> WeightLbs {
        WeightLbs(i.saturating_mul(LBS_FACTOR))
    }

    #[inline]
    pub const fn from_f32(f: f32) -> WeightLbs {
        if f.is_finite() {
            WeightLbs((f * (LBS_FACTOR as f32)).round() as i32)
        } else {
            WeightLbs(0)
        }
    }

    #[inline]
    pub const fn from_f64(f: f64) -> WeightLbs {
        if f.is_finite() {
            WeightLbs((f * (LBS_FACTOR as f64)).round() as i32)
        } else {
            WeightLbs(0)
        }
    }

    /// Returns the weight in kilograms.
    #[inline]
    pub fn as_kg(self) -> WeightKg {
        WeightKg::from(self)
    }

    /// Returns the weight in kilograms (16-bit).
    #[inline]
    pub fn as_kg16(self) -> WeightKg16 {
        WeightKg16::from(self)
    }

    /// Returns the weight without units.
    #[inline]
    pub fn as_any(self) -> WeightAny {
        WeightAny::from(self)
    }

    /// Report as the "common name" of the weight class.
    pub fn as_class(self) -> WeightAny {
        // Most pounds classes truncate the decimal component.
        let truncated: i32 = (self.0 / LBS_FACTOR) * LBS_FACTOR;
        match truncated {
            182_00 => WeightAny(183_00),
            _ => WeightAny(truncated),
        }
    }
}

impl fmt::Display for WeightKg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        WeightAny::from(*self).fmt(f)
    }
}
impl fmt::Display for WeightKg16 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        WeightAny::from(*self).fmt(f)
    }
}
impl fmt::Display for WeightLbs {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        WeightAny::from(*self).fmt(f)
    }
}

// Operators for WeightKg.
impl ops::Add<WeightKg> for WeightKg {
    type Output = WeightKg;

    fn add(self, rhs: WeightKg) -> WeightKg {
        WeightKg(self.0 + rhs.0)
    }
}
impl ops::AddAssign for WeightKg {
    fn add_assign(&mut self, other: WeightKg) {
        *self = *self + other
    }
}
impl ops::Sub<WeightKg> for WeightKg {
    type Output = WeightKg;

    fn sub(self, rhs: WeightKg) -> WeightKg {
        WeightKg(self.0 - rhs.0)
    }
}
impl ops::SubAssign for WeightKg {
    fn sub_assign(&mut self, other: WeightKg) {
        *self = *self - other
    }
}

// Operators for WeightKg16.
impl ops::Add<WeightKg16> for WeightKg16 {
    type Output = WeightKg16;

    fn add(self, rhs: WeightKg16) -> WeightKg16 {
        WeightKg16(self.0 + rhs.0)
    }
}
impl ops::AddAssign for WeightKg16 {
    fn add_assign(&mut self, other: WeightKg16) {
        *self = *self + other
    }
}
impl ops::Sub<WeightKg16> for WeightKg16 {
    type Output = WeightKg16;

    fn sub(self, rhs: WeightKg16) -> WeightKg16 {
        WeightKg16(self.0 - rhs.0)
    }
}
impl ops::SubAssign for WeightKg16 {
    fn sub_assign(&mut self, other: WeightKg16) {
        *self = *self - other
    }
}

impl WeightAny {
    /// Whether the weight is zero, representing a lift not taken.
    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Whether the weight is not zero, representing a taken lift.
    #[inline]
    pub fn is_non_zero(self) -> bool {
        !self.is_zero()
    }

    // FIXME -- remove code duplication with fmt() somehow.
    pub fn format_comma(self) -> String {
        // Don't display empty weights.
        if self.0 == 0 {
            String::new()
        } else {
            // Displaying a weight only shows a single decimal place.
            // Truncate the last number.
            let integer = self.0 / ANY_FACTOR;
            let decimal = (self.0.abs() % ANY_FACTOR) / 10;

            // If the decimal can be avoided, don't write it.
            if decimal != 0 {
                format!("{integer},{decimal}")
            } else {
                format!("{integer}")
            }
        }
    }

    /// Used to reinterpret the weight as points, for `PointsSystem::Total`.
    pub fn as_points(self) -> Points {
        Points::from_i32(self.0)
    }
}

impl fmt::Display for WeightAny {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Don't display empty weights.
        if self.0 == 0 {
            Ok(())
        } else {
            // Displaying a weight only shows a single decimal place.
            // Truncate the last number.
            let integer = self.0 / ANY_FACTOR;
            let decimal = (self.0.abs() % ANY_FACTOR) / 10;

            // If the decimal can be avoided, don't write it.
            if decimal != 0 {
                write!(f, "{integer}.{decimal}")
            } else {
                write!(f, "{integer}")
            }
        }
    }
}

impl FromStr for WeightKg {
    type Err = num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Ok(WeightKg(0));
        }

        // Fast path for integers.
        let Some((int_str, fractional_str)) = s.split_once('.') else {
            return Ok(WeightKg((s.parse::<i16>()? as i32).wrapping_mul(100)));
        };

        let int_parse: i32 = match int_str.parse::<i16>() {
            Ok(int) => int as i32,
            Err(err) => {
                // Unlikely.
                if int_str.is_empty() {
                    0
                } else {
                    return Err(err);
                }
            }
        };
        let sign_mask = int_parse >> 31; // 0xFFFF_FFFF if neg, 0x0000_0000 if pos.

        // Secondary fast-path for ".5" fractional values, which are very common.
        if fractional_str == "5" {
            return Ok(WeightKg(
                int_parse
                    .wrapping_mul(100)
                    .wrapping_add((50 ^ sign_mask).wrapping_sub(sign_mask)), // Match sign of int_parse.
            ));
        }

        // This will intentionally reject the empty fractional string, disallowing "123.".
        let fractional_parse = fractional_str.parse::<u64>()?;

        let fractional_rounded: u32 = match fractional_str.len() {
            // Zero is unreachable.
            1 => (fractional_parse as u32).wrapping_mul(10),
            2 => fractional_parse as u32,
            _ => {
                let power_of_ten = fractional_str.len() - 2;
                let divisor = 10_u64.pow(power_of_ten as u32);
                ((fractional_parse + (divisor / 2)) / divisor) as u32
            }
        };

        Ok(WeightKg(int_parse.wrapping_mul(100).wrapping_add(
            ((fractional_rounded as i32) ^ sign_mask).wrapping_sub(sign_mask), // Match sign of int_parse.
        )))
    }
}

impl FromStr for WeightKg16 {
    type Err = num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Ok(WeightKg16(0));
        }

        // Fast path for integers.
        let Some((int_str, fractional_str)) = s.split_once('.') else {
            return Ok(WeightKg16(
                s.parse::<i16>()?.wrapping_mul(KG16_FACTOR as i16),
            ));
        };

        let int_parse: i16 = match int_str.parse::<i16>() {
            Ok(int) => int,
            Err(err) => {
                // Unlikely.
                if int_str.is_empty() {
                    0
                } else {
                    return Err(err);
                }
            }
        };
        let sign_mask = int_parse >> 15; // 0xFFFF if neg, 0x0000 if pos.

        // Secondary fast-path for ".5" fractional values, which are very common.
        if fractional_str == "5" {
            return Ok(WeightKg16(
                int_parse
                    .wrapping_mul(KG16_FACTOR as i16)
                    .wrapping_add((10 ^ sign_mask).wrapping_sub(sign_mask)), // Match sign of int_parse.
            ));
        }

        // This will intentionally reject the empty fractional string, disallowing "123.".
        let fractional_parse = fractional_str.parse::<u64>()?;

        let fractional_rounded: u32 = match fractional_str.len() {
            // Zero is unreachable.
            1 => (fractional_parse as u32).wrapping_mul((KG16_FACTOR as u32) / 10),
            2 => (fractional_parse as u32).div_ceil(5) * 5 * (KG16_FACTOR as u32) / 100, // Round up to nearest 0.05.
            _ => {
                // Convert to 2 decimal places.
                let power_of_ten = fractional_str.len() - 2;
                let divisor = 10_u64.pow(power_of_ten as u32);

                let two_places = fractional_parse / divisor;
                (two_places as u32).div_ceil(5) * 5 * (KG16_FACTOR as u32) / 100 // Round up to nearest 0.05.
            }
        };

        Ok(WeightKg16(
            int_parse.wrapping_mul(KG16_FACTOR as i16).wrapping_add(
                ((fractional_rounded as i16) ^ sign_mask).wrapping_sub(sign_mask), // Match sign of int_parse.
            ),
        ))
    }
}

impl FromStr for WeightLbs {
    type Err = num::ParseFloatError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Ok(WeightLbs(0))
        } else {
            Ok(WeightLbs((s.parse::<f32>()? * (LBS_FACTOR as f32)) as i32))
        }
    }
}

struct WeightKgVisitor;

impl Visitor<'_> for WeightKgVisitor {
    type Value = WeightKg;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a number or numeric string")
    }
    fn visit_i64<E: de::Error>(self, i: i64) -> Result<WeightKg, E> {
        let v = i32::try_from(i).map_err(E::custom)?;
        Ok(WeightKg::from_i32(v))
    }
    fn visit_u64<E: de::Error>(self, u: u64) -> Result<WeightKg, E> {
        let v = i32::try_from(u).map_err(E::custom)?;
        Ok(WeightKg::from_i32(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<WeightKg, E> {
        Ok(WeightKg::from_f64(v))
    }
    fn visit_borrowed_str<E: de::Error>(self, v: &str) -> Result<WeightKg, E> {
        WeightKg::from_str(v).map_err(E::custom)
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<WeightKg, E> {
        self.visit_borrowed_str(v)
    }
}

impl<'de> Deserialize<'de> for WeightKg {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<WeightKg, D::Error> {
        deserializer.deserialize_any(WeightKgVisitor)
    }
}

struct WeightKg16Visitor;

impl Visitor<'_> for WeightKg16Visitor {
    type Value = WeightKg16;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a number or numeric string")
    }
    fn visit_i64<E: de::Error>(self, i: i64) -> Result<WeightKg16, E> {
        let v = i32::try_from(i).map_err(E::custom)?;
        Ok(WeightKg16::from_i32(v))
    }
    fn visit_u64<E: de::Error>(self, u: u64) -> Result<WeightKg16, E> {
        let v = i32::try_from(u).map_err(E::custom)?;
        Ok(WeightKg16::from_i32(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<WeightKg16, E> {
        Ok(WeightKg16::from_f64(v))
    }
    fn visit_borrowed_str<E: de::Error>(self, v: &str) -> Result<WeightKg16, E> {
        WeightKg16::from_str(v).map_err(E::custom)
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<WeightKg16, E> {
        self.visit_borrowed_str(v)
    }
}

impl<'de> Deserialize<'de> for WeightKg16 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<WeightKg16, D::Error> {
        deserializer.deserialize_any(WeightKg16Visitor)
    }
}

struct WeightLbsVisitor;

impl Visitor<'_> for WeightLbsVisitor {
    type Value = WeightLbs;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a number or numeric string")
    }
    fn visit_i64<E: de::Error>(self, i: i64) -> Result<WeightLbs, E> {
        let v = i32::try_from(i).map_err(E::custom)?;
        Ok(WeightLbs::from_i32(v))
    }
    fn visit_u64<E: de::Error>(self, u: u64) -> Result<WeightLbs, E> {
        let v = i32::try_from(u).map_err(E::custom)?;
        Ok(WeightLbs::from_i32(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<WeightLbs, E> {
        Ok(WeightLbs::from_f64(v))
    }
    fn visit_borrowed_str<E: de::Error>(self, v: &str) -> Result<WeightLbs, E> {
        WeightLbs::from_str(v).map_err(E::custom)
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<WeightLbs, E> {
        self.visit_borrowed_str(v)
    }
}

impl<'de> Deserialize<'de> for WeightLbs {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<WeightLbs, D::Error> {
        deserializer.deserialize_any(WeightLbsVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function for parsing a weight in kilograms.
    #[track_caller]
    fn kg(s: &str) -> WeightKg {
        s.parse::<WeightKg>().unwrap()
    }

    /// Helper function for parsing a weight in kilograms (16-bit).
    #[track_caller]
    fn kg16(s: &str) -> WeightKg16 {
        s.parse::<WeightKg16>().unwrap()
    }

    /// Helper function for parsing a weight in pounds.
    #[track_caller]
    fn lbs(s: &str) -> WeightLbs {
        s.parse::<WeightLbs>().unwrap()
    }

    #[test]
    fn basic() {
        assert_eq!(f32::from(kg("")), 0.0);
        assert_eq!(f32::from(kg("789")), 789.0);
        assert_eq!(f32::from(kg("123.4")), 123.4);
        assert_eq!(f32::from(kg("123.45")), 123.45);
        assert_eq!(f32::from(kg("-123.45")), -123.45);
        assert_eq!(f32::from(kg("123.450000")), 123.45);
        assert_eq!(f32::from(kg("952.5")), 952.5);
    }

    #[test]
    fn basic16() {
        assert_eq!(f32::from(kg16("")), 0.0);
        assert_eq!(f32::from(kg16("789")), 789.0);
        assert_eq!(f32::from(kg16("123.4")), 123.4);
        assert_eq!(f32::from(kg16("123.45")), 123.45);
        assert_eq!(f32::from(kg16("-123.45")), -123.45);
        assert_eq!(f32::from(kg16("123.450000")), 123.45);
        assert_eq!(f32::from(kg16("952.5")), 952.5);
    }

    /// Tests conversions between WeightKg and WeightKg16.
    #[test]
    fn convert_16_32() {
        assert_eq!(kg("123.45").as_kg16(), kg16("123.45"));
        assert_eq!(kg16("123.45").as_kg32(), kg("123.45"));
    }

    /// Test some special f32 values.
    #[test]
    fn f32_edgecases() {
        assert_eq!(kg("-0").0, 0);
        assert_eq!(f32::from(kg(".40")), 0.40); // May be generated in JSON output.
        assert_eq!(f32::from(kg16(".40")), 0.40);

        // This should be rejected: there's never a need to generate it.
        let res = "0.".parse::<WeightKg>();
        assert!(res.is_err());
        let res = "0.".parse::<WeightKg16>();
        assert!(res.is_err());

        // We don't waste time trying to parse special values.
        let res = "NaN".parse::<WeightKg>();
        assert!(res.is_err());
        let res = "NaN".parse::<WeightKg16>();
        assert!(res.is_err());
    }

    #[test]
    fn rounding() {
        assert_eq!(f32::from(kg("123.456")), 123.46);
        assert_eq!(f32::from(kg("123.451")), 123.45);

        assert_eq!(f32::from(kg("-123.456")), -123.46);
        assert_eq!(f32::from(kg("-123.451")), -123.45);

        assert_eq!(f32::from(kg("234.59")), 234.59);
        assert_eq!(f32::from(kg("-234.59")), -234.59);

        // Long values. These show up in actual data.
        assert_eq!(f32::from(kg("914.918379")), 914.92);
        assert_eq!(f32::from(kg("247.210378299918")), 247.21);
    }

    #[test]
    fn rounding16() {
        // Weights are rounded to the nearest 0.05.
        assert_eq!(f32::from(kg16("123.456")), 123.45);
        assert_eq!(f32::from(kg16("123.451")), 123.45);

        assert_eq!(f32::from(kg16("-123.456")), -123.45);
        assert_eq!(f32::from(kg16("-123.451")), -123.45);

        assert_eq!(f32::from(kg16("234.59")), 234.60);
        assert_eq!(f32::from(kg16("-234.59")), -234.60);

        // Long values. These show up in actual data.
        assert_eq!(f32::from(kg16("914.918379")), 914.95);
        assert_eq!(f32::from(kg16("247.210378299918")), 247.25);

        // Values reported in meet-data are sometimes subtly unequal.
        // This case is from apf/1315, where the Best3BenchKg and Bench3Kg are only equal with rounding.
        assert_eq!(f32::from(kg16("72.576")), 72.60); // Recorded as "72.58", which rounds up.
    }

    /// Some results that are initially reported in LBS wind
    /// up giving slightly-under Kg values.
    #[test]
    fn as_lbs_rounding() {
        // 1709.99 lbs (reported by federation as 1710).
        let w = kg("775.64");
        assert_eq!(w.as_lbs().0, 1710_00);

        // 1710.02 lbs should be unchanged, since that's over 1710.
        // If it really was 1710, it would have been "775.64".
        let w = kg("775.65");
        assert_eq!(w.as_lbs().0, 1710_02);

        // 434.99 lbs (reported by federation as 435).
        let w = kg("197.31");
        assert_eq!(w.as_lbs().0, 435_00);

        // 240.4 lbs should be unchanged.
        let w = kg("109.04");
        assert_eq!(w.as_lbs().0, 240_40);

        // 317.5 should be just under 700lbs.
        let w = kg("317.5");
        assert_eq!(w.as_lbs().0, 699_97);

        // Failed lifts should round the same as successful lifts.
        let w = kg("340.19");
        assert_eq!(w.as_lbs().0, 750_00);
        let w = kg("-340.19");
        assert_eq!(w.as_lbs().0, -750_00);
    }

    /// Tests the rounding of pounds values when passed through WeightKg16.
    #[test]
    fn as_lbs_rounding16() {
        // 1709.99 lbs (reported by federation as 1710).
        let wlbs = lbs("1710.0");
        assert_eq!(f32::from(wlbs), 1710.0);
        assert_eq!(f32::from(wlbs.as_kg16().as_lbs()), 1710.0);

        // James Strickland's 2100 total from Boss of Bosses V.
        // It weighs exactly 2099.903 lbs, which rounds down.
        let wkg16 = kg16("952.5");
        assert_eq!(f32::from(wkg16), 952.5);
        assert_eq!(f32::from(wkg16.as_lbs()), 2100.0);

        // 434.99 lbs (reported by federation as 435).
        let wlbs = lbs("435");
        assert_eq!(f32::from(wlbs), 435.0);
        assert_eq!(f32::from(wlbs.as_kg16().as_lbs()), 435.0);

        let wlbs = lbs("240.4");
        assert_eq!(f32::from(wlbs), 240.4);
        assert_eq!(f32::from(wlbs.as_kg16().as_lbs()), 240.3);

        // 317.5 should be just under 700lbs.
        let wkg16 = kg16("317.5");
        assert_eq!(f32::from(wkg16.as_lbs()), 700.0);

        // The 82.5kg case lies on a rounding boundary, 181.88lbs.
        //
        // The value here is an edge case that should probably round down to 181.8, but does not.
        let wkg16 = kg16("82.5");
        assert_eq!(f32::from(wkg16.as_lbs()), 182.0);

        // Failed lifts should round the same as successful lifts.
        let wkg16 = kg16("340.19");
        assert_eq!(f32::from(wkg16.as_lbs()), 750.0);
        let wkg16 = kg16("-340.19");
        assert_eq!(f32::from(wkg16.as_lbs()), -750.0);
    }

    /// Values in pounds that are integers should round-trip cleanly through WeightKg16.
    ///
    /// This asserts that lifters who compete in pounds have their lifts displayed correctly
    /// when viewed in pounds.
    #[test]
    fn integer_lbs_round_trip16() {
        // Check integers within WeightLbs' range.
        for i in -3000..=3000 {
            let lbs = lbs(&i.to_string());
            assert_eq!(f32::from(lbs), i as f32); // String parse must match float parse.

            let back = lbs.as_kg16().as_lbs();

            let truncated = (f32::from(back) * 10.0).trunc() / 10.0;
            assert_eq!(truncated, i as f32);
        }
    }

    #[test]
    fn errors() {
        assert!("..".parse::<WeightKg>().is_err());
        assert!("123.45.6".parse::<WeightKg>().is_err());
        assert!("notafloat".parse::<WeightKg>().is_err());
        assert!("--123".parse::<WeightKg>().is_err());
        assert!("NaN".parse::<WeightKg>().is_err());
        assert!(format!("{}", f32::INFINITY).parse::<WeightKg>().is_err());
        let ninf = f32::NEG_INFINITY;
        assert!(format!("{}", ninf).parse::<WeightKg>().is_err());
        assert!("5.".parse::<WeightKg>().is_err());
        assert!(".".parse::<WeightKg>().is_err());
        assert!("100.133713371337133713371337".parse::<WeightKg>().is_err());
    }

    #[test]
    fn display() {
        assert_eq!(kg("123.456").to_string(), "123.4");
        assert_eq!(kg("100.456").to_string(), "100.4");
        assert_eq!(kg("100.056").to_string(), "100");
        assert_eq!(kg("-123.456").to_string(), "-123.4");
        assert_eq!(kg("-123.000").to_string(), "-123");
        assert_eq!(kg("-0.000").to_string(), "");
    }

    /// Ensures that WeightKg serialization matches the original to 2 decimal places.
    #[test]
    fn serialize() {
        let w = kg("0.00");
        assert_eq!(f32::from(w), 0.0);
        assert_eq!(json!(w), "");

        let w = kg("109.04"); // Issue #2941.
        assert_eq!(f32::from(w), 109.04);
        assert_eq!(json!(w), "109.04");

        let w = kg("109.40");
        assert_eq!(f32::from(w), 109.4);
        assert_eq!(json!(w), "109.4");

        let w = kg("200.00");
        assert_eq!(f32::from(w), 200.0);
        assert_eq!(json!(w), "200");

        let w = kg("-123.45");
        assert_eq!(f32::from(w), -123.45);
        assert_eq!(json!(w), "-123.45");
    }

    /// Ensures that WeightKg16 serialization matches the original with rounding.
    #[test]
    fn serialize16() {
        let w = kg16("0.00");
        assert_eq!(f32::from(w), 0.0);
        assert_eq!(json!(w), "");

        let w = kg16("109.05");
        assert_eq!(f32::from(w), 109.05);
        assert_eq!(json!(w), "109.05");

        let w = kg16("109.40");
        assert_eq!(f32::from(w), 109.40);
        assert_eq!(json!(w), "109.4");

        let w = kg16("200.00");
        assert_eq!(f32::from(w), 200.00);
        assert_eq!(json!(w), "200");

        let w = kg16("-123.45");
        assert_eq!(f32::from(w), -123.45);
        assert_eq!(json!(w), "-123.45");
    }

    #[test]
    fn ordering() {
        assert!(kg("-100") < kg("0"));
        assert!(kg("0") < kg("100"));
        assert!(kg("100") < kg("200"));

        assert!(kg16("-100") < kg16("0"));
        assert!(kg16("0") < kg16("100"));
        assert!(kg16("100") < kg16("200"));

        assert!(lbs("-100") < lbs("0"));
        assert!(lbs("0") < lbs("100"));
        assert!(lbs("100") < lbs("200"));
    }
}

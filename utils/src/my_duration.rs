//! [`MyDuration`].

use std::time::Duration;

/// A [`Duration`] that supports fractions of nanoseconds.
///
/// [`Duration`] says 1.2us / 1000 == 1ns, which loses fine detail on benchmarks.
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct MyDuration(pub f64);

impl MyDuration {
    /// [`f64::min`].
    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }

    /// [`f64::max`].
    pub fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
}

impl From<Duration> for MyDuration {
    fn from(value: Duration) -> Self {
        Self(value.as_secs_f64())
    }
}

/// Returned when tryng to parse an invalid [`MyDuration`].
#[derive(Debug)]
pub struct InvalidMyDuration;

impl std::str::FromStr for MyDuration {
    type Err = InvalidMyDuration;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let secs = match s {
            s if let Some(x) = s.strip_suffix("ns") => x.parse::<f64>().map_err(|_| InvalidMyDuration)? / 1_000_000_000f64,
            s if let Some(x) = s.strip_suffix("µs") => x.parse::<f64>().map_err(|_| InvalidMyDuration)? / 1_000_000f64,
            s if let Some(x) = s.strip_suffix("ms") => x.parse::<f64>().map_err(|_| InvalidMyDuration)? / 1_000f64,
            s if let Some(x) = s.strip_suffix( "s") => x.parse::<f64>().map_err(|_| InvalidMyDuration)?,
            _ => Err(InvalidMyDuration)?
        };

        Ok(MyDuration(secs))
    }
}

impl std::ops::Add for MyDuration {type Output = Self; fn add(self, other: Self) -> Self::Output {Self(self.0 + other.0)}}
impl std::ops::Sub for MyDuration {type Output = Self; fn sub(self, other: Self) -> Self::Output {Self(self.0 - other.0)}}
impl std::ops::Div for MyDuration {type Output = f64 ; fn div(self, other: Self) -> Self::Output {     self.0 / other.0 }}

impl std::ops::AddAssign for MyDuration {fn add_assign(&mut self, rhs: Self) {self.0 += rhs.0}}
impl std::ops::SubAssign for MyDuration {fn sub_assign(&mut self, rhs: Self) {self.0 -= rhs.0}}
impl std::ops::DivAssign for MyDuration {fn div_assign(&mut self, rhs: Self) {self.0 /= rhs.0}}

impl std::ops::Mul<f32> for MyDuration {type Output = Self; fn mul(self, other: f32) -> Self::Output {Self(self.0 * other as f64)}}
impl std::ops::Div<f32> for MyDuration {type Output = Self; fn div(self, other: f32) -> Self::Output {Self(self.0 / other as f64)}}

impl std::ops::Mul<f64> for MyDuration {type Output = Self; fn mul(self, other: f64) -> Self::Output {Self(self.0 * other)}}
impl std::ops::Div<f64> for MyDuration {type Output = Self; fn div(self, other: f64) -> Self::Output {Self(self.0 / other)}}

impl std::ops::Mul<u32> for MyDuration {type Output = Self; fn mul(self, other: u32) -> Self::Output {self * other as f64}}
impl std::ops::Div<u32> for MyDuration {type Output = Self; fn div(self, other: u32) -> Self::Output {self / other as f64}}

impl std::ops::Mul<u64> for MyDuration {type Output = Self; fn mul(self, other: u64) -> Self::Output {self * other as f64}}
impl std::ops::Div<u64> for MyDuration {type Output = Self; fn div(self, other: u64) -> Self::Output {self / other as f64}}

impl std::iter::Sum<MyDuration> for MyDuration {
    fn sum<I: Iterator<Item = MyDuration>>(iter: I) -> Self {
        let mut ret = Self::default();

        for x in iter {
            ret += x;
        }

        ret
    }
}

impl std::fmt::Display for MyDuration {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Yes this sucks and is slow.
        // Don't care.

        let (x, y) = if self.0 < 0.000_001f64 {
            (self.0 * 1_000_000_000f64, "ns")
        } else if self.0 < 0.001f64 {
            (self.0 * 1_000_000f64, "µs")
        } else if self.0 < 1f64 {
            (self.0 * 1_000f64, "ms")
        } else {
            (self.0 * 1f64, "s")
        };

        let temp = match fmt.precision() {
            Some(p) => format!("{x:.p$}{y}"),
            _       => format!("{x}{y}"),
        };

        let fill = fmt.fill();

        let (al, ar) = match (fmt.width(), fmt.align()) {
            (Some(w), None | Some(std::fmt::Alignment::Right )) if let Some(w) = w.checked_sub(temp.chars().count()) => (w, 0),
            (Some(w),        Some(std::fmt::Alignment::Left  )) if let Some(w) = w.checked_sub(temp.chars().count()) => (0, w),
            (Some(w),        Some(std::fmt::Alignment::Center)) if let Some(w) = w.checked_sub(temp.chars().count()) => (w / 2, w / 2 + w % 2),
            _ => (0, 0)
        };

        for _ in 0..al {
            write!(fmt, "{fill}")?;
        }

        fmt.write_str(&temp)?;

        for _ in 0..ar {
            write!(fmt, "{fill}")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds() {
        let ns = MyDuration(Duration::from_nanos (1).as_secs_f64());
        let us = MyDuration(Duration::from_micros(1).as_secs_f64());
        let ms = MyDuration(Duration::from_millis(1).as_secs_f64());
        let  s = MyDuration(Duration::from_secs  (1).as_secs_f64());

        assert_eq!(format!("{}", ns), "1ns");
        assert_eq!(format!("{}", us), "1µs");
        assert_eq!(format!("{}", ms), "1ms");
        assert_eq!(format!("{}",  s), "1s" );

        assert_eq!(format!("{}", ns * 2f64), "2ns");
        assert_eq!(format!("{}", us * 2f64), "2µs");
        assert_eq!(format!("{}", ms * 2f64), "2ms");
        assert_eq!(format!("{}",  s * 2f64), "2s" );

        assert_eq!(format!("{:.2}", ns * 3.141f64), "3.14ns", "a");
        assert_eq!(format!("{:.2}", us * 3.141f64), "3.14µs", "a");
        assert_eq!(format!("{:.2}", ms * 3.141f64), "3.14ms", "a");
        assert_eq!(format!("{:.2}",  s * 3.141f64), "3.14s" , "a");

        assert_eq!(format!("{:8.2}", ns * 3.141f64), "  3.14ns", "b");
        assert_eq!(format!("{:8.2}", us * 3.141f64), "  3.14µs", "b");
        assert_eq!(format!("{:8.2}", ms * 3.141f64), "  3.14ms", "b");
        assert_eq!(format!("{:8.2}",  s * 3.141f64), "   3.14s", "b");
    }
}

//! [`Radix`].

use crate::prelude::*;

/// A known valid [`char::is_digit`] radix.
///
/// Specifically, a [`u8`] between 2 and 36, inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Suitability)]
pub struct Radix(NonZero<u8>);

impl Radix {
    /// Make a new [`Self`].
    pub const fn new(radix: u8) -> Option<Self> {
        match radix {
            2..=36 => Some(Self(unsafe {NonZero::new_unchecked(radix)})),
            _      => None,
        }
    }

    /// Get the inner [`u8`].
    pub const fn get(self) -> u8 {
        self.0.get()
    }

    /// If `b` is a valid digit for the specified radix.
    ///
    /// Equivalent to [`char::is_digit`] but should be faster.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// let r10 = Radix::try_from(10).unwrap();
    ///
    /// assert!( r10.byte_is_digit(b'9'));
    /// assert!(!r10.byte_is_digit(b'a'));
    /// assert!(!r10.byte_is_digit(b'A'));
    ///
    /// let r36 = Radix::try_from(36).unwrap();
    ///
    /// assert!(r36.byte_is_digit(b'9'));
    /// assert!(r36.byte_is_digit(b'z'));
    /// assert!(r36.byte_is_digit(b'Z'));
    /// ```
    pub const fn byte_is_digit(self, b: u8) -> bool {
        match b {
            b'0'..=b'9' => b - b'0'      < self.get(),
            b'a'..=b'z' => b - b'a' + 10 < self.get(),
            b'A'..=b'Z' => b - b'A' + 10 < self.get(),
            _           => false
        }
    }

    /// [`char::is_digit`].
    pub const fn char_is_digit(self, c: char) -> bool {
        c.is_digit(self.get() as u32)
    }
}

impl From<Radix> for u8 {
    fn from(value: Radix) -> Self {
        value.get()
    }
}

impl TryFrom<u8> for Radix {
    type Error = InvalidRadix;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value).ok_or(InvalidRadix(value))
    }
}

impl Serialize for Radix {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.get())
    }
}

impl<'de> Deserialize<'de> for Radix {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;

        impl<'de> Visitor<'de> for V {
            type Value = Radix;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "A u8 between 2 and 36, inclusive.")
            }

            fn visit_u8<E: de::Error>(self, v: u8) -> Result<Self::Value, E> {
                v.try_into().map_err(E::custom)
            }
        }

        deserializer.deserialize_any(V)
    }
}

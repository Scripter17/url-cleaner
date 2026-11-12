//! [`Port`].

use crate::prelude::*;

/// A port.
///
/// [`Hash`]es as a [`u16`].
#[derive(Debug, Clone, Copy)]
pub struct Port {
    /// [`Self::num`] as a string.
    buf: [u8; 5],
    /// The length of [`Self::buf`].
    len: NonZero<u8>,
    /// The port as a [`u16`].
    num: u16,
}

impl Port {
    /** The default [`Self`] for the `http` scheme.  */ pub const DEFAULT_HTTP : Self = Self {buf: *b"80XXX", len: NonZero::new(2).unwrap(), num:  80};
    /** The default [`Self`] for the `https` scheme. */ pub const DEFAULT_HTTPS: Self = Self {buf: *b"433XX", len: NonZero::new(3).unwrap(), num: 433};
    /** The default [`Self`] for the `ws` scheme.    */ pub const DEFAULT_WS   : Self = Self {buf: *b"80XXX", len: NonZero::new(2).unwrap(), num:  80};
    /** The default [`Self`] for the `wss` scheme.   */ pub const DEFAULT_WSS  : Self = Self {buf: *b"433XX", len: NonZero::new(3).unwrap(), num: 433};
    /** The default [`Self`] for the `ftp` scheme.   */ pub const DEFAULT_FTP  : Self = Self {buf: *b"21XXX", len: NonZero::new(2).unwrap(), num:  21};

    /// Make a new [`Self`] from parts.
    /// # Safety
    /// `value` must be a valid [`Self`] literal and `details` must be its number.
    pub unsafe fn from_parts(value: &str, num: u16) -> Self {
        let mut buf = [0; 5];

        unsafe {
            std::ptr::copy_nonoverlapping(value.as_ptr(), buf.as_mut_ptr(), value.len());
        }

        Self {
            buf,
            len: unsafe {NonZero::new_unchecked(value.len() as _)},
            num,
        }
    }

    /// Make a new [`Self`].
    /// # Errors
    /// If [`TryInto::try_into`] returns an error, that error is returned.
    pub fn new<T: TryInto<Self>>(value: T) -> Result<Self, T::Error> {
        value.try_into()
    }

    /// Borrow as a [`str`].
    pub fn as_str(&self) -> &str {
        unsafe {
            str::from_utf8_unchecked(self.buf.get_unchecked(..self.len.get() as _))
        }
    }

    /// Get it as a [`u16`].
    pub fn as_num(&self) -> u16 {
        self.num
    }

    /// The length
    #[expect(clippy::len_without_is_empty, reason = "Can't be empty.")]
    pub fn len(&self) -> usize {
        self.len.get() as _
    }
}



impl TryFrom<&str> for Port {
    type Error = InvalidPort;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let num = value.parse::<u16>().map_err(|_| InvalidPort)?;

        Ok(match *value.as_bytes() {
            [b'+',    ..] => Err(InvalidPort)?,
            [b'0', _, ..] => num.into(),
            _ => unsafe {Self::from_parts(value, num)}
        })
    }
}

impl TryFrom<&[u8]> for Port {
    type Error = InvalidPort;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        if !value.is_ascii() {
            Err(InvalidPort)?;
        }

        unsafe {str::from_utf8_unchecked(value)}.try_into()
    }
}

impl FromStr for Port {
    type Err = InvalidPort;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Port::try_from(value)
    }
}



impl From<u16> for Port {
    fn from(value: u16) -> Self {
        let mut temp = std::fmt::NumBuffer::new();

        unsafe {
            Self::from_parts(value.format_into(&mut temp), value)
        }
    }
}



impl PartialEq for Port {fn eq(&self, other: &Self) -> bool {self.as_num() == other.as_num()}}
impl Eq for Port {}

impl PartialEq<u16 > for Port {fn eq(&self, other: &u16 ) -> bool {self.as_num() == *other}}
impl PartialEq<Port> for u16  {fn eq(&self, other: &Port) -> bool {*self == other.as_num()}}

impl PartialEq<MaybePort> for Port {fn eq(&self, other: &MaybePort) -> bool {Some(self.as_num()) ==  other.as_num()}}


impl PartialOrd for Port {fn partial_cmp(&self, other: &Self) -> Option<Ordering> {Some(self.cmp(other))             }}
impl Ord        for Port {fn cmp        (&self, other: &Self) ->        Ordering  {self.as_num().cmp(&other.as_num())}}

impl PartialOrd<u16> for Port {fn partial_cmp(&self, other: &u16 ) -> Option<Ordering> {self.as_num().partial_cmp(other)}}
impl PartialOrd<Port> for u16 {fn partial_cmp(&self, other: &Port) -> Option<Ordering> {other.as_num().partial_cmp(self)}}


impl AsRef <str> for Port {fn as_ref(&self) -> &str {self.as_str()}}

impl AsRef <u16> for Port {fn as_ref(&self) -> &u16 {&self.num}}
impl Borrow<u16> for Port {fn borrow(&self) -> &u16 {&self.num}}

impl Hash for Port {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        self.as_num().hash(hasher)
    }
}

impl Display for Port {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}



#[cfg(feature = "serde")]
impl Serialize for Port {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_num().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Port {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;

        impl<'de> Visitor<'de> for V {
            type Value = Port;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "A u16, str, or bytes")
            }

            fn visit_u16<E: serde::de::Error>(self, v: u16) -> Result<Self::Value, E> {
                Ok(v.into())
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                v.try_into().map_err(E::custom)
            }

            fn visit_bytes<E: serde::de::Error>(self, v: &[u8]) -> Result<Self::Value, E> {
                v.try_into().map_err(E::custom)
            }
        }

        deserializer.deserialize_any(V)
    }
}

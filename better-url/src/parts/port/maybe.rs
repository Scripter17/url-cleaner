//! [`MaybePort`].

use crate::prelude::*;

/// A maybe port.
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct MaybePort(pub Option<Port>);

impl MaybePort {
    /** The default [`Self`] for the `http` scheme.  */ pub const DEFAULT_HTTP : Self = Self(Some(Port::DEFAULT_HTTP ));
    /** The default [`Self`] for the `https` scheme. */ pub const DEFAULT_HTTPS: Self = Self(Some(Port::DEFAULT_HTTPS));
    /** The default [`Self`] for the `ws` scheme.    */ pub const DEFAULT_WS   : Self = Self(Some(Port::DEFAULT_WS   ));
    /** The default [`Self`] for the `wss` scheme.   */ pub const DEFAULT_WSS  : Self = Self(Some(Port::DEFAULT_WSS  ));
    /** The default [`Self`] for the `ftp` scheme.   */ pub const DEFAULT_FTP  : Self = Self(Some(Port::DEFAULT_FTP  ));

    /// Make a new [`Self`] from parts.
    /// # Safety
    /// `value` must be a valid [`Self`] literal and `details` must be its number.
    pub unsafe fn from_parts(parts: Option<(&str, u16)>) -> Self {
        Self(parts.map(|(value, num)| unsafe {Port::from_parts(value, num)}))
    }

    /// Make a new [`Self`].
    /// # Errors
    /// If [`TryInto::try_into`] returns an error, that error is returned.
    pub fn new<T: TryInto<Self>>(value: T) -> Result<Self, T::Error> {
        value.try_into()
    }

    /// Borrow as a [`str`].
    pub fn as_str(&self) -> Option<&str> {
        self.0.as_ref().map(Port::as_str)
    }

    /// Get it as a [`u16`].
    pub fn as_num(&self) -> Option<u16> {
        self.0.as_ref().map(Port::as_num)
    }

    /// If it's [`Some`].
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }

    /// If it's [`None`].
    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }

    /// The length
    #[expect(clippy::len_without_is_empty, reason = "Can't be empty.")]
    pub fn len(&self) -> Option<usize> {
        self.0.as_ref().map(Port::len)
    }
}

impl FromStr for MaybePort {
    type Err = InvalidPort;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Some(s.parse()?)))
    }
}


impl TryFrom<Option<&str>> for MaybePort {
    type Error = InvalidPort;

    fn try_from(value: Option<&str>) -> Result<Self, Self::Error> {
        value.map(TryInto::try_into).transpose().map(Self)
    }
}

impl TryFrom<Option<&[u8]>> for MaybePort {
    type Error = InvalidPort;

    fn try_from(value: Option<&[u8]>) -> Result<Self, Self::Error> {
        value.map(TryInto::try_into).transpose().map(Self)
    }
}

impl TryFrom<&str> for MaybePort {
    type Error = InvalidPort;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(Self(Some(value.try_into()?)))
    }
}

impl TryFrom<&[u8]> for MaybePort {
    type Error = InvalidPort;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Ok(Self(Some(value.try_into()?)))
    }
}

impl From<u16> for MaybePort {
    fn from(value: u16) -> Self {
        Self(Some(value.into()))
    }
}

impl From<Option<u16>> for MaybePort {
    fn from(value: Option<u16>) -> Self {
        Self(value.map(Into::into))
    }
}



impl PartialEq for MaybePort {fn eq(&self, other: &Self) -> bool {self.as_num() == other.as_num() }}
impl Eq for MaybePort {}

impl PartialEq<       u16 > for MaybePort {fn eq(&self, other: &u16        ) -> bool {self.as_num() == Some(*other)}}
impl PartialEq<Option<u16>> for MaybePort {fn eq(&self, other: &Option<u16>) -> bool {self.as_num() ==      *other }}

impl PartialEq<       Port > for MaybePort {fn eq(&self, other: &       Port ) -> bool {self.as_num() == Some(other.as_num())}}
impl PartialEq<Option<Port>> for MaybePort {fn eq(&self, other: &Option<Port>) -> bool {self.as_num() == other.as_ref().map(Port::as_num)}}

impl PartialOrd for MaybePort {fn partial_cmp(&self, other: &Self) -> Option<Ordering> {Some(self.cmp(other))}}
impl Ord        for MaybePort {fn cmp        (&self, other: &Self) ->        Ordering  {self.as_num().cmp(&other.as_num())}}

impl PartialOrd<       u16 > for MaybePort {fn partial_cmp(&self, other: &       u16 ) -> Option<Ordering> {self.as_num().partial_cmp(&Some(*other))}}
impl PartialOrd<Option<u16>> for MaybePort {fn partial_cmp(&self, other: &Option<u16>) -> Option<Ordering> {self.as_num().partial_cmp(       other) }}

impl PartialOrd<       Port > for MaybePort {fn partial_cmp(&self, other: &       Port ) -> Option<Ordering> {self.as_num().partial_cmp(&Some(other.as_num()))}}
impl PartialOrd<Option<Port>> for MaybePort {fn partial_cmp(&self, other: &Option<Port>) -> Option<Ordering> {self.as_num().partial_cmp(&other.as_ref().map(Port::as_num))}}

impl Hash for MaybePort {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        self.as_num().hash(hasher)
    }
}

#[cfg(feature = "serde")]
impl Serialize for MaybePort {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for MaybePort {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self(<Option<Port>>::deserialize(deserializer)?))
    }
}

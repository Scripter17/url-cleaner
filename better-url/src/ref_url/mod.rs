//! [`RefBetterUrl`].

use crate::prelude::*;

mod canon;
mod scheme;
mod userinfo;
mod host;
mod port;
mod path;
mod query;
mod fragment;

/// A [`BetterUrl`] that borrows from a [`str`], allowing its part getters to return with lifetime `'a`.
#[derive(Debug, Clone, Copy)]
pub struct RefBetterUrl<'a> {
    /** The serialization.       */ serialization: &'a str        ,
    /** The [`DenseUrlDetails`]. */ details      : DenseUrlDetails,
}

impl<'a> RefBetterUrl<'a> {
    /// Make a new [`Self`].
    /// # Errors
    /// If [`TryInto::try_into`] returns an error, that error is returned.
    pub fn new<T: TryInto<Self>>(value: T) -> Result<Self, T::Error> {
        value.try_into()
    }

    /// Make a new [`Self`] without doing any validity checks.
    /// # Safety
    /// `serialization` and `details` must be a valid output of [`Self::new`] and [`Self::into_parts`].
    pub unsafe fn from_parts(serialization: &'a str, details: DenseUrlDetails) -> Self {
        Self {serialization, details}
    }

    /// Turn into the inner [`UrlString`] and [`DenseUrlDetails`].
    pub fn into_parts(self) -> (&'a str, DenseUrlDetails) {
        (self.serialization, self.details)
    }

    /// The [`DenseUrlDetails`].
    pub fn details(&self) -> DenseUrlDetails {
        self.details
    }

    /// The URL as a [`str`].
    pub fn as_str(&self) -> &'a str {
        self.serialization
    }

    /// If it cannot be a base.
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// assert!(!RefBetterUrl::new("https://example.com/").unwrap().cannot_be_a_base());
    /// assert!(!RefBetterUrl::new("aaaaa://example.com/").unwrap().cannot_be_a_base());
    /// assert!(!RefBetterUrl::new("aaaaa://example.com" ).unwrap().cannot_be_a_base());
    /// assert!(!RefBetterUrl::new("aaaaa:/123"          ).unwrap().cannot_be_a_base());
    /// assert!( RefBetterUrl::new("aaaaa:123"           ).unwrap().cannot_be_a_base());
    /// assert!( RefBetterUrl::new("aaaaa:"              ).unwrap().cannot_be_a_base());
    /// ```
    pub fn cannot_be_a_base(&self) -> bool {
        !self.has_host() && unsafe {!self.as_str().get_unchecked(self.details.path_start as usize ..).starts_with('/')}
    }

    /// If it can be a base.
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// assert!( RefBetterUrl::new("https://example.com/").unwrap().can_be_a_base());
    /// assert!( RefBetterUrl::new("aaaaa://example.com/").unwrap().can_be_a_base());
    /// assert!( RefBetterUrl::new("aaaaa://example.com" ).unwrap().can_be_a_base());
    /// assert!( RefBetterUrl::new("aaaaa:/123"          ).unwrap().can_be_a_base());
    /// assert!(!RefBetterUrl::new("aaaaa:123"           ).unwrap().can_be_a_base());
    /// assert!(!RefBetterUrl::new("aaaaa:"              ).unwrap().can_be_a_base());
    /// ```
    pub fn can_be_a_base(&self) -> bool {
        self.has_host() || unsafe {self.as_str().get_unchecked(self.details.path_start as usize ..).starts_with('/')}
    }

    /// The length.
    #[expect(clippy::len_without_is_empty, reason = "Can't be empty.")]
    pub fn len(&self) -> usize {
        self.serialization.len()
    }
}



impl<'a> From<&'a BetterUrl> for RefBetterUrl<'a> {
    fn from(value: &'a BetterUrl) -> Self {
        Self {
            serialization: value.as_str(),
            details: value.details(),
        }
    }
}

impl<'a> From<&'a RefBetterUrl<'_>> for RefBetterUrl<'a> {
    fn from(value: &'a RefBetterUrl<'_>) -> Self {
        *value
    }
}

impl PartialEq< BetterUrl> for RefBetterUrl<'_> {fn eq(&self, other:  &BetterUrl) -> bool {self.as_str() == other.as_str()}}
impl PartialEq<&BetterUrl> for RefBetterUrl<'_> {fn eq(&self, other: &&BetterUrl) -> bool {self.as_str() == other.as_str()}}

impl PartialOrd< BetterUrl> for RefBetterUrl<'_> {fn partial_cmp(&self, other:  &BetterUrl) -> Option<Ordering> {self.as_str().partial_cmp(other.as_str())}}
impl PartialOrd<&BetterUrl> for RefBetterUrl<'_> {fn partial_cmp(&self, other: &&BetterUrl) -> Option<Ordering> {self.as_str().partial_cmp(other.as_str())}}



impl<'a> TryFrom<&'a str> for RefBetterUrl<'a> {
    type Error = InvalidUrlLiteral;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        Ok(Self {
            serialization: value,
            details: value.try_into()?,
        })
    }
}

impl<'a> TryFrom<&'a [u8]> for RefBetterUrl<'a> {
    type Error = InvalidUrlLiteral;

    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        Ok(Self {
            details: value.try_into()?,
            serialization: unsafe {str::from_utf8_unchecked(value)},
        })
    }
}

impl<'a> TryFrom<&'a String       > for RefBetterUrl<'a> {type Error = InvalidUrlLiteral; fn try_from(value: &'a String       ) -> Result<Self, Self::Error> {(&**value).try_into()}}
impl<'a> TryFrom<&'a Cow<'_, str> > for RefBetterUrl<'a> {type Error = InvalidUrlLiteral; fn try_from(value: &'a Cow<'_, str> ) -> Result<Self, Self::Error> {(&**value).try_into()}}
impl<'a> TryFrom<&'a Vec<u8>      > for RefBetterUrl<'a> {type Error = InvalidUrlLiteral; fn try_from(value: &'a Vec<u8>      ) -> Result<Self, Self::Error> {(&**value).try_into()}}
impl<'a> TryFrom<&'a Cow<'_, [u8]>> for RefBetterUrl<'a> {type Error = InvalidUrlLiteral; fn try_from(value: &'a Cow<'_, [u8]>) -> Result<Self, Self::Error> {(&**value).try_into()}}

impl AsRef <str> for RefBetterUrl<'_> {fn as_ref(&self) -> &str {self.as_str()}}
impl Borrow<str> for RefBetterUrl<'_> {fn borrow(&self) -> &str {self.as_str()}}



impl PartialEq for RefBetterUrl<'_> {fn eq(&self, other: &Self) -> bool {self.as_str() == other.as_str()}}
impl Eq for RefBetterUrl<'_> {}

impl PartialEq< str         > for RefBetterUrl<'_> {fn eq(&self, other: & str         ) -> bool {self.as_str() ==  other}}
impl PartialEq< String      > for RefBetterUrl<'_> {fn eq(&self, other: & String      ) -> bool {self.as_str() ==  other}}
impl PartialEq< Cow<'_, str>> for RefBetterUrl<'_> {fn eq(&self, other: & Cow<'_, str>) -> bool {self.as_str() ==  other}}
impl PartialEq<&str         > for RefBetterUrl<'_> {fn eq(&self, other: &&str         ) -> bool {self.as_str() == *other}}
impl PartialEq<&String      > for RefBetterUrl<'_> {fn eq(&self, other: &&String      ) -> bool {self.as_str() == *other}}
impl PartialEq<&Cow<'_, str>> for RefBetterUrl<'_> {fn eq(&self, other: &&Cow<'_, str>) -> bool {self.as_str() == *other}}

impl PartialEq<RefBetterUrl<'_>> for  str          {fn eq(&self, other: &RefBetterUrl<'_>) -> bool {other == self}}
impl PartialEq<RefBetterUrl<'_>> for  String       {fn eq(&self, other: &RefBetterUrl<'_>) -> bool {other == self}}
impl PartialEq<RefBetterUrl<'_>> for  Cow<'_, str> {fn eq(&self, other: &RefBetterUrl<'_>) -> bool {other == self}}
impl PartialEq<RefBetterUrl<'_>> for &str          {fn eq(&self, other: &RefBetterUrl<'_>) -> bool {other == self}}
impl PartialEq<RefBetterUrl<'_>> for &String       {fn eq(&self, other: &RefBetterUrl<'_>) -> bool {other == self}}
impl PartialEq<RefBetterUrl<'_>> for &Cow<'_, str> {fn eq(&self, other: &RefBetterUrl<'_>) -> bool {other == self}}



impl PartialOrd for RefBetterUrl<'_> {fn partial_cmp(&self, other: &Self) -> Option<Ordering> {Some(self.cmp(other))}}
impl Ord        for RefBetterUrl<'_> {fn cmp        (&self, other: &Self) ->        Ordering  {self.as_str().cmp(other.as_str())}}

impl PartialOrd< str         > for RefBetterUrl<'_> {fn partial_cmp(&self, other: & str         ) -> Option<Ordering> {self.as_str().partial_cmp(    other)}}
impl PartialOrd< String      > for RefBetterUrl<'_> {fn partial_cmp(&self, other: & String      ) -> Option<Ordering> {self.as_str().partial_cmp(& **other)}}
impl PartialOrd< Cow<'_, str>> for RefBetterUrl<'_> {fn partial_cmp(&self, other: & Cow<'_, str>) -> Option<Ordering> {self.as_str().partial_cmp(& **other)}}
impl PartialOrd<&str         > for RefBetterUrl<'_> {fn partial_cmp(&self, other: &&str         ) -> Option<Ordering> {self.as_str().partial_cmp(   *other)}}
impl PartialOrd<&String      > for RefBetterUrl<'_> {fn partial_cmp(&self, other: &&String      ) -> Option<Ordering> {self.as_str().partial_cmp(&***other)}}
impl PartialOrd<&Cow<'_, str>> for RefBetterUrl<'_> {fn partial_cmp(&self, other: &&Cow<'_, str>) -> Option<Ordering> {self.as_str().partial_cmp(&***other)}}

impl PartialOrd<RefBetterUrl<'_>> for  str          {fn partial_cmp(&self, other: &RefBetterUrl<'_>    ) -> Option<Ordering> {other.partial_cmp(self)}}
impl PartialOrd<RefBetterUrl<'_>> for  String       {fn partial_cmp(&self, other: &RefBetterUrl<'_>    ) -> Option<Ordering> {other.partial_cmp(self)}}
impl PartialOrd<RefBetterUrl<'_>> for  Cow<'_, str> {fn partial_cmp(&self, other: &RefBetterUrl<'_>    ) -> Option<Ordering> {other.partial_cmp(self)}}
impl PartialOrd<RefBetterUrl<'_>> for &str          {fn partial_cmp(&self, other: &RefBetterUrl<'_>    ) -> Option<Ordering> {other.partial_cmp(self)}}
impl PartialOrd<RefBetterUrl<'_>> for &String       {fn partial_cmp(&self, other: &RefBetterUrl<'_>    ) -> Option<Ordering> {other.partial_cmp(self)}}
impl PartialOrd<RefBetterUrl<'_>> for &Cow<'_, str> {fn partial_cmp(&self, other: &RefBetterUrl<'_>    ) -> Option<Ordering> {other.partial_cmp(self)}}



impl Hash for RefBetterUrl<'_> {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        self.as_str().hash(hasher)
    }
}

impl std::fmt::Display for RefBetterUrl<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl Serialize for RefBetterUrl<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_str().serialize(serializer)
    }
}

#[cfg(any(feature = "serde", test))]
impl<'de> Deserialize<'de> for RefBetterUrl<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(<&'de str>::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

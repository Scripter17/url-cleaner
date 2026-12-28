//! [`NonSpecialQueryName`].

use crate::prelude::*;

/// A name of a [`NonSpecialQuerySegment`].
#[derive(Debug, Clone)]
pub struct NonSpecialQueryName<'a>(Cow<'a, str>);

impl<'a> NonSpecialQueryName<'a> {
    /// Make a new [`Self`] without doing any validity checks.
    /// # Safety
    /// `value` must be a valid [`Self`] literal.
    pub unsafe fn new_unchecked<T: Into<Cow<'a, str>>>(value: T) -> Self {
        Self(value.into())
    }

    /// [`encode_query_part`].
    pub fn new_form<T: Into<Cow<'a, str>>>(value: T) -> Self {
        let (_, value) = encode_query_part(value.into());

        unsafe {
            Self::new_unchecked(value)
        }
    }

    /// [`encode_query_part_bytes`].
    pub fn new_form_bytes<T: Into<Cow<'a, [u8]>>>(value: T) -> Self {
        let (_, value) = encode_query_part_bytes(value.into());

        unsafe {
            Self::new_unchecked(value)
        }
    }

    /// Borrow as a [`str`].
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// [`decode_query_part`].
    pub fn decode(self) -> Cow<'a, [u8]> {
        let (_, value) = decode_query_part(self.0);

        value
    }

    /// [`try_decode_query_part`].
    /// # Errors
    /// If [`decode_query_part`] returns an error, that error is returned.
    pub fn try_decode(self) -> Result<Cow<'a, str>, (std::str::Utf8Error, Cow<'a, [u8]>)> {
        let (_, value) = try_decode_query_part(self.0)?;

        Ok(value)
    }

    /// [`lossy_decode_query_part`].
    pub fn lossy_decode(self) -> Cow<'a, str> {
        let (_, value) = lossy_decode_query_part(self.0);

        value
    }



    /// Make a borrowing [`Self`].
    pub fn borrowed(&self) -> NonSpecialQueryName<'_> {
        NonSpecialQueryName(self.as_str().into())
    }

    /// Turn into an owned [`Self`].
    pub fn into_owned(self) -> NonSpecialQueryName<'static> {
        NonSpecialQueryName(self.0.into_owned().into())
    }

    /// Turn into the inner [`Cow`].
    pub fn into_inner(self) -> Cow<'a, str> {
        self.0
    }
}

impl<'a> From<Cow<'a, [u8]>> for NonSpecialQueryName<'a> {
    fn from(value: Cow<'a, [u8]>) -> Self {
        let (_, value) = make_non_special_query_name_bytes(value);

        unsafe {
            Self::new_unchecked(value)
        }
    }
}

impl<'a> From<QueryLikeName<'a>> for NonSpecialQueryName<'a> {
    fn from(value: QueryLikeName<'a>) -> Self {
        match value {
            QueryLikeName::Query   (x) => x.into(),
            QueryLikeName::Fragment(x) => x.into(),
        }
    }
}

impl<'a> From<QueryName<'a>> for NonSpecialQueryName<'a> {
    fn from(value: QueryName<'a>) -> Self {
        match value {
            QueryName::Special   (x) => x.into(),
            QueryName::NonSpecial(x) => x,
        }
    }
}

impl<'a> From<FragmentQueryName<'a>> for NonSpecialQueryName<'a> {fn from(value: FragmentQueryName<'a>) -> Self {unsafe {Self::new_unchecked(fragment_to_non_special_query(value.into_inner()).1)}}}
impl<'a> From<SpecialQueryName <'a>> for NonSpecialQueryName<'a> {fn from(value: SpecialQueryName <'a>) -> Self {unsafe {Self::new_unchecked(                              value.into_inner())   }}}

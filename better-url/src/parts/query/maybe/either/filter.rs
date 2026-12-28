//! Filters.

use crate::prelude::*;

impl MaybeQuery<'_> {
    /// Either [`MaybeSpecialQuery::filtered`] or [`MaybeNonSpecialQuery::filtered`].
    pub fn filtered<F: FnMut(QuerySegment<'_>) -> bool>(self, mut f: F) -> (bool, Self) {
        match self {
            Self::Special   (x) => {let (c, x) = x.filtered(|x| f(x.into())); (c, x.into())},
            Self::NonSpecial(x) => {let (c, x) = x.filtered(|x| f(x.into())); (c, x.into())},
        }
    }

    /// Either [`MaybeSpecialQuery::try_filtered`] or [`MaybeNonSpecialQuery::try_filtered`].
    /// # Errors
    /// If [`MaybeSpecialQuery::try_filtered`] returns an error, that error is returned.
    ///
    /// If [`MaybeNonSpecialQuery::try_filtered`] returns an error, that error is returned.
    pub fn try_filtered<F: FnMut(QuerySegment<'_>) -> Result<bool, E>, E>(self, mut f: F) -> Result<(bool, Self), E> {
        match self {
            Self::Special   (x) => {let (c, x) = x.try_filtered(|x| f(x.into()))?; Ok((c, x.into()))},
            Self::NonSpecial(x) => {let (c, x) = x.try_filtered(|x| f(x.into()))?; Ok((c, x.into()))},
        }
    }

    /// Either [`MaybeSpecialQuery::filter`] or [`MaybeNonSpecialQuery::filter`].
    pub fn filter<F: FnMut(QuerySegment<'_>) -> bool>(&mut self, mut f: F) -> bool {
        match self {
            Self::Special   (x) => x.filter(|x| f(x.into())),
            Self::NonSpecial(x) => x.filter(|x| f(x.into())),
        }
    }

    /// Either [`MaybeSpecialQuery::try_filter`] or [`MaybeNonSpecialQuery::try_filter`].
    /// # Errors
    /// If [`MaybeSpecialQuery::try_filter`] returns an error, that error is returned.
    ///
    /// If [`MaybeNonSpecialQuery::try_filter`] returns an error, that error is returned.
    pub fn try_filter<F: FnMut(QuerySegment<'_>) -> Result<bool, E>, E>(&mut self, mut f: F) -> Result<bool, E> {
        match self {
            Self::Special   (x) => x.try_filter(|x| f(x.into())),
            Self::NonSpecial(x) => x.try_filter(|x| f(x.into())),
        }
    }

    /// Either [`MaybeSpecialQuery::filtered_strs`] or [`MaybeNonSpecialQuery::filtered_strs`].
    pub fn filtered_strs<F: FnMut(&str) -> bool>(self, mut f: F) -> (bool, Self) {
        match self {
            Self::Special   (x) => {let (c, x) = x.filtered_strs(|x| f(x)); (c, x.into())},
            Self::NonSpecial(x) => {let (c, x) = x.filtered_strs(|x| f(x)); (c, x.into())},
        }
    }

    /// Either [`MaybeSpecialQuery::try_filtered_strs`] or [`MaybeNonSpecialQuery::try_filtered_strs`].
    /// # Errors
    /// If [`MaybeSpecialQuery::try_filtered_strs`] returns an error, that error is returned.
    ///
    /// If [`MaybeNonSpecialQuery::try_filtered_strs`] returns an error, that error is returned.
    pub fn try_filtered_strs<F: FnMut(&str) -> Result<bool, E>, E>(self, mut f: F) -> Result<(bool, Self), E> {
        match self {
            Self::Special   (x) => {let (c, x) = x.try_filtered_strs(|x| f(x))?; Ok((c, x.into()))},
            Self::NonSpecial(x) => {let (c, x) = x.try_filtered_strs(|x| f(x))?; Ok((c, x.into()))},
        }
    }

    /// Either [`MaybeSpecialQuery::filter_strs`] or [`MaybeNonSpecialQuery::filter_strs`].
    pub fn filter_strs<F: FnMut(&str) -> bool>(&mut self, mut f: F) -> bool {
        match self {
            Self::Special   (x) => x.filter_strs(|x| f(x)),
            Self::NonSpecial(x) => x.filter_strs(|x| f(x)),
        }
    }

    /// Either [`MaybeSpecialQuery::try_filter_strs`] or [`MaybeNonSpecialQuery::try_filter_strs`].
    /// # Errors
    /// If [`MaybeSpecialQuery::try_filter_strs`] returns an error, that error is returned.
    ///
    /// If [`MaybeNonSpecialQuery::try_filter_strs`] returns an error, that error is returned.
    pub fn try_filter_strs<F: FnMut(&str) -> Result<bool, E>, E>(&mut self, mut f: F) -> Result<bool, E> {
        match self {
            Self::Special   (x) => x.try_filter_strs(|x| f(x)),
            Self::NonSpecial(x) => x.try_filter_strs(|x| f(x)),
        }
    }
}

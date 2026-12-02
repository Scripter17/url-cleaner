//! [`StringSource`].

use std::ops::Bound;
use std::convert::Infallible;

#[expect(unused_imports, reason = "Used in docs.")]
use regex::Regex;

use crate::prelude::*;

mod temp;
mod long;

/// Get a string.
///
/// Serializes/deserializes strings to [`Self::String`] and null to [`Self::None`].
///
/// Defaults to [`Self::None`].
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq, Suitability)]
#[serde(deny_unknown_fields)]
#[serde(remote = "Self")]
pub enum StringSource {
    /// [`None`].
    ///
    /// The default.
    #[default]
    None,
    /// The contained [`str`].
    String(Box<str>),
    /// [`ExplicitError`].
    Error(Box<str>),
    /// [`Self::TryElse::try`], or [`Self::TryElse::else`] if it's [`Err`].
    TryElse {
        /** The try.  */ r#try : Box<Self>,
        /** The else. */ r#else: Box<Self>,
    },
    /// Returns the first [`Self`] to return [`Ok`].
    FirstNotError(Vec<Self>),



    /** Map [`None`] to the empty string. */ NoneToEmpty(Box<Self>),
    /** Map the empty string to [`None`]. */ EmptyToNone(Box<Self>),

    /// Map [`None`] to the error [`StringNotFound`].
    NoneToError(Box<Self>),

    /// Map [`None`] to [`Self::NoneTo::if_none`].
    NoneTo {
        /** The try.  */ value  : Box<Self>,
        /** The else. */ if_none: Box<Self>,
    },
    /// Map the empty string to [`Self::EmptyTo::if_empty`].
    EmptyTo {
        /** The try.  */ value   : Box<Self>,
        /** The else. */ if_empty: Box<Self>,
    },

    /// [`Self::AssertMatches::value`] if it satisfies [`Self::AssertMatches::matcher`].
    AssertMatches {
        /** The value.         */ value  : Box<Self>,
        /** The assert.        */ matcher: Box<StringMatcher>,
    },



    /// Index the [`Map`] with the [`StringSource`] and use that or [`Self::StringMap::else`].
    StringMap {
        /// The [`StringSource`].
        value: Box<Self>,
        /// The [`Map`].
        ///
        /// Flattened.
        #[serde(flatten)]
        map: Box<Map<Self>>,
        /// The else.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        r#else: Box<Self>,
    },



    /// [`UrlPart::get`].
    Part(UrlPart),



    /** [`BetterUrl::domain_segment_str`].        */ DomainSegment      (i32),
    /** [`BetterUrl::domain_origin_segment_str`]. */ DomainOriginSegment(i32),
    /** [`BetterUrl::domain_prefix_segment_str`]. */ DomainPrefixSegment(i32),
    /** [`BetterUrl::domain_suffix_segment_str`]. */ DomainSuffixSegment(i32),

    /** [`BetterUrl::path_segment`] + [`PathSegment::lossy_decode`]. */ PathSegment   (i32),
    /** [`BetterUrl::path_segment_str`].                             */ RawPathSegment(i32),
    /// [`BetterUrl::path_segment_range_str`].
    RawPathSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")]
        start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")]
        end: Bound<i32>,
    },

    /** [`BetterUrl::query_param`] + [`QuerySegment::into_value`] + [`MaybeQueryValue::lossy_decode`].          */ QueryParam      (QueryParamSelector),
    /** [`BetterUrl::query_param`] + [`QuerySegment::into_value`] + [`MaybeQueryValue::into_inner`].            */ RawQueryParam   (QueryParamSelector),
    /** [`BetterUrl::fragment_query_param`] + [`QuerySegment::into_value`] + [`MaybeQueryValue::lossy_decode`]. */ FragmentParam   (QueryParamSelector),
    /** [`BetterUrl::fragment_query_param`] + [`QuerySegment::into_value`] + [`MaybeQueryValue::into_inner`].   */ RawFragmentParam(QueryParamSelector),



    /// Gets the specified [`HostPart`] from the [`JobContext::source_host`].
    JobSourceHostPart(HostPart),



    /// Joins a list of [`Self`].
    ///
    /// Segments that evaluate to [`None`] are omitted.
    Join(Vec<Self>),



    /// [`VarSource::get`].
    Var(Box<VarSource>),
    /// [`MapSource::get`] + [`Map::get`].
    Map {
        /** The [`Map`] to index.    */ map: Box<MapSource>,
        /** The value to index with. */ key: Box<Self>,
    },
    /// [`PartitioningSource::get`] + [`Partitioning::get`].
    Partitioning {
        /** The [`Partitioning`]. */ partitioning: Box<PartitioningSource>,
        /** The element.          */ element     : Box<Self>,
    },



    /// [`Self::get_long`] + [`StringModification::apply_long`] / [`Self::get_temp`] + [`StringModification::apply_temp`].
    Modified {
        /** The [`Self`].               */ value       : Box<Self>,
        /** The [`StringModification`]. */ modification: Box<StringModification>,
    },

    /** [`try_percent_decode`].    */ TryPercentDecode  (Box<Self>),
    /** [`try_decode_query_part`]. */ TryDecodeQueryPart(Box<Self>),



    /// [`Self::get_long`] / [`Self::get_temp`] + [`LazyRegex::get`] + [`regex::Regex::captures`] + [`RegexExpansion::expand`].
    RegexExpansion {
        /** The value to match with. */ value    : Box<Self>,
        /** The [`LazyRegex`].       */ regex    : Box<LazyRegex>,
        /** The [`RegexExpansion`].  */ expansion: Box<RegexExpansion>,
    },



    /// [`HttpClient::do_long`] / [`HttpClient::do_temp`].
    ///
    /// PLEASE note that before using this, [`Action::AcquireThreadLock`] should be used.
    /// # Panics
    /// If [`tokio::runtime::Handle::block_on`] panics, that panic is propagated.
    #[cfg(feature = "http")]
    HttpRequest {
        /// The [`HttpRequestSource`].
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        request: Box<HttpRequestSource>,
        /// The [`HttpResponseExtractor`].
        response: Box<HttpResponseExtractor>,
    },



    /// Read and return or create a [`CacheClient`] entry.
    ///
    /// PLEASE note that before using this, [`Action::AcquireThreadLock`] should be used.
    /// # Panics
    /// If [`tokio::runtime::Handle::block_on`] panics, that panic is propagated.
    #[cfg(feature = "cache")]
    Cache {
        /** The subject. */ subject: Box<Self>,
        /** The key.     */ key    : Box<Self>,
        /** The value.   */ value  : Box<Self>,
    },

    // Function/Extern

    /// Uses a [`Self`] from [`Cleaner::functions`].
    Function(Box<FunctionCall>),
    /// Uses a [`Self`] from [`FunctionArgs`].
    FunctionArg(Box<StringSource>),
    /// Calls the contained function and returns what it does.
    #[suitable(never)]
    #[serde(skip)]
    Extern {
        /** The [`StringSourceExternLong`]. */ long: StringSourceExternLong,
        /** The [`StringSourceExternTemp`]. */ temp: StringSourceExternTemp,
    },
}

impl FromStr for StringSource {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.into())
    }
}

impl From<&str> for StringSource {
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<String> for StringSource {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}

impl From<Box<str>> for StringSource {
    fn from(value: Box<str>) -> Self {
        Self::String(value)
    }
}

impl From<UrlPart> for StringSource {
    fn from(value: UrlPart) -> Self {
        Self::Part(value)
    }
}

impl Serialize for StringSource {
    fn serialize<S: serde::ser::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::None      => serializer.serialize_none(),
            Self::String(x) => serializer.serialize_str(x),
            _ => StringSource::serialize(self, serializer),
        }
    }
}

impl<'de> Deserialize<'de> for StringSource {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;

        impl<'de> serde::de::Visitor<'de> for V {
            type Value = StringSource;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
                f.write_str("a str, string, map, none, unit, or map")
            }

            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Self::Value, E> {
                Ok(Self::Value::String(s.into()))
            }

            fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Self::Value::String(value.into()))
            }

            fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(Self::Value::None)
            }

            fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(Self::Value::None)
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                Self::Value::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }

        deserializer.deserialize_any(V)
    }
}

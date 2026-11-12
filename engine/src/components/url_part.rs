//! [`UrlPart`].

use std::ops::Bound;

use crate::prelude::*;

/// A common API for getting various parts of [`BetterUrl`]s.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub enum UrlPart {
    /** [`BetterUrl::as_str`].       */ Whole,

    /** [`BetterUrl::scheme_str`].   */ Scheme,

    /** [`BetterUrl::userinfo_str`]. */ Userinfo,
    /** [`BetterUrl::username_str`]. */ Username,
    /** [`BetterUrl::password_str`]. */ Password,



    /** [`BetterUrl::host_str`].     */ Host,

    /** [`BetterUrl::domain_prefix_str`]. */ DomainPrefix,
    /** [`BetterUrl::domain_middle_str`]. */ DomainMiddle,
    /** [`BetterUrl::domain_suffix_str`]. */ DomainSuffix,
    /** [`BetterUrl::domain_origin_str`]. */ DomainOrigin,
    /** [`BetterUrl::domain_labels_str`]. */ DomainLabels,
    /** [`BetterUrl::domain_normal_str`]. */ DomainNormal,



    /** [`BetterUrl::domain_segment_str`].        */ DomainSegment(i32),
    /** [`BetterUrl::domain_prefix_segment_str`]. */ DomainPrefixSegment(i32),
    /** [`BetterUrl::domain_suffix_segment_str`]. */ DomainSuffixSegment(i32),
    /** [`BetterUrl::domain_origin_segment_str`]. */ DomainOriginSegment(i32),
    /** [`BetterUrl::domain_normal_segment_str`]. */ DomainNormalSegment(i32),

    /// [`BetterUrl::domain_range_str`].
    DomainSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] end  : Bound<i32>,
    },
    /// [`BetterUrl::domain_prefix_range_str`].
    DomainPrefixSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] end  : Bound<i32>,
    },
    /// [`BetterUrl::domain_suffix_range_str`].
    DomainSuffixSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] end  : Bound<i32>,
    },
    /// [`BetterUrl::domain_origin_range_str`].
    DomainOriginSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] end  : Bound<i32>,
    },
    /// [`BetterUrl::domain_normal_range_str`].
    DomainNormalSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] end  : Bound<i32>,
    },



    /** [`BetterUrl::port_str`]. */ Port,



    /** [`BetterUrl::path_str`].                                     */ Path,
    /** [`BetterUrl::path_segment`] + [`PathSegment::lossy_decode`]. */ PathSegment   (i32),
    /** [`BetterUrl::path_segment_str`].                             */ RawPathSegment(i32),

    /// [`BetterUrl::path_segment_range_str`].
    RawPathSegmentRange {
        /// The start of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] start: Bound<i32>,
        /// The end of the range.
        ///
        /// Defaults to [`Bound::Unbounded`].
        #[serde(default = "unbounded", skip_serializing_if = "is_unbounded")] end  : Bound<i32>,
    },

    /** [`BetterUrl::query_str`]. */ Query,

    /// [`BetterUrl::query_param`] + [`QuerySegment::into_value`] + [`MaybeQueryValue::lossy_decode`].
    ///
    /// [`Serialize`]s and [`Deserialize`]s the same as [`QueryParamSelector`], but contains its fields directly to allow [`Self`] to be 24 bytes instead of 32.
    #[serde(serialize_with = "serialize_as_query_param_selector", deserialize_with = "deserialize_as_query_param_selector")]
    QueryParam {
        /** [`QueryParamSelector::name`].  */ name : Box<str>,
        /** [`QueryParamSelector::index`]. */ index: i32,
    },
    /// [`BetterUrl::query_param`] + [`QuerySegment::into_value`] + [`MaybeQueryValue::into_inner`].
    ///
    /// [`Serialize`]s and [`Deserialize`]s the same as [`QueryParamSelector`], but contains its fields directly to allow [`Self`] to be 24 bytes instead of 32.
    #[serde(serialize_with = "serialize_as_query_param_selector", deserialize_with = "deserialize_as_query_param_selector")]
    RawQueryParam {
        /** [`QueryParamSelector::name`].  */ name : Box<str>,
        /** [`QueryParamSelector::index`]. */ index: i32,
    },

    /** [`BetterUrl::fragment_str`].                                                                                            */ Fragment,
    /// [`BetterUrl::fragment_query_param`] + [`FragmentQuerySegment::into_value`] + [`MaybeFragmentQueryValue::lossy_decode`].
    ///
    /// [`Serialize`]s and [`Deserialize`]s the same as [`QueryParamSelector`], but contains its fields directly to allow [`Self`] to be 24 bytes instead of 32.
    #[serde(serialize_with = "serialize_as_query_param_selector", deserialize_with = "deserialize_as_query_param_selector")]
    FragmentParam {
        /** [`QueryParamSelector::name`].  */ name : Box<str>,
        /** [`QueryParamSelector::index`]. */ index: i32,
    },
    /// [`BetterUrl::fragment_query_param`] + [`FragmentQuerySegment::into_value`] + [`MaybeFragmentQueryValue::into_inner`].
    ///
    /// [`Serialize`]s and [`Deserialize`]s the same as [`QueryParamSelector`], but contains its fields directly to allow [`Self`] to be 24 bytes instead of 32.
    #[serde(serialize_with = "serialize_as_query_param_selector", deserialize_with = "deserialize_as_query_param_selector")]
    RawFragmentParam {
        /** [`QueryParamSelector::name`].  */ name : Box<str>,
        /** [`QueryParamSelector::index`]. */ index: i32,
    },
}

/// Simulates [`QueryParamSelector::serialize`].
fn serialize_as_query_param_selector<S: Serializer>(name: &str, index: &i32, serializer: S) -> Result<S::Ok, S::Error> {
    match *index {
        0 => name.serialize(serializer),
        _ => {
            let mut x = serializer.serialize_struct("QueryParamSelector", 2)?;

            x.serialize_field("name" , name )?;
            x.serialize_field("index", index)?;

            x.end()
        },
    }
}

/// Simulates [`QueryParamSelector::deserialize`].
fn deserialize_as_query_param_selector<'de, D: Deserializer<'de>>(deserializer: D) -> Result<(Box<str>, i32), D::Error> {
    let QueryParamSelector {name, index} = Deserialize::deserialize(deserializer)?;

    Ok((name, index))
}

impl UrlPart {
    /// [`Self::get`], replacing [`None`] with the error [`UrlPartNotFound`].
    /// # Errors
    /// If [`UrlPart::get`] returns [`None`], returns the error [`UrlPartNotFound`].
    #[inline]
    pub fn get_some<'temp>(&self, url: &'temp BetterUrl) -> Result<Cow<'temp, str>, UrlPartNotFound> {
        self.get(url).ok_or(UrlPartNotFound)
    }

    /// Gets the value.
    pub fn get<'temp>(&self, url: &'temp BetterUrl) -> Option<Cow<'temp, str>> {
        Some(match self {
            Self::Whole => url.as_str().into(),

            Self::Scheme => url.scheme_str().into(),

            Self::Userinfo => url.userinfo_str().into(),
            Self::Username => url.username_str().into(),
            Self::Password => url.password_str().into(),

            Self::Host => url.host_str()?.into(),

            Self::DomainPrefix => url.domain_prefix_str()?.into(),
            Self::DomainMiddle => url.domain_middle_str()?.into(),
            Self::DomainSuffix => url.domain_suffix_str()?.into(),
            Self::DomainOrigin => url.domain_origin_str()?.into(),
            Self::DomainLabels => url.domain_labels_str()?.into(),
            Self::DomainNormal => url.domain_normal_str()?.into(),

            Self::DomainSegment      (index) => url.domain_segment_str       (*index as isize)?.into(),
            Self::DomainPrefixSegment(index) => url.domain_prefix_segment_str(*index as isize)?.into(),
            Self::DomainSuffixSegment(index) => url.domain_suffix_segment_str(*index as isize)?.into(),
            Self::DomainOriginSegment(index) => url.domain_origin_segment_str(*index as isize)?.into(),
            Self::DomainNormalSegment(index) => url.domain_normal_segment_str(*index as isize)?.into(),

            Self::DomainSegmentRange       {start, end} => url.domain_range_str       ((start.map(|x| x as isize), end.map(|x| x as isize)))?.into(),
            Self::DomainPrefixSegmentRange {start, end} => url.domain_prefix_range_str((start.map(|x| x as isize), end.map(|x| x as isize)))?.into(),
            Self::DomainSuffixSegmentRange {start, end} => url.domain_suffix_range_str((start.map(|x| x as isize), end.map(|x| x as isize)))?.into(),
            Self::DomainOriginSegmentRange {start, end} => url.domain_origin_range_str((start.map(|x| x as isize), end.map(|x| x as isize)))?.into(),
            Self::DomainNormalSegmentRange {start, end} => url.domain_normal_range_str((start.map(|x| x as isize), end.map(|x| x as isize)))?.into(),

            Self::Port => url.port_str()?.into(),

            Self::Path                             => url.path_str              (                ).into        (),
            Self::PathSegment         (index     ) => url.path_segment          (*index as isize)?.lossy_decode(),
            Self::RawPathSegment      (index     ) => url.path_segment_str      (*index as isize)?.into        (),
            Self::RawPathSegmentRange {start, end} => url.path_segment_range_str((start.map(|x| x as isize), end.map(|x| x as isize)))?.into(),

            Self::Query                      => url.query_str()?.into(),
            Self::QueryParam   {name, index} => url.query_param(name, *index as isize)?.into_value().lossy_decode()?,
            Self::RawQueryParam{name, index} => url.query_param(name, *index as isize)?.into_value().into_inner  ()?,

            Self::Fragment                      => url.fragment_str()?.into(),
            Self::FragmentParam   {name, index} => url.fragment_query_param(name, *index as isize)?.into_value().lossy_decode()?,
            Self::RawFragmentParam{name, index} => url.fragment_query_param(name, *index as isize)?.into_value().into_inner  ()?,
        })
    }
}

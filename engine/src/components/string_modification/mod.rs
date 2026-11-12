//! [`StringModification`].

#[expect(unused_imports, reason = "Used in a doc comment.")]
use regex::Regex;

use crate::prelude::*;

mod apply_temp;
mod apply_long;

/// Modify a string.
///
/// Defaults to [`Self::None`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, Suitability)]
#[serde(deny_unknown_fields)]
pub enum StringModification {
    /// Do nothing.
    ///
    /// The default.
    #[default]
    None,



    /// [`ExplicitError`].
    Error(Box<str>),
    /// Ignore but don't revert errors.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    /// let mut value = Some("abc".into());
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"IgnoreError": {"All": ["Uppercase", {"Error": "..."}]}}"#).unwrap();
    ///
    /// assert!(sm.apply_temp(&ts, None, &mut value).unwrap());
    ///
    /// assert_eq!(value, Some("ABC".into()));
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"IgnoreError": {"Error": "..."}}"#).unwrap();
    ///
    /// // Can't tell if an error made a change that wasn't reverted, so errors always return true.
    /// assert!(sm.apply_temp(&ts, None, &mut value).unwrap());
    /// ```
    IgnoreError(Box<Self>),
    /// Revert but don't ignore errors.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    /// let mut value = Some("abc".into());
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"RevertError": {"All": ["Uppercase", {"Error": "..."}]}}"#).unwrap();
    ///
    /// // Errors aren't ignored.
    /// sm.apply_temp(&ts, None, &mut value).unwrap_err();
    ///
    /// assert_eq!(value, Some("abc".into()));
    /// ```
    RevertError(Box<Self>),
    /// Revert and ignore errors.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    /// let mut value = Some("abc".into());
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"RevertAndIgnoreError": {"All": ["Uppercase", {"Error": "..."}]}}"#).unwrap();
    ///
    /// // Because errors are reverted, they always return false.
    /// assert!(!sm.apply_temp(&ts, None, &mut value).unwrap());
    ///
    /// assert_eq!(value, Some("abc".into()));
    /// ```
    RevertAndIgnoreError(Box<Self>),
    /// [`Self::TryElse::try`] or [`Self::TryElse::else`] if it returns [`Err`].
    TryElse {
        /** The try.  */ r#try : Box<Self>,
        /** The else. */ r#else: Box<Self>,
    },
    /// All contained [`Self`]s, stopping on the first [`Err`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    /// let mut value = Some("abc".into());
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"All": ["Uppercase", {"Error": "..."}, "Lowercase"]}"#).unwrap();
    ///
    /// sm.apply_temp(&ts, None, &mut value).unwrap_err();
    ///
    /// assert_eq!(value, Some("ABC".into()));
    /// ```
    All(Vec<Self>),
    /// [`Self::All`] but stops after the first [`Ok`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    ///
    /// let mut value = Some("abc".into());
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"FirstNotError": ["None"]}"#).unwrap();
    ///
    /// assert!(!sm.apply_temp(&ts, None, &mut value).unwrap());
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"FirstNotError": [{"Error": "..."}, "None"]}"#).unwrap();
    ///
    /// // Can't tell if an error made a change that wasn't reverted, so errors always return true.
    /// assert!(sm.apply_temp(&ts, None, &mut value).unwrap());
    ///
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"FirstNotError": [{"Error": "..."}, {"Error": "..."}]}"#).unwrap();
    ///
    /// sm.apply_temp(&ts, None, &mut value).unwrap_err();
    /// ```
    FirstNotError(Vec<Self>),



    /// Only apply the [`Self`] if the string is [`Some`].
    IfSome(Box<Self>),
    /// If [`Self::IfMatches::matcher`] then [`Self::IfMatches::then`], else [`Self::IfMatches::else`].
    IfMatches {
        /// The [`StringMatcher`].
        matcher: Box<StringMatcher>,
        /// The then.
        then: Box<Self>,
        /// The else.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        r#else: Box<Self>,
    },
    /// Use [`Self::StringMap::map`]'s [`Self`] for [`Self::StringMap::value`], or [`Self::StringMap::else`] if not found.
    StringMap {
        /// The [`StringSource`].
        value: Box<StringSource>,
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
    /// Use [`Self::PartMap::map`]'s [`Self`] for [`Self::PartMap::part`], or [`Self::PartMap::else`] if not found.
    PartMap {
        /// The [`UrlPart`].
        part: Box<UrlPart>,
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



    /// Sets the string to the specified value.
    Set(StringSource),

    /// Appends the specified value.
    Append(StringSource),
    /// Prepends the specified value.
    Prepend(StringSource),

    /// [`str::to_lowercase`].
    Lowercase,
    /// [`str::to_uppercase`].
    Uppercase,



    /// Removes the specified prefix.
    StripPrefix(StringSource),
    /// Removes the specified suffix.
    StripSuffix(StringSource),

    /// [`Self::StripPrefix`], ignoring missing prefixes.
    TrimPrefix(StringSource),
    /// [`Self::StripSuffix`], ignoring missing suffixes.
    TrimSuffix(StringSource),



    /// Keep everything before the first instance of the value.
    KeepBefore(StringSource),
    /// Remove everything after the first instance of the value.
    StripAfter(StringSource),
    /// Remove everything before the first instance of the value.
    StripBefore(StringSource),
    /// Keep everything before the first instance of the value.
    KeepAfter(StringSource),

    /// Keep everything before the last instance of the value.
    StripBeforeLast(StringSource),
    /// Remove everything after the last instance of the value.
    StripAfterLast(StringSource),
    /// Remove everything before the last instance of the value.
    KeepBeforeLast(StringSource),
    /// Keep everything before the last instance of the value.
    KeepAfterLast(StringSource),



    /// If found, keep everything before the first instance of the value.
    TrimBefore(StringSource),
    /// If found, remove everything after the first instance of the value.
    TrimAfter(StringSource),
    /// If found, remove everything before the first instance of the value.
    KeepTrimBefore(StringSource),
    /// If found, keep everything before the first instance of the value.
    KeepTrimAfter(StringSource),

    /// If found, keep everything before the last instance of the value.
    TrimBeforeLast(StringSource),
    /// If found, remove everything after the last instance of the value.
    TrimAfterLast(StringSource),
    /// If found, remove everything before the last instance of the value.
    KeepTrimBeforeLast(StringSource),
    /// If found, keep everything before the last instance of the value.
    KeepTrimAfterLast(StringSource),



    /// Replace at most [`Self::Replacen::count`] instances of [`Self::Replacen::find`] with [`Self::Replacen::replace`].
    Replacen {
        /** The find.    */ find   : Box<StringSource>,
        /** The replace. */ replace: Box<StringSource>,
        /** The count.   */ count  : usize,
    },
    /// Replace all instances of [`Self::ReplaceAll::find`] with [`Self::ReplaceAll::replace`].
    ReplaceAll {
        /** The find.    */ find   : Box<StringSource>,
        /** The replace. */ replace: Box<StringSource>,
    },



    /** [`get_js_string`].      */ GetJsString,
    /** [`unescape_html`].      */ UnescapeHtml,
    /** [`get_html_attribute`]. */ GetHtmlAttribute(StringSource),



    /// Calls [`Regex::find`] and retains its value.
    RegexFind(Box<LazyRegex>),
    /// [`Regex::captures`] + [`RegexExpansion::expand`].
    RegexExpansion {
        /** The [`LazyRegex`].      */ regex    : Box<LazyRegex>,
        /** The [`RegexExpansion`]. */ expansion: Box<RegexExpansion>,
    },
    /// [`Regex::replace`].
    RegexReplaceOne {
        /** The [`LazyRegex`]. */ regex  : Box<LazyRegex>,
        /** The format string. */ replace: StringSource,
    },
    /// [`Regex::replace_all`].
    RegexReplaceAll {
        /** The [`LazyRegex`]. */ regex  : Box<LazyRegex>,
        /** The format string. */ replace: StringSource,
    },
    /// [`Regex::replacen`].
    RegexReplacen {
        /** The [`LazyRegex`]  */ regex  : Box<LazyRegex>,
        /** The format string. */ replace: StringSource,
        /** The cout.          */ count  : usize,
    },



    /// Parses the subject as JSON, uses [`serde_json::Value::pointer_mut`], and takes the pointed to [`String`].
    ///
    /// When extracting values from javascript, it's often faster to find the start of the desired string and use [`Self::GetJsString`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    /// let mut value = Some(r#"{"a": [1, "a", 2, "b"]}"#.into());
    ///
    /// let sm = serde_json::from_str::<StringModification>(r#"{"JsonPointer": "/a/1"}"#).unwrap();
    ///
    /// assert!(sm.apply_temp(&ts, None, &mut value).unwrap());
    ///
    /// assert_eq!(value, Some("a".into()));
    /// ```
    JsonPointer(StringSource),



    /** [`better_url::util::encode_query_part`].       */ EncodeQueryPart,
    /** [`better_url::util::lossy_decode_query_part`]. */ LossyDecodeQueryPart,
    /** [`better_url::util::lossy_percent_decode`].    */ LossyPercentDecode,



    /// Base64 encodes the string.
    Base64Encode(#[serde(default, skip_serializing_if = "is_default")] Base64Config),
    /// Base64 decodes the string.
    Base64Decode(#[serde(default, skip_serializing_if = "is_default")] Base64Config),



    /// [`BetterUrl::new`] + [`UrlPart::get`].
    ExtractPart(UrlPart),

    // Function/Extern

    /// Uses a [`Self`] from [`Cleaner::functions`].
    Function(Box<FunctionCall>),
    /// Uses a [`Self`] from [`FunctionArgs`].
    FunctionArg(StringSource),
    /// Calls the contained function.
    #[suitable(never)]
    #[serde(skip)]
    Extern {
        /** The [`StringModificationExternTemp`]. */ temp: StringModificationExternTemp,
        /** The [`StringModificationExternLong`]. */ long: StringModificationExternLong,
    },
}

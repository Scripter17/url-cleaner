//! [`StringMatcher`].

#[expect(unused_imports, reason = "Used in docs.")]
use regex::Regex;

use crate::prelude::*;

/// Match a string.
///
/// Defaults to [`Self::Never`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub enum StringMatcher {
    /// [`true`].
    Always,
    /// [`false`].
    ///
    /// The default.
    #[default]
    Never,
    /// [`ExplicitError`].
    Error(Box<str>),

    // Logic

    /// If [`Self::If::if`] then [`Self::If::then`], else [`Self::If::else`].
    If {
        /// The if.
        r#if: Box<Self>,
        /// The then.
        then: Box<Self>,
        /// The else.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        r#else: Box<Self>,
    },

    /** Not. */ Not(Box<Self>),
    /** All. */ All(Vec<Self>),
    /** Any. */ Any(Vec<Self>),

    // Error handling

    /** Map [`Err`] to [`true`].  */ ErrorToSatisfied  (Box<Self>),
    /** Map [`Err`] to [`false`]. */ ErrorToUnsatisfied(Box<Self>),

    /// [`Self::TryElse::try`] or [`Self::TryElse::else`] if it returns an error.
    TryElse {
        /** The try.  */ r#try : Box<Self>,
        /** The else. */ r#else: Box<Self>,
    },
    /// The first [`Self`] to return [`Ok`].
    FirstNotError(Vec<Self>),

    // Equality

    /// [`StringSource::get_temp`] + [`PartialEq::eq`].
    Is(StringSource),
    /// [`SetSource::get`] + [`Set::contains`].
    IsInSet(SetSource),

    // Containment

    /// [`StringSource::get_temp`] + [`str::starts_with`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts, "https://example.com");
    ///
    /// assert!( StringMatcher::StartsWith(   "abc"      .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::StartsWith(      "def"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::StartsWith(   "abcdefghi".into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::StartsWith("123abcdef"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// ```
    StartsWith(StringSource),
    /// [`StringSource::get_temp`] + [`str::ends_with`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts, "https://example.com");
    ///
    /// assert!(!StringMatcher::EndsWith(   "abc"      .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!( StringMatcher::EndsWith(      "def"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::EndsWith(   "abcdefghi".into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::EndsWith("123abcdef"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// ```
    EndsWith(StringSource),
    /// [`StringSource::get_temp`] + [`StringLocation::check`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts, "https://example.com");
    ///
    /// assert!( StringMatcher::Contains { substr:    "abc"      .into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// assert!( StringMatcher::Contains { substr:       "def"   .into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::Contains { substr:    "abcdefghi".into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::Contains { substr: "123abcdef"   .into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// ```
    Contains {
        /// The [`StringSource`].
        substr: StringSource,
        /// The [`StringLocation`].
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        at: StringLocation,
    },

    /// [`StringSource::get_temp`] + [`str::starts_with`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts, "https://example.com");
    ///
    /// assert!(!StringMatcher::IsPrefixOf(   "abc"      .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::IsPrefixOf(      "def"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!( StringMatcher::IsPrefixOf(   "abcdefghi".into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::IsPrefixOf("123abcdef"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// ```
    IsPrefixOf(StringSource),
    /// [`StringSource::get_temp`] + [`str::ends_with`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts, "https://example.com");
    ///
    /// assert!(!StringMatcher::IsSuffixOf(   "abc"      .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::IsSuffixOf(      "def"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::IsSuffixOf(   "abcdefghi".into()).check(&ts, None, Some("abcdef")).unwrap());
    /// assert!( StringMatcher::IsSuffixOf("123abcdef"   .into()).check(&ts, None, Some("abcdef")).unwrap());
    /// ```
    IsSuffixOf(StringSource),
    /// Inverse of [`Self::Contains`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts, "https://example.com");
    ///
    /// assert!(!StringMatcher::IsContainedIn { container:    "abc"      .into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// assert!(!StringMatcher::IsContainedIn { container:       "def"   .into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// assert!( StringMatcher::IsContainedIn { container:    "abcdefghi".into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// assert!( StringMatcher::IsContainedIn { container: "123abcdef"   .into(), at: StringLocation::Anywhere }.check(&ts, None, Some("abcdef")).unwrap());
    /// ```
    IsContainedIn {
        /// The [`StringSource`].
        container: StringSource,
        /// The [`StringLocation`].
        ///
        /// Defaults to [`StringLocation::Anywhere`].
        #[serde(default, skip_serializing_if = "is_default")]
        at: StringLocation,
    },

    // Char matching

    /// [`str::is_ascii`].
    /// # Errors
    /// If the subject is [`None`], returns the error [`SubjectIsNone`].
    IsAscii,

    /** If all of the [`char`]s [`char::is_alphabetic`].         */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAlphabetic,
    /** If all of the [`char`]s [`char::is_alphanumeric`].       */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAlphanumeric,
    /** If all of the [`char`]s [`char::is_ascii_alphabetic`].   */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiAlphabetic,
    /** If all of the [`char`]s [`char::is_ascii_alphanumeric`]. */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiAlphanumeric,
    /** If all of the [`char`]s [`char::is_ascii_control`].      */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiControl,
    /** If all of the [`char`]s [`char::is_ascii_digit`].        */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiDigit,
    /** If all of the [`char`]s [`char::is_ascii_graphic`].      */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiGraphic,
    /** If all of the [`char`]s [`char::is_ascii_hexdigit`].     */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiHexdigit,
    /** If all of the [`char`]s [`char::is_ascii_lowercase`].    */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiLowercase,
    /** If all of the [`char`]s [`char::is_ascii_octdigit`].     */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiOctdigit,
    /** If all of the [`char`]s [`char::is_ascii_punctuation`].  */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiPunctuation,
    /** If all of the [`char`]s [`char::is_ascii_uppercase`].    */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiUppercase,
    /** If all of the [`char`]s [`char::is_ascii_whitespace`].   */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllAsciiWhitespace,
    /** If all of the [`char`]s [`char::is_control`].            */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllControl,
    /** If all of the [`char`]s [`char::is_digit`].              */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllDigit(Radix),
    /** If all of the [`char`]s [`char::is_lowercase`].          */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllLowercase,
    /** If all of the [`char`]s [`char::is_numeric`].            */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllNumeric,
    /** If all of the [`char`]s [`char::is_uppercase`].          */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllUppercase,
    /** If all of the [`char`]s [`char::is_whitespace`].         */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllWhitespace,
    /** If all of the [`char`]s are in the [`FxHashSet`].        */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AllInSet(FxHashSet<char>),

    /** If any of the [`char`]s [`char::is_alphabetic`].         */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAlphabetic,
    /** If any of the [`char`]s [`char::is_alphanumeric`].       */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAlphanumeric,
    /** If any of the [`char`]s [`char::is_ascii_alphabetic`].   */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiAlphabetic,
    /** If any of the [`char`]s [`char::is_ascii_alphanumeric`]. */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiAlphanumeric,
    /** If any of the [`char`]s [`char::is_ascii_control`].      */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiControl,
    /** If any of the [`char`]s [`char::is_ascii_digit`].        */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiDigit,
    /** If any of the [`char`]s [`char::is_ascii_graphic`].      */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiGraphic,
    /** If any of the [`char`]s [`char::is_ascii_hexdigit`].     */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiHexdigit,
    /** If any of the [`char`]s [`char::is_ascii_lowercase`].    */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiLowercase,
    /** If any of the [`char`]s [`char::is_ascii_octdigit`].     */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiOctdigit,
    /** If any of the [`char`]s [`char::is_ascii_punctuation`].  */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiPunctuation,
    /** If any of the [`char`]s [`char::is_ascii_uppercase`].    */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiUppercase,
    /** If any of the [`char`]s [`char::is_ascii_whitespace`].   */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyAsciiWhitespace,
    /** If any of the [`char`]s [`char::is_control`].            */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyControl,
    /** If any of the [`char`]s [`char::is_digit`].              */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyDigit(Radix),
    /** If any of the [`char`]s [`char::is_lowercase`].          */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyLowercase,
    /** If any of the [`char`]s [`char::is_numeric`].            */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyNumeric,
    /** If any of the [`char`]s [`char::is_uppercase`].          */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyUppercase,
    /** If any of the [`char`]s [`char::is_whitespace`].         */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyWhitespace,
    /** If any of the [`char`]s are in the [`FxHashSet`].        */ /** # Errors */ /** If the subject is [`None`], returns the error [`SubjectIsNone`]. */ AnyInSet(FxHashSet<char>),

    // Other

    /// Satisfied if the length of the string is the specified value.
    LengthIs(usize),

    /// [`StringModification::apply_temp`] + [`Self::check`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    ///
    /// assert!( StringMatcher::Modified { modification: Box::new(StringModification::Uppercase), matcher: Box::new(StringMatcher::AllAsciiUppercase) }.check(&ts, None, Some("abc")).unwrap());
    /// assert!(!StringMatcher::Modified { modification: Box::new(StringModification::Uppercase), matcher: Box::new(StringMatcher::AllAsciiUppercase) }.check(&ts, None, Some("123")).unwrap());
    ///          StringMatcher::Modified { modification: Box::new(StringModification::Uppercase), matcher: Box::new(StringMatcher::IsNone           ) }.check(&ts, None, None       ).unwrap_err();
    /// ```
    Modified {
        /** The [`StringModification`]. */ modification: Box<StringModification>,
        /** The [`Self`].               */ matcher     : Box<Self>,
    },

    /// [`Option::is_some`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    ///
    /// assert!( StringMatcher::IsSome.check(&ts, None, Some("abc")).unwrap());
    /// assert!(!StringMatcher::IsSome.check(&ts, None, None       ).unwrap());
    /// ```
    IsSome,
    /// [`Option::is_none`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    ///
    /// assert!(!StringMatcher::IsNone.check(&ts, None, Some("abc")).unwrap());
    /// assert!( StringMatcher::IsNone.check(&ts, None, None       ).unwrap());
    /// ```
    IsNone,
    /// [`Option::is_some`] and [`Self::check`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    ///
    /// assert!(!StringMatcher::IsSomeAnd(Box::new(StringMatcher::AllAsciiDigit)).check(&ts, None, Some("abc")).unwrap());
    /// assert!( StringMatcher::IsSomeAnd(Box::new(StringMatcher::AllAsciiDigit)).check(&ts, None, Some("123")).unwrap());
    /// assert!(!StringMatcher::IsSomeAnd(Box::new(StringMatcher::AllAsciiDigit)).check(&ts, None, None       ).unwrap());
    /// ```
    IsSomeAnd(Box<Self>),
    /// [`Option::is_none`] or [`Self::check`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// doc_ts!(ts);
    ///
    /// assert!(!StringMatcher::IsNoneOr(Box::new(StringMatcher::AllAsciiDigit)).check(&ts, None, Some("abc")).unwrap());
    /// assert!( StringMatcher::IsNoneOr(Box::new(StringMatcher::AllAsciiDigit)).check(&ts, None, Some("123")).unwrap());
    /// assert!( StringMatcher::IsNoneOr(Box::new(StringMatcher::AllAsciiDigit)).check(&ts, None, None       ).unwrap());
    /// ```
    IsNoneOr(Box<Self>),

    // Glue

    /// [`Regex::is_match`].
    Regex(Box<LazyRegex>),

    // Function/Extern

    /// Uses a [`Self`] from [`Cleaner::functions`].
    Function(Box<FunctionCall>),
    /// Uses a [`Self`] from [`FunctionArgs`].
    FunctionArg(StringSource),
    /// [`StringMatcherExtern`].
    #[suitable(never)]
    #[serde(skip)]
    Extern(StringMatcherExtern),
}

impl From<RegexParts> for StringMatcher {
    fn from(value: RegexParts) -> Self {
        Self::Regex(Box::new(value.into()))
    }
}

impl From<LazyRegex> for StringMatcher {
    fn from(value: LazyRegex) -> Self {
        Self::Regex(Box::new(value))
    }
}

impl From<Box<LazyRegex>> for StringMatcher {
    fn from(value: Box<LazyRegex>) -> Self {
        Self::Regex(value)
    }
}

impl StringMatcher {
    /// Returns [`true`] if `value` satisfies `self`.
    /// # Errors
    /// See each variant of [`Self`] for when each variant returns an error.
    pub fn check<'job: 'long, 'long>(&'job self, ts: &TaskState<'job, 'long>, args: Option<&'job FunctionArgs>, value: Option<&str>) -> Result<bool, StringMatcherError> {
        Ok(match self {
            Self::Always => true,
            Self::Never => false,
            Self::Error(msg) => Err(ExplicitError(msg.clone()))?,

            // Logic.

            Self::IsSome             => value.is_some(),
            Self::IsNone             => value.is_none(),
            Self::IsSomeAnd(matcher) => value.is_some() && matcher.check(ts, args, value)?,
            Self::IsNoneOr (matcher) => value.is_none() || matcher.check(ts, args, value)?,

            Self::If {r#if, then, r#else} => if r#if.check(ts, args, value)? {r#then} else {r#else}.check(ts, args, value)?,
            Self::All(matchers) => matchers.iter().map(|matcher| matcher.check(ts, args, value)).collect::<Result<All, _>>()?.0,
            Self::Any(matchers) => matchers.iter().map(|matcher| matcher.check(ts, args, value)).collect::<Result<Any, _>>()?.0,
            Self::Not(matcher ) => !matcher.check(ts, args, value)?,

            // Error handling.

            Self::ErrorToSatisfied  (matcher) => matcher.check(ts, args, value).unwrap_or(true ),
            Self::ErrorToUnsatisfied(matcher) => matcher.check(ts, args, value).unwrap_or(false),
            Self::TryElse {r#try, r#else} => match r#try.check(ts, args, value) {
                Ok(x) => x,
                Err(try_error) => match r#else.check(ts, args, value) {
                    Ok(x) => x,
                    Err(else_error) => Err(TryElseError {try_error, else_error})?
                }
            },
            Self::FirstNotError(matchers) => {
                let mut errors = Vec::new();

                for matcher in matchers {
                    match matcher.check(ts, args, value) {
                        Ok (x) => return Ok(x),
                        Err(e) => errors.push(e)
                    }
                }

                Err(FirstNotErrorErrors(errors.into()))?
            },

            // Equality

            Self::Is     (check) => value == check.get_temp(ts, args)?.as_deref(),
            Self::IsInSet(set  ) => set.get_some(ts, args)??.contains(value),

            // Containment

            Self::StartsWith(prefix    ) => value.ok_or(SubjectIsNone)?.starts_with(&*prefix.get_some_temp(ts, args)??),
            Self::EndsWith  (suffix    ) => value.ok_or(SubjectIsNone)?.ends_with  (&*suffix.get_some_temp(ts, args)??),
            Self::Contains  {substr, at} => at.check(value.ok_or(SubjectIsNone)?,   & substr.get_some_temp(ts, args)??)?,

            Self::IsPrefixOf    (container    ) => container.get_some_temp(ts, args)??.starts_with(value.ok_or(SubjectIsNone)?),
            Self::IsSuffixOf    (container    ) => container.get_some_temp(ts, args)??.ends_with  (value.ok_or(SubjectIsNone)?),
            Self::IsContainedIn {container, at} => at.check(&container.get_some_temp(ts, args)??,  value.ok_or(SubjectIsNone)?)?,

            // Char matcher

            Self::IsAscii => value.ok_or(SubjectIsNone)?.is_ascii(),

            Self::AllAlphabetic         => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_alphabetic        (  )),
            Self::AllAlphanumeric       => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_alphanumeric      (  )),
            Self::AllAsciiAlphabetic    => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_alphabetic  (  )),
            Self::AllAsciiAlphanumeric  => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_alphanumeric(  )),
            Self::AllAsciiControl       => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_control     (  )),
            Self::AllAsciiDigit         => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_digit       (  )),
            Self::AllAsciiGraphic       => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_graphic     (  )),
            Self::AllAsciiHexdigit      => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_hexdigit    (  )),
            Self::AllAsciiLowercase     => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_lowercase   (  )),
            Self::AllAsciiOctdigit      => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_digit             ( 8)),
            Self::AllAsciiPunctuation   => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_punctuation (  )),
            Self::AllAsciiUppercase     => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_uppercase   (  )),
            Self::AllAsciiWhitespace    => value.ok_or(SubjectIsNone)?.bytes().all(|b| b.is_ascii_whitespace  (  )),
            Self::AllControl            => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_control           (  )),
            Self::AllDigit(r)           => value.ok_or(SubjectIsNone)?.bytes().all(|b| r.byte_is_digit        ( b)),
            Self::AllLowercase          => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_lowercase         (  )),
            Self::AllNumeric            => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_numeric           (  )),
            Self::AllUppercase          => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_uppercase         (  )),
            Self::AllWhitespace         => value.ok_or(SubjectIsNone)?.chars().all(|c| c.is_whitespace        (  )),
            Self::AllInSet(s)           => value.ok_or(SubjectIsNone)?.chars().all(|c| s.contains             (&c)),

            Self::AnyAlphabetic         => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_alphabetic        (  )),
            Self::AnyAlphanumeric       => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_alphanumeric      (  )),
            Self::AnyAsciiAlphabetic    => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_alphabetic  (  )),
            Self::AnyAsciiAlphanumeric  => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_alphanumeric(  )),
            Self::AnyAsciiControl       => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_control     (  )),
            Self::AnyAsciiDigit         => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_digit       (  )),
            Self::AnyAsciiGraphic       => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_graphic     (  )),
            Self::AnyAsciiHexdigit      => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_hexdigit    (  )),
            Self::AnyAsciiLowercase     => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_lowercase   (  )),
            Self::AnyAsciiOctdigit      => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_digit             ( 8)),
            Self::AnyAsciiPunctuation   => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_punctuation (  )),
            Self::AnyAsciiUppercase     => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_uppercase   (  )),
            Self::AnyAsciiWhitespace    => value.ok_or(SubjectIsNone)?.bytes().any(|b| b.is_ascii_whitespace  (  )),
            Self::AnyControl            => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_control           (  )),
            Self::AnyDigit(r)           => value.ok_or(SubjectIsNone)?.bytes().any(|b| r.byte_is_digit        ( b)),
            Self::AnyLowercase          => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_lowercase         (  )),
            Self::AnyNumeric            => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_numeric           (  )),
            Self::AnyUppercase          => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_uppercase         (  )),
            Self::AnyWhitespace         => value.ok_or(SubjectIsNone)?.chars().any(|c| c.is_whitespace        (  )),
            Self::AnyInSet(s)           => value.ok_or(SubjectIsNone)?.chars().any(|c| s.contains             (&c)),

            // Other

            Self::LengthIs(x) => value.ok_or(SubjectIsNone)?.len() == *x,

            Self::Modified {modification, matcher} => {
                let mut temp = value.map(Cow::Borrowed);
                modification.apply_temp(ts, args, &mut temp)?;
                matcher.check(ts, args, temp.as_deref())?
            },

            // Glue

            Self::Regex(regex) => regex.get()?.is_match(value.ok_or(SubjectIsNone)?),

            // Misc

            Self::Function   (call    ) => ts.job.cleaner.functions  .string_matchers.get(& call.name                     ).ok_or(FunctionNotFound   )?.check(ts, Some(&call.args), value)?,
            Self::FunctionArg(name    ) => args.ok_or(NotInFunction)?.string_matchers.get(&*name.get_some_temp(ts, args)??).ok_or(FunctionArgNotFound)?.check(ts, args            , value)?,
            Self::Extern     (function) => function(ts, args, value)?,
        })
    }
}

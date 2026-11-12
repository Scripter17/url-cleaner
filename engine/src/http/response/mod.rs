//! [`HttpResponseExtractor`].

use crate::prelude::*;

mod extract_temp;
mod extract_long;

/// How to turn an HTTP response into a string to use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub enum HttpResponseExtractor {
    /** If the status is 100-199, the inner [`Self`], otherwise [`HttpResponseExtractorError::Required1xx`]. */ Require1xx(Box<Self>),
    /** If the status is 200-299, the inner [`Self`], otherwise [`HttpResponseExtractorError::Required2xx`]. */ Require2xx(Box<Self>),
    /** If the status is 300-399, the inner [`Self`], otherwise [`HttpResponseExtractorError::Required3xx`]. */ Require3xx(Box<Self>),
    /** If the status is 400-499, the inner [`Self`], otherwise [`HttpResponseExtractorError::Required4xx`]. */ Require4xx(Box<Self>),
    /** If the status is 500-599, the inner [`Self`], otherwise [`HttpResponseExtractorError::Required5xx`]. */ Require5xx(Box<Self>),

    /// [`Self::TryElse::try`], or [`Self::TryElse::else`] if it returns [`Err`].
    TryElse {
        /** The try.  */ r#try : Box<Self>,
        /** The else. */ r#else: Box<Self>,
    },
    /// [`Self::NoneTo::handler`], or, if it's [`None`], [`Self::NoneTo::if_none`].
    NoneTo {
        /** The try.  */ handler: Box<Self>,
        /** The else. */ if_none: Box<Self>,
    },
    /// [`Self::Modified::handler`] + [`Self::Modified::modification`].
    Modified {
        /** The [`Self`].               */ handler     : Box<Self>,
        /** The [`StringModification`]. */ modification: StringModification,
    },

    /// The body.
    ///
    /// - At most [`Self::Body::size_limit`] bytes are read from the body and for at most [`Self::Body::time_limit`] seconds.
    ///
    ///   - If a new chunk is requested after the size limit is reached, returns the error [`HttpResponseExtractorError::SizeLimitReached`].
    ///
    ///   - If a new chunk is requested after the time limit is reached, returns the error [`HttpResponseExtractorError::TimeLimitReached`].
    Body {
        /// Reject new chunks after this many bytes have been read.
        ///
        /// Defaults to 8MiB.
        #[serde(default = "default_size_limit", skip_serializing_if = "is_default_size_limit")]
        size_limit: usize,
        /// Reject new chunks after this many seconds have elapsed.
        ///
        /// Defaults to 5.
        #[serde(default = "default_time_limit", skip_serializing_if = "is_default_time_limit")]
        time_limit: u16,
    },
    /// [`http::header::HeaderMap::get`].
    Header(StringSource),
    /// [`StringSource::get_long`] / [`StringSource::get_temp`].
    String(StringSource),
    /// [`UrlPart::get`].
    Part(UrlPart),

    /// Everything between the first found [`BodyExtractor::prefix`] and its [`BodyExtractor::suffix`], optionally including the prefix and/or suffix.
    ///
    /// - [`StringSource::get_temp`]s each [`BodyExtractor::prefix`] once, discarding [`None`]s.
    ///
    /// - The body is read into a buffer one chunk at a time, with the start of the buffer discarded as needed to keep memory usage low.
    ///
    /// - At most [`Self::ExtractFromBody::size_limit`] bytes are read from the body and for at most [`Self::ExtractFromBody::time_limit`] seconds.
    ///
    ///   - If a new chunk is requested after the size limit is reached, returns the error [`HttpResponseExtractorError::SizeLimitReached`].
    ///
    ///   - If a new chunk is requested after the time limit is reached, returns the error [`HttpResponseExtractorError::TimeLimitReached`].
    ExtractFromBody {
        /// The [`BodyExtractor`]s.
        extractors: Vec<BodyExtractor>,
        /// Reject new chunks after this many bytes have been read.
        ///
        /// Defaults to 8MiB.
        #[serde(default = "default_size_limit", skip_serializing_if = "is_default_size_limit")]
        size_limit: usize,
        /// Reject new chunks after this many seconds have elapsed.
        ///
        /// Defaults to 5.
        #[serde(default = "default_time_limit", skip_serializing_if = "is_default_time_limit")]
        time_limit: u16,
    },
}

/** Serde helper function. */ const fn default_size_limit   (         ) -> usize {8 * 1024 * 1024           }
/** Serde helper function. */ const fn is_default_size_limit(x: &usize) -> bool  {*x == default_size_limit()}

/** Serde helper function. */ const fn default_time_limit   (         ) -> u16  {5                         }
/** Serde helper function. */ const fn is_default_time_limit(x: &u16  ) -> bool {*x == default_time_limit()}

/// An HTTP body extractor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub struct BodyExtractor {
    /// The prefix to look for.
    ///
    /// If [`None`], this extractor is ignored.
    pub prefix      : StringSource,
    /// The suffix to look for.
    ///
    /// If [`None`], gets the rest of the body.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub suffix      : StringSource,
    /// If the prefix should be removed.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub strip_prefix: FlagSource,
    /// If the suffix should be removed.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub strip_suffix: FlagSource,
    /// The [`StringModification`] to apply to the extracted value.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub parser      : StringModification,
}

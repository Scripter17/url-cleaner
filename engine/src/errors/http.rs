//! HTTP.

use http::StatusCode;

use crate::prelude::*;

/// Returned when attempting to use HTTP in a [`Job`] without an [`HttpClient`].
#[derive(Debug, Error)]
#[error("Attempted to use HTTP in a Job without an HttpClient")]
pub struct NoHttpClient;



/// [`HttpClient::get`].
#[derive(Debug, Error)]
pub enum GetHttpClientError {
    /** [`ConnectorConfigError`]. */ #[error(transparent)] ConnectorConfigError(#[from] ConnectorConfigError),
}

/// [`ConnectorConfig::make`].
#[derive(Debug, Error)]
pub enum ConnectorConfigError {
    /** [`std::io::Error`].   */ #[error(transparent)] IoError         (#[from] std::io::Error  ),
    /** [`ProxyConfigError`]. */ #[error(transparent)] ProxyConfigError(#[from] ProxyConfigError),
    /** [`BindConfigError`].  */ #[error(transparent)] BindConfigError (#[from] BindConfigError ),
}

/// [`ProxyConfig::from_env`].
#[derive(Debug, Error)]
pub enum ProxyConfigError {
    /** [`InvalidEnvironmentVariable`]. */ #[error(transparent            )] InvalidEnvironmentVariable(#[from] InvalidEnvironmentVariable),
    /** [`http::uri::InvalidUri`].      */ #[error(transparent            )] InvalidUri                (#[from] http::uri::InvalidUri     ),
    /** Unknown proxy scheme.           */ #[error("Unknown proxy scheme.")] UnknownProxyScheme,
}

/// [`BindConfig::from_env`].
#[derive(Debug, Error)]
pub enum BindConfigError {
    /** [`InvalidEnvironmentVariable`]. */ #[error(transparent)] InvalidEnvironmentVariable(#[from] InvalidEnvironmentVariable),
    /** [`std::net::AddrParseError`].   */ #[error(transparent)] AddrParseError            (#[from] std::net::AddrParseError  ),
}

/// Invalid environment variable.
#[derive(Debug, Error)]
#[error("Invalid environment variable")]
pub struct InvalidEnvironmentVariable;



/// [`HttpClient::do_long`] / [`HttpClient::do_temp`].
#[derive(Debug, Error)]
pub enum DoHttpRequestError {
    /** [`GetHttpClientError`].                */ #[error(transparent)] GetHttpClientError        (#[from] GetHttpClientError               ),
    /** [`hyper_util::client::legacy::Error`]. */ #[error(transparent)] HyperUtilClientLegacyError(#[from] hyper_util::client::legacy::Error),
    /** [`StringSourceError`].                 */ #[error(transparent)] StringSourceError         (#[from] StringSourceError                ),
    /** [`HttpRequestSourceError`].            */ #[error(transparent)] HttpRequestSourceError    (#[from] HttpRequestSourceError           ),
    /** [`HttpResponseExtractorError`].          */ #[error(transparent)] HttpResponseExtractorError  (#[from] HttpResponseExtractorError         ),
}

/// [`HttpRequestSource::get`].
#[derive(Debug, Error)]
pub enum HttpRequestSourceError {
    /** [`http::Error`]                       */ #[error(transparent)] HttpError             (#[from] http::Error                     ),
    /** [`StringSourceError`].                */ #[error(transparent)] StringSourceError     (#[from] StringSourceError               ),
    /** [`StringNotFound`].                   */ #[error(transparent)] StringNotFound        (#[from] StringNotFound                  ),
    /** [`MapSourceError`].                   */ #[error(transparent)] MapSourceError        (#[from] MapSourceError                  ),
    /** [`http::method::InvalidMethod`].      */ #[error(transparent)] HttpInvalidMethod     (#[from] http::method::InvalidMethod     ),
    /** [`http::header::InvalidHeaderValue`]. */ #[error(transparent)] HttpInvalidHeaderValue(#[from] http::header::InvalidHeaderValue),
    /** [`http::header::InvalidHeaderName`].  */ #[error(transparent)] HttpInvalidHeaderName (#[from] http::header::InvalidHeaderName ),
}

/// [`HttpResponseExtractor::extract_long`] / [`HttpResponseExtractor::extract_temp`].
#[derive(Debug, Error)]
pub enum HttpResponseExtractorError {
    /** [`TryElseError`].            */ #[error(transparent)] TryElseError           (#[from] Box<TryElseError<Self>>   ),

    /** [`std::str::Utf8Error`].     */ #[error(transparent)] Utf8Error              (#[from] std::str::Utf8Error       ),
    /** [`StringSourceError`].       */ #[error(transparent)] StringSourceError      (#[from] StringSourceError         ),
    /** [`StringNotFound`].          */ #[error(transparent)] StringNotFound         (#[from] StringNotFound            ),
    /** [`FlagSourceError`].         */ #[error(transparent)] FlagSourceError        (#[from] FlagSourceError           ),
    /** [`StringModificationError`]. */ #[error(transparent)] StringModificationError(#[from] StringModificationError   ),

    /** Returned when a 1xx status code is required but got [`Self::Required1xx::0`]. */ #[error("A 1xx status code was required but got {0}.")] Required1xx(StatusCode),
    /** Returned when a 2xx status code is required but got [`Self::Required2xx::0`]. */ #[error("A 2xx status code was required but got {0}.")] Required2xx(StatusCode),
    /** Returned when a 3xx status code is required but got [`Self::Required3xx::0`]. */ #[error("A 3xx status code was required but got {0}.")] Required3xx(StatusCode),
    /** Returned when a 4xx status code is required but got [`Self::Required4xx::0`]. */ #[error("A 4xx status code was required but got {0}.")] Required4xx(StatusCode),
    /** Returned when a 5xx status code is required but got [`Self::Required5xx::0`]. */ #[error("A 5xx status code was required but got {0}.")] Required5xx(StatusCode),

    /** [`hyper::Error`]. */ #[error(transparent)] HyperError(#[from] hyper::Error),

    /// Returned when [`HttpResponseExtractor::ExtractFromBody::extractors`] has zero [`BodyExtractor::prefix`] return [`Some`].
    #[error("HttpResponseExtractor::ExtractFromBody::extractors had zero BodyExtractor::prefix return Some.")]
    NoSomeExtractors,
    /// Extractee not found.
    #[error("Extractee not found.")]
    ExtracteeNotFound,
    /// The size limit was reached.
    #[error("The size limit was reached.")]
    SizeLimitReached,
    /// The time limit was reached.
    #[error("The time limit was reached.")]
    TimeLimitReached,
}

impl From<TryElseError<Self>> for HttpResponseExtractorError {fn from(value: TryElseError<Self>) -> Self {Box::new(value).into()}}

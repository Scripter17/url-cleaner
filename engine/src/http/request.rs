//! [`HttpRequestSource`].

use crate::prelude::*;

/// The default headers added at the start of every [`HttpRequestSource::get`].
pub const DEFAULT_HEADERS: [(http::header::HeaderName, http::header::HeaderValue); 4] = [
    (http::header::HeaderName::from_static("user-agent"), http::header::HeaderValue::from_static("Firefox")),
    (http::header::HeaderName::from_static("sec-gpc"   ), http::header::HeaderValue::from_static("1"      )),
    (http::header::HeaderName::from_static("dnt"       ), http::header::HeaderValue::from_static("1"      )),
    (http::header::HeaderName::from_static("accept"    ), http::header::HeaderValue::from_static("*/*"    )),
];

/// The source of a [`hyper::Request`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Suitability)]
#[serde(deny_unknown_fields)]
pub struct HttpRequestSource {
    /// The URL to send the request to.
    ///
    /// Defaults to [`UrlPart::Whole`].
    #[serde(default = "get_default_url", skip_serializing_if = "is_default_url")]
    pub url: StringSource,
    /// The method to use.
    ///
    /// Defaults to `GET`.
    #[serde(default = "get_default_method", skip_serializing_if = "is_default_method")]
    pub method: StringSource,
    /// The headers to send that never change.
    ///
    /// [`Map::if_none`] is ignored.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub const_headers: MapSource,
    /// The headers to send that may change.
    ///
    /// Headers set to [`None`] are not sent.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dynamic_headers: FxHashMap<String, StringSource>,
    /// The body to send.
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub body: StringSource,
}

impl Default for HttpRequestSource {
    fn default() -> Self {
        Self {
            url            : get_default_url(),
            method         : get_default_method(),
            const_headers  : Default::default(),
            dynamic_headers: Default::default(),
            body           : Default::default(),
        }
    }
}

/** Serde helper. */ fn get_default_url   () -> StringSource {UrlPart::Whole.into()}
/** Serde helper. */ fn get_default_method() -> StringSource {"GET".into()         }

/** Serde helper. */ fn is_default_url   (value: &StringSource) -> bool {value == &get_default_url   ()}
/** Serde helper. */ fn is_default_method(value: &StringSource) -> bool {value == &get_default_method()}

impl HttpRequestSource {
    /// Get the [`hyper::Request`].
    /// # Errors
    /// See each variant of [`Self`] for details.
    #[expect(clippy::missing_panics_doc, reason = "Shouldn't be possible.")]
    pub fn get<'job: 'long, 'long>(&'job self, ts: &TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<hyper::Request<String>, HttpRequestSourceError> {
        let mut builder = hyper::Request::<()>::builder();

        let headers = builder.headers_mut().expect("???");

        for (name, value) in DEFAULT_HEADERS {
            headers.insert(name, value);
        }

        if let Some(map) = self.const_headers.get(ts, args)? {
            for (key, value) in map.map.iter() {
                headers.insert(key.parse::<http::header::HeaderName>()?, value.parse()?);
            }
        }

        for (key, value) in self.dynamic_headers.iter() {
            if let Some(value) = value.get_temp(ts, args)? {
                headers.insert(key.parse::<http::header::HeaderName>()?, value.parse()?);
            }
        }

        builder = builder.method(&*self.method.get_some_temp(ts, args)??);
        builder = builder.uri   (&*self.url   .get_some_temp(ts, args)??);

        Ok(builder.body(self.body.get_temp(ts, args)?.map_or(String::new(), Cow::into_owned))?)
    }
}

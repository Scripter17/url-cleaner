//! [`HttpClient`].

use std::sync::OnceLock;

use hyper_util::client::legacy::Client;

use crate::prelude::*;

/// An HTTP client.
#[derive(Debug, Clone, Default)]
pub struct HttpClient {
    /// The lazily created [`Client`].
    client: OnceLock<Client<Connector, String>>,
    /// The [`ConnectorConfig`].
    connector_config: ConnectorConfig,
}

impl HttpClient {
    /// Make a new [`Self`].
    pub fn new(connector_config: ConnectorConfig) -> Self {
        Self {
            client: OnceLock::new(),
            connector_config,
        }
    }

    /// [`HttpRequestSource::get`] + [`HttpResponseExtractor::extract_long`].
    /// # Errors
    /// If [`HttpRequestSource::get`] returns an error, that error is returned.
    ///
    /// If [`Client::request`] returns an error, that error is returned.
    ///
    /// If [`HttpResponseExtractor::extract_long`] returns an error, that error is returned.
    /// # Panics
    /// If [`tokio::runtime::Handle::block_on`] panics, that panic is propagated.
    pub fn do_long<'job: 'long, 'long>(&'job self, request: &'job HttpRequestSource, response: &'job HttpResponseExtractor, task_state: &TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Option<Cow<'long, str>>, DoHttpRequestError> {
        Ok(response.extract_long(task_state, args, &mut task_state.job.runtime_handle.block_on(self.get()?.request(request.get(task_state, args)?))?)?)
    }

    /// [`HttpRequestSource::get`] + [`HttpResponseExtractor::extract_temp`].
    /// # Errors
    /// If [`HttpRequestSource::get`] returns an error, that error is returned.
    ///
    /// If [`Client::request`] returns an error, that error is returned.
    ///
    /// If [`HttpResponseExtractor::extract_temp`] returns an error, that error is returned.
    /// # Panics
    /// If [`tokio::runtime::Handle::block_on`] panics, that panic is propagated.
    pub fn do_temp<'job: 'long, 'long: 'temp, 'temp>(&'job self, request: &'job HttpRequestSource, response: &'job HttpResponseExtractor, task_state: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Option<Cow<'temp, str>>, DoHttpRequestError> {
        Ok(response.extract_temp(task_state, args, &mut task_state.job.runtime_handle.block_on(self.get()?.request(request.get(task_state, args)?))?)?)
    }

    /// Gets the [`Client`], initializing if needed.
    /// # Errors
    /// If [`ConnectorConfig::make`] returns an error, that error is returned.
    pub fn get(&self) -> Result<&Client<Connector, String>, GetHttpClientError> {
        if let Some(client) = self.client.get() {
            Ok(client)
        } else {
            let client = Client::builder(hyper_util::rt::TokioExecutor::new()).build(self.connector_config.make()?);

            Ok(self.client.get_or_init(|| client))
        }
    }
}

impl From<ConnectorConfig> for HttpClient {
    fn from(value: ConnectorConfig) -> Self {
        Self::new(value)
    }
}

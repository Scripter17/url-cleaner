//! [`HttpResponseExtractor::extract_long`].

use std::task::Poll;

use futures_util::stream::StreamExt;
use hyper::body::Body;

use crate::prelude::*;

impl HttpResponseExtractor {
    /// Extract the response.
    /// # Errors
    /// See each variant of [`Self`] for details.
    /// # Panics
    /// If [`tokio::runtime::Handle::block_on`] panics, that panic is propagated.
    pub fn extract_long<'job: 'long, 'long>(&'job self, ts: &TaskState<'job, 'long>, args: Option<&'job FunctionArgs>, response: &mut http::Response<hyper::body::Incoming>) -> Result<Option<Cow<'long, str>>, HttpResponseExtractorError> {
        Ok(match self {
            Self::NoneTo {handler, if_none} => match handler.extract_long(ts, args, response)? {
                Some(x) => Some(x),
                None    => if_none.extract_long(ts, args, response)?,
            },
            Self::Modified {handler, modification} => {
                let mut ret = handler.extract_long(ts, args, response)?;
                modification.apply_long(ts, args, &mut ret)?;
                ret
            },
            Self::TryElse {r#try, r#else} => match r#try.extract_long(ts, args, response) {
                Ok(x) => x,
                Err(try_error) => match r#else.extract_long(ts, args, response) {
                    Ok(x) => x,
                    Err(else_error) => Err(TryElseError {try_error, else_error})?
                },
            },

            Self::Require1xx(handler) => if response.status().is_informational() {handler.extract_long(ts, args, response)?} else {Err(HttpResponseExtractorError::Required1xx(response.status()))?},
            Self::Require2xx(handler) => if response.status().is_success      () {handler.extract_long(ts, args, response)?} else {Err(HttpResponseExtractorError::Required2xx(response.status()))?},
            Self::Require3xx(handler) => if response.status().is_redirection  () {handler.extract_long(ts, args, response)?} else {Err(HttpResponseExtractorError::Required3xx(response.status()))?},
            Self::Require4xx(handler) => if response.status().is_client_error () {handler.extract_long(ts, args, response)?} else {Err(HttpResponseExtractorError::Required4xx(response.status()))?},
            Self::Require5xx(handler) => if response.status().is_server_error () {handler.extract_long(ts, args, response)?} else {Err(HttpResponseExtractorError::Required5xx(response.status()))?},

            Self::Body {size_limit, time_limit} => {
                let mut remaining_limit = *size_limit;
                let start_time = std::time::Instant::now();

                let mut chunks = futures_util::stream::poll_fn(|cx| {
                    if remaining_limit == 0 {
                        return Poll::Ready(Some(Err(HttpResponseExtractorError::SizeLimitReached)));
                    }

                    if start_time.elapsed() > std::time::Duration::from_secs(*time_limit as _) {
                        return Poll::Ready(Some(Err(HttpResponseExtractorError::TimeLimitReached)));
                    }

                    match Body::poll_frame(std::pin::Pin::new(response.body_mut()), cx) {
                        Poll::Ready(Some(Ok(frame))) => match frame.into_data() {
                            Ok(mut data) => {
                                if data.len() > remaining_limit {
                                    data = data.slice(..remaining_limit);
                                }
                                remaining_limit -= data.len();
                                Poll::Ready(Some(Ok(data)))
                            },
                            Err(_) => Poll::Pending,
                        },
                        Poll::Ready(Some(Err(e))) => Poll::Ready(Some(Err(e.into()))),
                        Poll::Ready(None)         => Poll::Ready(None),
                        Poll::Pending             => Poll::Pending,
                    }
                });

                let mut ret = match ts.job.runtime_handle.block_on(chunks.next()) {
                    Some(chunk) => Vec::from(chunk?),
                    // I'm not sure if this can actually happen.
                    None => return Ok(None),
                };

                while let Some(chunk) = ts.job.runtime_handle.block_on(chunks.next()) {
                    ret.extend_from_slice(&chunk?);
                }

                Some(String::try_from(ret).map_err(|e| e.utf8_error())?.into())
            },

            Self::Header(name) => match response.headers().get(&*name.get_some_temp(ts, args)??) {
                Some(value) => Some(str::from_utf8(value.as_bytes())?.to_string().into()),
                None => None
            },
            Self::String(value) => value.get_long(ts, args)?,
            Self::Part  (part ) => part .get(&ts.url).map(|x| Cow::Owned(x.into())),

            Self::ExtractFromBody {extractors, size_limit, time_limit} => {
                let mut remaining_limit = *size_limit;
                let start_time = std::time::Instant::now();

                let mut chunks = futures_util::stream::poll_fn(|cx| {
                    if remaining_limit == 0 {
                        return Poll::Ready(Some(Err(HttpResponseExtractorError::SizeLimitReached)));
                    }

                    if start_time.elapsed() > std::time::Duration::from_secs(*time_limit as _) {
                        return Poll::Ready(Some(Err(HttpResponseExtractorError::TimeLimitReached)));
                    }

                    match Body::poll_frame(std::pin::Pin::new(response.body_mut()), cx) {
                        Poll::Ready(Some(Ok(frame))) => match frame.into_data() {
                            Ok(mut data) => {
                                if data.len() > remaining_limit {
                                    data = data.slice(..remaining_limit);
                                }
                                remaining_limit -= data.len();
                                Poll::Ready(Some(Ok(data)))
                            },
                            Err(_) => Poll::Pending,
                        },
                        Poll::Ready(Some(Err(e))) => Poll::Ready(Some(Err(e.into()))),
                        Poll::Ready(None)         => Poll::Ready(None),
                        Poll::Pending             => Poll::Pending,
                    }
                });

                let (prefixes, extractors) = extractors.iter().filter_map(|extractor| match extractor.prefix.get_temp(ts, args) {
                    Ok(Some(prefix)) => Some(Ok((prefix, extractor))),
                    Ok(None)         => None,
                    Err(e)           => Some(Err(e)),
                }).collect::<Result<(Vec<_>, Vec<_>), _>>()?;

                let prefix_finders = prefixes.iter().map(|prefix| memchr::memmem::Finder::new(prefix.as_bytes())).collect::<Vec<_>>();

                let max_buf_len = prefixes.iter().map(|prefix| prefix.len()).max().ok_or(HttpResponseExtractorError::NoSomeExtractors)?.next_multiple_of(8192);

                let mut buf = Vec::<u8>::new();

                while let Some(chunk) = ts.job.runtime_handle.block_on(chunks.next()) {
                    buf.extend_from_slice(&chunk?);

                    for (prefix_finder, extractor) in prefix_finders.iter().zip(&extractors) {
                        if let Some(i) = prefix_finder.find(&buf) {
                            let suffix_search_start = match extractor.strip_prefix.get(ts, args)? {
                                true  => {buf.drain(..i + prefix_finder.needle().len()); 0                           },
                                false => {buf.drain(..i)                               ; prefix_finder.needle().len()},
                            };

                            match extractor.suffix.get_temp(ts, args)? {
                                Some(suffix) => {
                                    let suffix_finder = memchr::memmem::Finder::new(suffix.as_bytes());

                                    loop {
                                        match suffix_finder.find(&buf[suffix_search_start..]) {
                                            Some(i) => {
                                                match extractor.strip_suffix.get(ts, args)? {
                                                    true  => {buf.drain(suffix_search_start + i                ..);},
                                                    false => {buf.drain(suffix_search_start + i + suffix.len() ..);},
                                                };

                                                let mut ret = Some(String::try_from(buf).map_err(|e| e.utf8_error())?.into());

                                                extractor.parser.apply_long(ts, args, &mut ret)?;

                                                return Ok(ret);
                                            },
                                            None => buf.extend_from_slice(&ts.job.runtime_handle.block_on(chunks.next()).ok_or(HttpResponseExtractorError::ExtracteeNotFound)??),
                                        }
                                    }
                                },
                                None => {
                                    while let Some(chunk) = ts.job.runtime_handle.block_on(chunks.next()) {
                                        buf.extend_from_slice(&chunk?);
                                    }

                                    let mut ret = Some(String::try_from(buf).map_err(|e| e.utf8_error())?.into());

                                    extractor.parser.apply_long(ts, args, &mut ret)?;

                                    return Ok(ret);
                                },
                            }
                        }
                    }

                    if let Some(i) = buf.len().checked_sub(max_buf_len) {
                        buf.drain(..i);
                    }
                }

                Err(HttpResponseExtractorError::ExtracteeNotFound)?
            },
        })
    }
}

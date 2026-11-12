//! [`StringSource::get_temp`] and co..

use crate::prelude::*;

impl StringSource {
    /// [`Self::get_temp`] with [`None`] replaced with [`StringNotFound`].
    /// # Errors
    /// If [`Self::get_temp`] returns an error, that error is returned.
    ///
    /// If [`Self::get_temp`] returns [`None`], returns the error [`StringNotFound`].
    #[inline]
    pub fn get_some_temp<'job: 'long, 'long: 'temp, 'temp>(&'job self, ts: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Result<Cow<'temp, str>, StringNotFound>, StringSourceError> {
        Ok(match self {
            Self::String(x) => Ok(Cow::Borrowed(&**x)),
            _ => self._get_temp(ts, args)?.ok_or(StringNotFound),
        })
    }

    /// Get a string with a `'temp` lifetime.
    /// # Errors
    /// See each variant of [`Self`] for when each variant returns an error.
    #[inline]
    pub fn get_temp<'job: 'long, 'long: 'temp, 'temp>(&'job self, ts: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Option<Cow<'temp, str>>, StringSourceError> {
        Ok(match self {
            Self::None => None,
            Self::String(x) => Some(Cow::Borrowed(&**x)),
            _ => self._get_temp(ts, args)?,
        })
    }

    /// [`Self::get_temp`] without fast paths.
    #[cold]
    fn _get_temp<'job: 'long, 'long: 'temp, 'temp>(&'job self, ts: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Option<Cow<'temp, str>>, StringSourceError> {
        Ok(match self {
            Self::None => None,
            Self::String(string) => Some(Cow::Borrowed(&**string)),
            Self::Error(msg) => Err(ExplicitError(msg.clone()))?,



            Self::TryElse {r#try, r#else} => match r#try.get_temp(ts, args) {
                Ok(x) => x,
                Err(try_error) => match r#else.get_temp(ts, args) {
                    Ok(x) => x,
                    Err(else_error) => Err(TryElseError {try_error, else_error})?
                }
            },
            Self::FirstNotError(sources) => {
                let mut errors = Vec::new();

                for source in sources {
                    match source.get_temp(ts, args) {
                        Ok (x) => return Ok(x),
                        Err(e) => errors.push(e)
                    }
                }

                Err(FirstNotErrorErrors(errors.into()))?
            },



            Self::NoneTo  {value, if_none } => match value.get_temp(ts, args)? {None                    => if_none .get_temp(ts, args)?, x => x},
            Self::EmptyTo {value, if_empty} => match value.get_temp(ts, args)? {Some(x) if x.is_empty() => if_empty.get_temp(ts, args)?, x => x},

            Self::NoneToError(x) => Some(x.get_some_temp(ts, args)??),

            Self::NoneToEmpty(value) => match value.get_temp(ts, args)? {None                    => Some("".into()), x => x},
            Self::EmptyToNone(value) => match value.get_temp(ts, args)? {Some(x) if x.is_empty() => None           , x => x},

            Self::AssertMatches {value, matcher} => {
                let ret = value.get_temp(ts, args)?;

                if !matcher.check(ts, args, ret.as_deref())? {
                    Err(AssertionError)?;
                }

                ret
            },



            Self::StringMap {value, map, r#else} => map.get(value.get_temp(ts, args)?.as_deref()).unwrap_or(r#else).get_temp(ts, args)?,



            Self::Part(part) => part.get(&ts.url),



            Self::DomainSegment      (index) => ts.url.domain_segment_str       (*index as isize).map(Into::into),
            Self::DomainOriginSegment(index) => ts.url.domain_origin_segment_str(*index as isize).map(Into::into),
            Self::DomainPrefixSegment(index) => ts.url.domain_prefix_segment_str(*index as isize).map(Into::into),
            Self::DomainSuffixSegment(index) => ts.url.domain_suffix_segment_str(*index as isize).map(Into::into),

            Self::PathSegment         (index     ) => ts.url.path_segment          (*index as isize).map(PathSegment::lossy_decode),
            Self::RawPathSegment      (index     ) => ts.url.path_segment_str      (*index as isize).map(Cow::Borrowed),
            Self::RawPathSegmentRange {start, end} => ts.url.path_segment_range_str((start.map(|x| x as isize), end.map(|x| x as isize))).map(Cow::Borrowed),

            Self::QueryParam   (param) => ts.url.query_param(&param.name, param.index as isize).and_then(|x| x.into_value().lossy_decode()),
            Self::RawQueryParam(param) => ts.url.query_param(&param.name, param.index as isize).and_then(|x| x.into_value().into_inner  ()),

            Self::FragmentParam   (param) => ts.url.fragment_query_param(&param.name, param.index as isize).and_then(|x| x.into_value().lossy_decode()),
            Self::RawFragmentParam(param) => ts.url.fragment_query_param(&param.name, param.index as isize).and_then(|x| x.into_value().into_inner  ()),



            Self::JobSourceHostPart(part) => ts.job.context.source_host.as_ref().and_then(|host| part.get(host)),



            Self::Join(values) => Some(values.iter().filter_map(|value| value.get_temp(ts, args).transpose()).collect::<Result<String, _>>()?.into()),



            Self::Var          (var_ref              ) => var_ref.get(ts, args)?,
            Self::Map          {map, key             } => map.get_some(ts, args)??.get(key.get_temp(ts, args)?.as_deref()).map(Into::into),
            Self::Partitioning {partitioning, element} => partitioning.get_some(ts, args)??.get(element.get_temp(ts, args)?.as_deref()).map(Into::into),



            Self::Modified {value, modification} => {
                let mut ret = value.get_temp(ts, args)?;
                modification.apply_temp(ts, args, &mut ret)?;
                ret
            },



            Self::TryPercentDecode(value) => match value.get_temp(ts, args)? {
                Some(value) => match try_percent_decode(value) {
                    Ok ((_, value)) => Some(value),
                    Err((e, _    )) => Err(e)?,
                },
                None => None,
            },

            Self::TryDecodeQueryPart(value) => match value.get_temp(ts, args)? {
                Some(value) => match try_decode_query_part(value) {
                    Ok ((_, value)) => Some(value),
                    Err((e, _    )) => Err(e)?,
                },
                None => None,
            },



            Self::RegexExpansion {value, regex, expansion} => {
                expansion.expand(ts, args, &regex.get()?.captures(&value.get_some_temp(ts, args)??).ok_or(StringModificationError::RegexMatchNotFound)?)?.map(|x| x.into_owned().into())
            },



            #[cfg(feature = "http")]
            Self::HttpRequest {request, response} => {
                #[cold]
                fn outline<'job: 'long, 'long: 'temp, 'temp>(ts: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>, request: &'job HttpRequestSource, response: &'job HttpResponseExtractor) -> Result<Option<Cow<'temp, str>>, StringSourceError> {
                    Ok(ts.job.runtime_handle.block_on(ts.job.http_client.ok_or(NoHttpClient)?.do_temp(request, response, ts, args))?)
                }

                outline(ts, args, request, response)?
            },



            #[cfg(feature = "cache")]
            Self::Cache {subject, key, value} => {
                #[cold]
                fn outline<'job: 'long, 'long: 'temp, 'temp>(ts: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>, subject: &'job StringSource, key: &'job StringSource, value: &'job StringSource) -> Result<Option<Cow<'temp, str>>, StringSourceError> {
                    let subject = subject.get_some_temp(ts, args)??;
                    let key     = key    .get_some_temp(ts, args)??;

                    if let Some(value) = ts.job.runtime_handle.block_on(ts.job.cache_client.read(&subject, &key, ts.job.cache_config))? {
                        return Ok(value.map(Cow::Owned));
                    }

                    let timer    = std::time::Instant::now();
                    let ret      = value.get_temp(ts, args)?;
                    let duration = timer.elapsed();

                    ts.job.runtime_handle.block_on(ts.job.cache_client.write(&subject, &key, ret.as_deref(), duration, ts.job.cache_config))?;

                    Ok(ret)
                }

                outline(ts, args, subject, key, value)?
            },

            // Misc

            Self::Function   (call    ) => ts.job.cleaner.functions  .string_sources.get(&call.name                      ).ok_or(FunctionNotFound   )?.get_temp(ts, Some(&call.args))?,
            Self::FunctionArg(name    ) => args.ok_or(NotInFunction)?.string_sources.get(&*name.get_some_temp(ts, args)??).ok_or(FunctionArgNotFound)?.get_temp(ts, args            )?,
            Self::Extern     {temp, ..} => temp(ts, args)?,
        })
    }
}

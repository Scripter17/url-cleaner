//! [`Action`].

use crate::prelude::*;

/// A modification to apply to a [`TaskState`].
///
/// Defaults to [`Self::None`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub enum Action {
    /// Do nothing.
    ///
    /// The default.
    #[default]
    None,
    /// [`ExplicitError`].
    Error(Box<str>),

    /// If [`Self::If::if`] then [`Self::If::then`], else [`Self::If::else`].
    If {
        /// The if.
        r#if: Box<Condition>,
        /// The then
        then: Box<Self>,
        /// The else.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        r#else: Box<Self>,
    },
    /// All contained [`Self`]s.
    All(Vec<Self>),
    /// Index the [`Map`] with the [`UrlPart`] and use that or [`Self::PartMap::else`].
    PartMap {
        /// The [`UrlPart`].
        part: UrlPart,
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
    /// Index the [`Map`] with the [`StringSource`] and use that or [`Self::StringMap::else`].
    StringMap {
        /// The [`StringSource`].
        value: StringSource,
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
    /// Index the [`Partitioning`] with the [`UrlPart`], index the [`Map`], and use that or [`Self::PartPartitioning::else`].
    PartPartitioning {
        /// The [`PartitioningSource`].
        partitioning: PartitioningSource,
        /// The [`UrlPart`].
        part: UrlPart,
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
    /// Index the [`Partitioning`] with the [`StringSource`], index the [`Map`], and use that or [`Self::StringPartitioning::else`].
    StringPartitioning {
        /// The [`PartitioningSource`].
        partitioning: PartitioningSource,
        /// The [`StringSource`].
        value: StringSource,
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
    /// Use the first [`Self`] found in the [`Map`] from indexing the [`Partitioning`] with each [`UrlPart`].
    FirstMappedPartPartitioning {
        /// The [`PartitioningSource`].
        partitioning: PartitioningSource,
        /// The [`UrlPart`]s.
        parts: Vec<UrlPart>,
        /// The [`Map`].
        ///
        /// Flattened.
        #[serde(flatten)]
        map: Box<Map<Self>>,
    },
    /// Use the first [`Self`] found in the [`Map`] from indexing the [`Partitioning`] with each [`StringSource`].
    FirstMappedStringPartitioning {
        /// The [`PartitioningSource`].
        partitioning: PartitioningSource,
        /// The [`StringSource`]s.
        values: Vec<StringSource>,
        /// The [`Map`].
        ///
        /// Flattened.
        #[serde(flatten)]
        map: Box<Map<Self>>,
    },



    /// Repeat the contained [`Self`]s until all calls to [`Self::apply`] return [`false`] or the limit is reached.
    Repeat {
        /// The [`Self`]s to repeat.
        actions: Vec<Action>,
        /// The maximum amount of times to repeat.
        ///
        /// Defaults to 10.
        #[serde(default = "get_10_u64")]
        limit: u64,
    },



    /// Ignore but don't revert errors.
    IgnoreError(Box<Self>),
    /// Revert but don't ignore errors.
    RevertError(Box<Self>),
    /// Revert and ignore errors.
    IgnoreAndRevertError(Box<Self>),
    /// Try [`Self::TryElse::try`], using [`Self::TryElse::else`] if it returns an error.
    TryElse {
        /** The try.  */ r#try : Box<Self>,
        /** The else. */ r#else: Box<Self>,
    },
    /// All contained [`Self`]s, stopping on the first [`Ok`].
    FirstNotError(Vec<Self>),

    // Whole

    /// [`StringSource::get_some_temp`] + [`BetterUrl::new`].
    SetWhole(StringSource),
    /// [`StringSource::get_some_long`] + [`BetterUrl::join`].
    Join(StringSource),

    // Scheme

    /** [`StringSource::get_some_long`] + [`BetterUrl::set_scheme`]. */ SetScheme(StringSource),

    // Userinfo

    /** [`StringSource::get_some_long`] + [`BetterUrl::set_username`]. */ SetUsername(StringSource),
    /** [`StringSource::get_some_long`] + [`BetterUrl::set_password`]. */ SetPassword(StringSource),

    // Host

    /** [`StringSource::get_some_long`] + [`BetterUrl::set_host`].          */ SetHost        (StringSource),
    /** [`StringSource::get_long`]      + [`BetterUrl::set_domain_prefix`]. */ SetDomainPrefix(StringSource),
    /** [`StringSource::get_long`]      + [`BetterUrl::set_domain_middle`]. */ SetDomainMiddle(StringSource),
    /** [`StringSource::get_long`]      + [`BetterUrl::set_domain_suffix`]. */ SetDomainSuffix(StringSource),
    /** [`StringSource::get_long`]      + [`BetterUrl::set_domain_origin`]. */ SetDomainOrigin(StringSource),

    /// [`StringSource::get_long`] + [`BetterUrl::set_domain_segment`].
    SetDomainSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`StringSource::get_long`] + [`BetterUrl::set_domain_prefix_segment`].
    SetDomainPrefixSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`StringSource::get_long`] + [`BetterUrl::set_domain_suffix_segment`].
    SetDomainSuffixSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`StringSource::get_long`] + [`BetterUrl::set_domain_origin_segment`].
    SetDomainOriginSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },



    /** [`BetterUrl::host_str`]      + [`StringModification::apply_temp`] + [`BetterUrl::set_host`].          */ ModifyHost        (StringModification),
    /** [`BetterUrl::domain_prefix`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_prefix`]. */ ModifyDomainPrefix(StringModification),
    /** [`BetterUrl::domain_middle`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_middle`]. */ ModifyDomainMiddle(StringModification),
    /** [`BetterUrl::domain_suffix`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_suffix`]. */ ModifyDomainSuffix(StringModification),
    /** [`BetterUrl::domain_origin`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_origin`]. */ ModifyDomainOrigin(StringModification),

    /// [`BetterUrl::domain_segment`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_segment`].
    ModifyDomainSegment {
        /** The index.                  */ index       : isize,
        /** The [`StringModification`]. */ modification: StringModification,
    },
    /// [`BetterUrl::domain_prefix_segment`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_prefix_segment`].
    ModifyDomainPrefixSegment {
        /** The index.                  */ index       : isize,
        /** The [`StringModification`]. */ modification: StringModification,
    },
    /// [`BetterUrl::domain_suffix_segment`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_suffix_segment`].
    ModifyDomainSuffixSegment {
        /** The index.                  */ index       : isize,
        /** The [`StringModification`]. */ modification: StringModification,
    },
    /// [`BetterUrl::domain_origin_segment`] + [`StringModification::apply_temp`] + [`BetterUrl::set_domain_origin_segment`].
    ModifyDomainOriginSegment {
        /** The index.                  */ index       : isize,
        /** The [`StringModification`]. */ modification: StringModification,
    },



    /// [`StringSource::get_some_long`] + [`BetterUrl::insert_domain_segment`].
    InsertDomainSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`StringSource::get_some_long`] + [`BetterUrl::insert_domain_prefix_segment`].
    InsertDomainPrefixSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`StringSource::get_some_long`] + [`BetterUrl::insert_domain_suffix_segment`].
    InsertDomainSuffixSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`StringSource::get_some_long`] + [`BetterUrl::insert_domain_origin_segment`].
    InsertDomainOriginSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },

    /// [`BetterUrl::set_fqdn`] to [`true`].
    EnsureFqdnPeriod,
    /// [`BetterUrl::set_fqdn`] to [`false`].
    RemoveFqdnPeriod,

    /// [`BetterUrl::set_port`].
    SetPort(StringSource),

    /// [`StringSource::get_some_long`] + [`BetterUrl::set_path`].
    SetPath(StringSource),
    /// [`BetterUrl::path_str`] + [`StringModification::apply_temp`] + [`BetterUrl::set_path`].
    ModifyPath(StringModification),
    /// [`BetterUrl::remove_path_segment`].
    RemovePathSegment(isize),
    /// [`BetterUrl::set_path_segment`].
    SetPathSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`BetterUrl::path_segment`] + [`PathSegment::lossy_decode`] + [`StringModification::apply_temp`] + [`BetterUrl::set_path_segment`].
    ModifyPathSegment {
        /** The index.                  */ index: isize,
        /** The [`StringModification`]. */ modification: StringModification,
    },
    /// [`BetterUrl::insert_path_segment`].
    InsertPathSegment {
        /** The index. */ index: isize,
        /** The value. */ value: StringSource,
    },
    /// [`BetterUrl::pop_path`].
    PopPath,
    /// [`BetterUrl::pop_path_if_empty`].
    PopPathIfEmpty,



    /// [`BetterUrl::set_query`].
    SetQuery(StringSource),
    /// [`BetterUrl::set_query_param`].
    SetQueryParam {
        /** The [`QueryParamSelector`]. */ param: QueryParamSelector,
        /** The [`StringSource`].       */ value: StringSource,
    },
    /** [`BetterUrl::remove_query`].                                                             */ RemoveQuery                                 ,
    /** [`BetterUrl::remove_empty_query`].                                                       */ RemoveEmptyQuery                            ,
    /** [`MaybeQuery::filter`], removing params whose names are the specified value.             */ RemoveQueryParam         (StringSource     ),
    /** [`MaybeQuery::filter`], removing params whose names are not the specified value.         */ AllowQueryParam          (StringSource     ),
    /** [`MaybeQuery::filter`], removing params whose names are in the set.                      */ RemoveQueryParams        (FxHashSet<String>),
    /** [`MaybeQuery::filter`], removing params whose names are not in the set.                  */ AllowQueryParams         (FxHashSet<String>),
    /** [`MaybeQuery::filter`], removing params whose names satisfy the [`StringMatcher`].       */ RemoveQueryParamsMatching(StringMatcher    ),
    /** [`MaybeQuery::filter`], removing params whose names don't satisfy the [`StringMatcher`]. */ AllowQueryParamsMatching (StringMatcher    ),

    /// Set the URL to the value of the query param.
    GetUrlFromQueryParam(StringSource),

    // Fragment

    /// [`BetterUrl::set_fragment`].
    SetFragment(StringSource),
    /// [`BetterUrl::set_fragment_query_param`].
    SetFragmentParam {
        /** The fragment param to set. */ param: QueryParamSelector,
        /** The value to set it to.    */ value: StringSource,
    },
    /** [`BetterUrl::remove_fragment`].                                                          */ RemoveFragment                                 ,
    /** [`BetterUrl::remove_empty_fragment`].                                                    */ RemoveEmptyFragment                            ,
    /** [`MaybeQuery::filter`], removing params whose names are the specified value.             */ RemoveFragmentParam         (StringSource     ),
    /** [`MaybeQuery::filter`], removing params whose names are not the specified value.         */ AllowFragmentParam          (StringSource     ),
    /** [`MaybeQuery::filter`], removing params whose names are in the set.                      */ RemoveFragmentParams        (FxHashSet<String>),
    /** [`MaybeQuery::filter`], removing params whose names are not in the set.                  */ AllowFragmentParams         (FxHashSet<String>),
    /** [`MaybeQuery::filter`], removing params whose names satisfy the [`StringMatcher`].       */ RemoveFragmentParamsMatching(StringMatcher    ),
    /** [`MaybeQuery::filter`], removing params whose names don't satisfy the [`StringMatcher`]. */ AllowFragmentParamsMatching (StringMatcher    ),

    // Misc.

    /** See [`ThreadHider`] for info. */ AcquireThreadLock,
    /** See [`ThreadHider`] for info. */ ReleaseThreadLock,

    /// [`MaybeQuery::filter`] by set and prefix.
    ///
    /// If [`Self::HandleParams::query`], filters the query.
    ///
    /// If [`Self::HandleParams::fragment`], filters the fragment.
    ///
    /// A [`QuerySegment`] matches if its [`QuerySegment::name`]
    ///
    /// 1. It is in [`Self::HandleParams::names`] or it starts with a value in [`Self::HandleParams::prefixes`].
    ///
    /// 2. It is not in [`Self::HandleParams::except_names`] and it does not start with any value in [`Self::HandleParams::except_prefixes`].
    ///
    /// If [`Self::HandleParams::mode`] is [`HandleParamsMode::Keep`], matching params are kept.
    ///
    /// If [`Self::HandleParams::mode`] is [`HandleParamsMode::Remove`], matching params are moved.
    HandleParams {
        /// The [`HandleParamsMode`].
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        mode: HandleParamsMode,
        /// If [`true`], handle query parameters.
        ///
        /// Defaults to [`true`].
        #[serde(default = "get_true", skip_serializing_if = "is_true")]
        query: bool,
        /// If [`true`], handle fragment parameters.
        ///
        /// Defaults to [`false`].
        #[serde(default, skip_serializing_if = "is_default")]
        fragment: bool,
        /// The names of segments to match.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        names: Box<SetSource>,
        /// The prefixes of segments to match.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        prefixes: Box<ListSource>,
        /// The names of segments to not match.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        except_names: Box<SetSource>,
        /// The prefixes of segments to not match.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        except_prefixes: Box<ListSource>,
    },



    /// Read and return or create a [`CacheClient`] entry.
    ///
    /// PLEASE note that before using this, [`Self::AcquireThreadLock`] should be used.
    /// # Panics
    /// If [`tokio::runtime::Handle::block_on`] panics, that panic is propagated.
    #[cfg(feature = "cache")]
    Cache {
        /** The subject.  */ subject: StringSource,
        /** The [`Self`]. */ action : Box<Self>,
    },

    // Function/Extern

    /// Uses a [`Self`] from [`Cleaner::functions`].
    Function(Box<FunctionCall>),
    /// Uses a [`Self`] from [`FunctionArgs`].
    FunctionArg(StringSource),
    /// Calls the specified function and returns its value.
    #[suitable(never)]
    #[serde(skip)]
    Extern(ActionExtern),
}

/// If [`HandleParamsMode`] should remove or keep matching parameters.
///
/// Defaults to [`Self::Remove`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub enum HandleParamsMode {
    /// Remove matching parameters.
    ///
    /// The default.
    #[default]
    Remove,
    /// Keep only matching parameters.
    Keep,
}

/// Helper function to get the default [`Action::Repeat::limit`].
const fn get_10_u64() -> u64 {10}

/// If `segment` begins with a query part encoded form of `name` followed by either an `=` or nothing.
fn query_segment_name_is(segment: &str, name: &str) -> bool {
    match (segment.as_bytes(), name.as_bytes()) {
        (&[x, ..], &[y, ..]) if x != b'%' && x != b'=' && x != y => false,
        _ => {
            let segment_name = match segment.memchr(b'=') {
                Some(i) => unsafe {segment.get_unchecked(..i)},
                None    => segment,
            };

            lossy_decode_query_part(segment_name.into()).1 == name
        }
    }
}

/// If `segment` does not begin with a query part encoded form of `name` followed by either an `=` or nothing.
fn query_segment_name_is_not(segment: &str, name: &str) -> bool {
    match (segment.as_bytes(), name.as_bytes()) {
        (&[x, ..], &[y, ..]) if x != b'%' && x != b'=' && x != y => true,
        _ => {
            let segment_name = match segment.memchr(b'=') {
                Some(i) => unsafe {segment.get_unchecked(..i)},
                None    => segment,
            };

            lossy_decode_query_part(segment_name.into()).1 != name
        }
    }
}

/// Generate the "modify {part}" [`Action`]s.
macro_rules! modify_part {
    ($ts:expr, $args:expr, $mod:expr, $ty:ident, $get:ident, $set:ident$(, $arg:expr)*) => {{
        let mut value = $ts.url.$get($($arg),*).map(Cow::Borrowed);

        if $mod.apply_temp($ts, $args, &mut value)? {
            $ts.url.$set($($arg,)* value.map($ty::new).transpose()?.map($ty::into_owned))?
        } else {
            false
        }
    }};
}

impl Action {
    /// Applies the specified variant of [`Self`].
    /// # Errors
    /// See each variant of [`Self`] for when each variant returns an error.
    pub fn apply<'job: 'long, 'long>(&'job self, ts: &mut TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<bool, ActionError> {
        Ok(match self {
            // Debug/constants

            Self::None => false,
            Self::Error(msg) => Err(ExplicitError(msg.clone()))?,

            // Error handling

            Self::IgnoreError(action) => action.apply(ts, args).unwrap_or(true),
            Self::IgnoreAndRevertError(action) => action.apply(ts, args).unwrap_or(false),
            Self::TryElse {r#try, r#else} => match r#try.apply(ts, args) {
                Ok(x) => x,
                Err(try_error) => match r#else.apply(ts, args) {
                    Ok(_) => true,
                    Err(else_error) => Err(TryElseError {try_error, else_error})?
                }
            },
            Self::FirstNotError(actions) => {
                let mut errors = Vec::new();

                for action in actions {
                    match action.apply(ts, args) {
                        Ok (x) => return Ok(x),
                        Err(e) => errors.push(e)
                    }
                }

                Err(FirstNotErrorErrors(errors.into()))?
            },
            Self::RevertError(action) => {
                let old_url = ts.url.clone();

                match action.apply(ts, args) {
                    Ok (x) => x,
                    Err(e) => {
                        ts.url = old_url;
                        Err(e)?
                    }
                }
            },

            // Logic

            Self::If {r#if, then, r#else} => match r#if.check(ts, args)? {
                true  => then  .apply(ts, args)?,
                false => r#else.apply(ts, args)?,
            },
            Self::All(actions) => {
                let mut changed = false;

                for action in actions {
                    changed |= action.apply(ts, args)?;
                }

                changed
            },
            Self::Repeat{actions, limit} => {
                for i in 0..*limit {
                    let mut changed = false;

                    for action in actions {
                        changed |= action.apply(ts, args)?;
                    }

                    if !changed {
                        return Ok(i != 0);
                    }
                }

                *limit != 0
            },

            // Maps

            Self::PartMap   {part , map, r#else} => map.get(part .get     (&ts.url ) .as_deref()).unwrap_or(r#else).apply(ts, args)?,
            Self::StringMap {value, map, r#else} => map.get(value.get_temp(ts, args)?.as_deref()).unwrap_or(r#else).apply(ts, args)?,

            Self::PartPartitioning   {partitioning, part , map, r#else} => map.get(partitioning.get_some(ts, args)??.get(part .get     (&ts.url ) .as_deref())).unwrap_or(r#else).apply(ts, args)?,
            Self::StringPartitioning {partitioning, value, map, r#else} => map.get(partitioning.get_some(ts, args)??.get(value.get_temp(ts, args)?.as_deref())).unwrap_or(r#else).apply(ts, args)?,

            Self::FirstMappedPartPartitioning {partitioning, parts, map} => {
                let partitioning = partitioning.get_some(ts, args)??;
                for part in parts.iter() {
                    if let Some(action) = map.get(partitioning.get(part.get(&ts.url).as_deref())) {
                        return action.apply(ts, args);
                    }
                }
                false
            },
            Self::FirstMappedStringPartitioning {partitioning, values, map} => {
                let partitioning = partitioning.get_some(ts, args)??;
                for value in values.iter() {
                    if let Some(action) = map.get(partitioning.get(value.get_temp(ts, args)?.as_deref())) {
                        return action.apply(ts, args);
                    }
                }
                false
            },

            // Whole

            Self::SetWhole(new) => {
                let new = new.get_some_temp(ts, args)??;

                if ts.url == new {
                    return Ok(false);
                }

                let new = BetterUrl::new(new)?;

                if ts.url == new {
                    return Ok(false);
                }

                ts.url = new;

                true
            },

            Self::Join(with) => {ts.url.join(with.get_some_long(ts, args)??)?; true},

            // Scheme

            Self::SetScheme(value) => {ts.url.set_scheme(value.get_some_long(ts, args)??)?; true},

            // Userinfo

            Self::SetUsername(value) => {ts.url.set_username(value.get_some_long(ts, args)??)?; true},
            Self::SetPassword(value) => {ts.url.set_password(value.get_some_long(ts, args)??)?; true},

            // Host

            Self::SetHost(value) => {ts.url.set_host(value.get_some_long(ts, args)??)?; true},

            Self::ModifyHost               (       modification) => {
                let mut host = ts.url.host_str().map(Cow::from);

                if modification.apply_temp(ts, args, &mut host)? {
                    ts.url.set_host(Host::new(host.ok_or(StringNotFound)?, ts.url.scheme_type())?.into_owned())?;
                    true
                } else {
                    false
                }
            },

            // Domain

            Self::SetDomainPrefix       (       value) => ts.url.set_domain_prefix(value.get_long(ts, args)?)?,
            Self::SetDomainMiddle       (       value) => ts.url.set_domain_middle(value.get_long(ts, args)?)?,
            Self::SetDomainSuffix       (       value) => ts.url.set_domain_suffix(value.get_long(ts, args)?)?,
            Self::SetDomainOrigin       (       value) => ts.url.set_domain_origin(value.get_long(ts, args)?)?,

            Self::SetDomainSegment      {index, value} => ts.url.set_domain_segment       (*index, value.get_long(ts, args)?)?,
            Self::SetDomainOriginSegment{index, value} => ts.url.set_domain_origin_segment(*index, value.get_long(ts, args)?)?,
            Self::SetDomainPrefixSegment{index, value} => ts.url.set_domain_prefix_segment(*index, value.get_long(ts, args)?)?,
            Self::SetDomainSuffixSegment{index, value} => ts.url.set_domain_suffix_segment(*index, value.get_long(ts, args)?)?,

            Self::ModifyDomainPrefix       (       modification) => modify_part!(ts, args, modification, DomainSegments, domain_prefix_str        , set_domain_prefix),
            Self::ModifyDomainMiddle       (       modification) => modify_part!(ts, args, modification, DomainSegments, domain_middle_str        , set_domain_middle),
            Self::ModifyDomainSuffix       (       modification) => modify_part!(ts, args, modification, DomainSegments, domain_suffix_str        , set_domain_suffix),
            Self::ModifyDomainOrigin       (       modification) => modify_part!(ts, args, modification, DomainSegments, domain_origin_str        , set_domain_origin),

            Self::ModifyDomainSegment      {index, modification} => modify_part!(ts, args, modification, DomainSegment , domain_segment_str       , set_domain_segment       , *index),
            Self::ModifyDomainOriginSegment{index, modification} => modify_part!(ts, args, modification, DomainSegment , domain_origin_segment_str, set_domain_origin_segment, *index),
            Self::ModifyDomainPrefixSegment{index, modification} => modify_part!(ts, args, modification, DomainSegment , domain_prefix_segment_str, set_domain_prefix_segment, *index),
            Self::ModifyDomainSuffixSegment{index, modification} => modify_part!(ts, args, modification, DomainSegment , domain_suffix_segment_str, set_domain_suffix_segment, *index),

            Self::InsertDomainSegment       {index, value} => {ts.url.insert_domain_segment       (*index, value.get_some_long(ts, args)??)?; true},
            Self::InsertDomainOriginSegment {index, value} => {ts.url.insert_domain_origin_segment(*index, value.get_some_long(ts, args)??)?; true},
            Self::InsertDomainPrefixSegment {index, value} => {ts.url.insert_domain_prefix_segment(*index, value.get_some_long(ts, args)??)?; true},
            Self::InsertDomainSuffixSegment {index, value} => {ts.url.insert_domain_suffix_segment(*index, value.get_some_long(ts, args)??)?; true},

            Self::EnsureFqdnPeriod => ts.url.set_fqdn(true )?,
            Self::RemoveFqdnPeriod => ts.url.set_fqdn(false)?,

            // Port

            Self::SetPort(value) => {ts.url.set_port(MaybePort::new(value.get_temp(ts, args)?.as_deref())?)?; true},

            // Path

            Self::SetPath(value) => {ts.url.set_path(value.get_some_long(ts, args)??)?; true},
            Self::ModifyPath(modification) => {
                let mut path = Some(ts.url.path_str().into());

                if modification.apply_temp(ts, args, &mut path)? {
                    ts.url.set_path(path.ok_or(StringNotFound)?.into_owned())?;
                    true
                } else {
                    false
                }
            },

            Self::RemovePathSegment(index) => ts.url.remove_path_segment(*index)?,
            Self::PopPath                  => ts.url.pop_path           (      )?,
            Self::PopPathIfEmpty           => ts.url.pop_path_if_empty  (      )?,

            Self::SetPathSegment {index, value} => ts.url.set_path_segment(*index, value.get_long(ts, args)?)?,
            Self::ModifyPathSegment {index, modification} => match ts.url.segmented_path_type() {
                Some(r#type) => {
                    let mut value = ts.url.path_segment(*index).map(PathSegment::lossy_decode);

                    match modification.apply_temp(ts, args, &mut value)? {
                        true  => ts.url.set_path_segment(*index, value.map(|value| PathSegment::new(value, r#type).into_owned()))?,
                        false => false
                    }
                },
                None => false,
            },
            Self::InsertPathSegment {index, value} => ts.url.insert_path_segment(*index, value.get_some_long(ts, args)??)?,

            // Query

            Self::SetQuery                 (       value) => {ts.url.set_query(value.get_long(ts, args)?)?; true},
            Self::SetQueryParam            {param, value} => ts.url.set_query_param(&param.name, param.index as isize, Some(value.get_long(ts, args)?))?,
            Self::RemoveQuery                             => ts.url.remove_query      (),
            Self::RemoveEmptyQuery                        => ts.url.remove_empty_query(),
            Self::RemoveQueryParam         (name   )      => {let name = name.get_some_temp(ts, args)??; if let (true, value) = ts.url.query().filtered_strs(|s| query_segment_name_is_not(s, &name)) {ts.url.set_query(value.into_owned())?; true} else {false}},
            Self::AllowQueryParam          (name   )      => {let name = name.get_some_temp(ts, args)??; if let (true, value) = ts.url.query().filtered_strs(|s| query_segment_name_is    (s, &name)) {ts.url.set_query(value.into_owned())?; true} else {false}},
            Self::RemoveQueryParams        (names  )      => ts.url.filter_query(|s| !names.contains(&*s.into_name().lossy_decode())),
            Self::AllowQueryParams         (names  )      => ts.url.filter_query(|s|  names.contains(&*s.into_name().lossy_decode())),
            Self::AllowQueryParamsMatching (matcher)      => {
                match ts.url.query().try_filtered(|s| matcher.check(ts, args, Some(&s.into_name().lossy_decode())))? {
                    (true , query) => {ts.url.set_query(query.into_owned())?; true},
                    (false, _    ) => false
                }
            },
            Self::RemoveQueryParamsMatching (matcher) => {
                match ts.url.query().try_filtered(|s| matcher.check(ts, args, Some(&s.into_name().lossy_decode())).map(|x| !x))? {
                    (true , query) => {ts.url.set_query(query.into_owned())?; true},
                    (false, _    ) => false
                }
            },

            Self::GetUrlFromQueryParam(name) => {
                ts.url = ts.url.query_param(&name.get_some_temp(ts, args)??, 0).and_then(|x| x.into_value().lossy_decode()).ok_or(QueryParamNotFound)?.parse()?;
                true
            },

            // Fragment

            Self::SetFragment                 (       value) => {ts.url.set_fragment(value.get_long(ts, args)?)?; true},
            Self::SetFragmentParam            {param, value} => ts.url.set_fragment_query_param(&param.name, param.index as isize, Some(MaybeFragmentQueryValue::new(value.get_long(ts, args)?)))?,
            Self::RemoveFragment                             => ts.url.remove_fragment      (),
            Self::RemoveEmptyFragment                        => ts.url.remove_empty_fragment(),
            Self::RemoveFragmentParam         (name   )      => {let name = name.get_some_temp(ts, args)??; if let (true, value) = ts.url.fragment_query().filtered_strs(|s| query_segment_name_is_not(s, &name)) {ts.url.set_fragment(value.into_owned())?; true} else {false}},
            Self::AllowFragmentParam          (name   )      => {let name = name.get_some_temp(ts, args)??; if let (true, value) = ts.url.fragment_query().filtered_strs(|s| query_segment_name_is    (s, &name)) {ts.url.set_fragment(value.into_owned())?; true} else {false}},
            Self::RemoveFragmentParams        (names  )      => ts.url.filter_fragment_query(|s| !names.contains(&*s.into_name().lossy_decode())),
            Self::AllowFragmentParams         (names  )      => ts.url.filter_fragment_query(|s|  names.contains(&*s.into_name().lossy_decode())),
            Self::AllowFragmentParamsMatching (matcher)      => {
                match ts.url.fragment_query().try_filtered(|s| matcher.check(ts, args, Some(&s.into_name().lossy_decode())))? {
                    (true , fragment) => {ts.url.set_fragment(fragment.into_owned())?; true},
                    (false, _       ) => false
                }
            },
            Self::RemoveFragmentParamsMatching (matcher) => {
                match ts.url.fragment_query().try_filtered(|s| matcher.check(ts, args, Some(&s.into_name().lossy_decode())).map(|x| !x))? {
                    (true , fragment) => {ts.url.set_fragment(fragment.into_owned())?; true},
                    (false, _       ) => false
                }
            },

            // Misc.

            Self::HandleParams {mode, query, fragment, names, prefixes, except_names, except_prefixes} => {
                if !(*fragment && ts.url.fragment_str().is_some() || *query && ts.url.query_str().is_some()) {
                    return Ok(false);
                }

                let mn = names          .get(ts, args)?;
                let mp = prefixes       .get(ts, args)?;
                let en = except_names   .get(ts, args)?;
                let ep = except_prefixes.get(ts, args)?;

                let filter = |segment: QueryLikeSegment<'_>| -> bool {
                    let name = segment.into_name().lossy_decode();

                    let mn = || {mn.is_some_and(|x| x.contains_some(&*name))};
                    let mp = || {mp.is_some_and(|x| x.iter().any(|prefix| name.starts_with(prefix)))};
                    let en = || {en.is_some_and(|x| x.contains_some(&*name))};
                    let ep = || {ep.is_some_and(|x| x.iter().any(|prefix| name.starts_with(prefix)))};

                    let matches = (mn() || mp()) && !(en() || ep());

                    matches!((mode, matches), (HandleParamsMode::Keep, true) | (HandleParamsMode::Remove, false))
                };

                let mut changed = false;

                if *fragment {
                    changed |= ts.url.filter_fragment_query(|x| filter(x.into()));
                }

                if *query {
                    changed |= ts.url.filter_query(|x| filter(x.into()));
                }

                changed
            },

            #[cfg(feature = "cache")]
            Self::Cache {subject, action} => {
                #[cold]
                fn outline<'job: 'long, 'long: 'temp, 'temp>(ts: &'temp mut TaskState<'job, 'long>, args: Option<&'job FunctionArgs>, subject: &'job StringSource, action: &'job Action) -> Result<bool, ActionError> {
                    let subject = subject.get_some_long(ts, args)??;
                    let key = ts.url.as_str();

                    if let Some(value) = ts.job.runtime_handle.block_on(ts.job.cache_client.read(&subject, key, ts.job.cache_config))? {
                        ts.url = BetterUrl::new(value.ok_or(StringNotFound)?)?;
                        return Ok(true);
                    }

                    let key = key.to_string();

                    let start = std::time::Instant::now();
                    let ret = action.apply(ts, args)?;
                    let duration = start.elapsed();

                    ts.job.runtime_handle.block_on(ts.job.cache_client.write(&subject, &key, Some(ts.url.as_str()), duration, ts.job.cache_config))?;

                    Ok(ret)
                }

                outline(ts, args, subject, action)?
            },

            Self::AcquireThreadLock => {ts.thread_lock = ts.job.thread_hider.as_deref().map(ThreadHider::lock); false},
            Self::ReleaseThreadLock => {ts.thread_lock = None                                                 ; false},

            Self::Function   (call    ) => ts.job.cleaner.functions  .actions.get(&call.name                      ).ok_or(FunctionNotFound   )?.apply(ts, Some(&call.args))?,
            Self::FunctionArg(name    ) => args.ok_or(NotInFunction)?.actions.get(&*name.get_some_temp(ts, args)??).ok_or(FunctionArgNotFound)?.apply(ts, args            )?,
            Self::Extern     (function) => function(ts, args)?,
        })
    }
}

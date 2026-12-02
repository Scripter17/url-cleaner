//! [`PartitioningSource`].

use crate::prelude::*;

/// Get a [`Partitioning`].
///
/// Defaults to [`Self::None`].
///
/// Null deserializes/serializes into/from [`Self::None`].
///
/// Strings deserialize/serialize into/from [`Self::Params`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(remote = "Self")]
pub enum PartitioningSource {
    /// [`None`]
    ///
    /// The default.
    #[default]
    None,
    /// If [`Self::If::if`], [`Self::If::then`]. Otherwise [`Self::If::else`].
    If {
        /// The if.
        r#if: Box<Condition>,
        /// The then.
        r#then: Box<Self>,
        /// The else.
        ///
        /// Defaulted.
        #[serde(default, skip_serializing_if = "is_default")]
        r#else: Box<Self>
    },
    /// Index [`Self::StringMap::map`] with [`Self::StringMap::value`] and use that [`Self`].
    ///
    /// If [`Map::get`] returns [`None`], returns [`None`].
    StringMap {
        /// The index.
        value: StringSource,
        /// The [`Map`].
        ///
        /// Flattened.
        #[serde(flatten)]
        map: Box<Map<Self>>
    },
    /// Index [`Self::PartMap::map`] with [`Self::PartMap::part`] and use that [`Self`].
    ///
    /// If [`Map::get`] returns [`None`], returns [`None`].
    PartMap {
        /// The index.
        part: UrlPart,
        /// The [`Map`].
        ///
        /// Flattened
        #[serde(flatten)]
        map: Box<Map<Self>>
    },
    /// The [`Partitioning`].
    Literal(Box<Partitioning>),
    /// [`Params::partitionings`]
    Params(#[suitable(assert = partitioning_source_params)] StringSource),
}

impl PartitioningSource {
    /// [`Self::get`], replacing [`None`] with the sub-error [`PartitioningNotFound`].
    /// # Errors
    /// If [`Self::get`] returns an error, that error is returned.
    ///
    /// If [`Self::get`] returns [`None`], returns the sub-error [`PartitioningNotFound`].
    pub fn get_some<'job: 'long, 'long>(&'job self, ts: &TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Result<&'long Partitioning, PartitioningNotFound>, PartitioningSourceError> {
        self.get(ts, args).map(|x| x.ok_or(PartitioningNotFound))
    }

    /// Get the [`Partitioning`].
    /// # Errors
    /// See each variant of [`Self`] for when each variant returns an error.
    pub fn get<'job: 'long, 'long>(&'job self, ts: &TaskState<'job, 'long>, args: Option<&'job FunctionArgs>) -> Result<Option<&'long Partitioning>, PartitioningSourceError> {
        Ok(match self {
            Self::None => None,
            Self::If {r#if, r#then, r#else} => if r#if.check(ts, args)? {r#then} else {r#else}.get(ts, args)?,
            Self::StringMap {value, map} => match map.get(value.get_temp(ts, args)?.as_deref()) {
                Some(source) => source.get(ts, args)?,
                None         => None
            },
            Self::PartMap {part, map} => match map.get(part.get(&ts.url).as_deref()) {
                Some(source) => source.get(ts, args)?,
                None         => None
            },
            Self::Literal    (x) => Some(x),
            Self::Params(name) => ts.job.cleaner.params.partitionings.get(&*name.get_some_temp(ts, args)??),
        })
    }
}



impl FromStr for PartitioningSource {
    type Err = std::convert::Infallible;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(name.into())
    }
}

impl From<&str        > for PartitioningSource {fn from(value: &str        ) -> Self {Self::Params(value.into())}}
impl From<String      > for PartitioningSource {fn from(value: String      ) -> Self {Self::Params(value.into())}}
impl From<StringSource> for PartitioningSource {fn from(value: StringSource) -> Self {Self::Params(value       )}}

impl From<Partitioning> for PartitioningSource {fn from(value: Partitioning) -> Self {Self::Literal(Box::new(value))}}


impl Serialize for PartitioningSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Ok(match self {
            Self::None                            => serializer.serialize_none()?,
            Self::Params(StringSource::String(x)) => serializer.serialize_str(x)?,
            _                                     => Self::serialize(self, serializer)?
        })
    }
}

impl<'de> Deserialize<'de> for PartitioningSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Debug)]
        struct V;

        impl<'de> Visitor<'de> for V {
            type Value = PartitioningSource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a none, str, string, or map.")
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Self::Value::None)
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(v.into())
            }

            fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(v.into())
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                Self::Value::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }

        deserializer.deserialize_any(V)
    }
}

//! [`RegexParts`].

use regex::{Regex, RegexBuilder};

use crate::prelude::*;

/// Config on how to make a [`Regex`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
#[serde(remote = "Self")]
pub struct RegexParts {
    /// The regex to use.
    pub pattern: String,
    /// The [`RegexConfig`].
    ///
    /// Flattened.
    #[serde(flatten)]
    pub config: RegexConfig
}

impl Serialize for RegexParts {
    fn serialize<S: serde::ser::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.config == Default::default() {
            true  => self.pattern.serialize(serializer),
            false => <RegexParts>::serialize(self, serializer),
        }
    }
}

impl<'de> Deserialize<'de> for RegexParts {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;

        impl<'de> serde::de::Visitor<'de> for V {
            type Value = RegexParts;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
                f.write_str("Expected a string or a map.")
            }

            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Self::Value, E> {
                Ok(s.into())
            }

            fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(value.into())
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                Self::Value::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }

        deserializer.deserialize_any(V)
    }
}

impl RegexParts {
    /// Compile the regex.
    /// # Errors
    /// If [`RegexBuilder::build`] returns an error, that error is returned.
    pub fn build(&self) -> Result<Regex, regex::Error> {
        RegexBuilder::new(&self.pattern)
            .line_terminator     (self.config.line_terminator)
            .case_insensitive    (self.config.flags.case_insensitive    ())
            .crlf                (self.config.flags.crlf                ())
            .dot_matches_new_line(self.config.flags.dot_matches_new_line())
            .ignore_whitespace   (self.config.flags.ignore_whitespace   ())
            .multi_line          (self.config.flags.multi_line          ())
            .octal               (self.config.flags.octal               ())
            .swap_greed          (self.config.flags.swap_greed          ())
            .unicode             (self.config.flags.unicode             ())
            .build()
    }
}

impl FromStr for RegexParts {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.into())
    }
}

impl From<&str> for RegexParts {
    fn from(s: &str) -> Self {
        s.to_string().into()
    }
}

impl From<String> for RegexParts {
    fn from(value: String) -> Self {
        Self {
            pattern: value,
            config: Default::default(),
        }
    }
}

impl Suitability for RegexParts {
    fn assert_suitability(&self, config: &Cleaner) {
        self.build().expect("The regex to be compile.");

        self.config.assert_suitability(config);
    }
}

impl TryFrom<&RegexParts> for Regex {
    type Error = regex::Error;

    fn try_from(value: &RegexParts) -> Result<Self, Self::Error> {
        value.build()
    }
}

impl TryFrom<RegexParts> for Regex {
    type Error = regex::Error;

    fn try_from(value: RegexParts) -> Result<Self, Self::Error> {
        (&value).try_into()
    }
}

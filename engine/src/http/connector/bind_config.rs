//! [`BindConfig`].

use std::net::{Ipv4Addr, Ipv6Addr};

#[expect(unused_imports, reason = "Used in doc comments.")]
use hyper_util::client::legacy::connect::HttpConnector;

use crate::prelude::*;

/// Config for which IPv4 and/or IPv6 address to bind to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindConfig {
    /// Use the default binding behavior.
    #[default]
    Default,
    /// [`HttpConnector::set_local_address`].
    V4Only(Ipv4Addr),
    /// [`HttpConnector::set_local_address`].
    V6Only(Ipv6Addr),
    /// [`HttpConnector::set_local_addresses`].
    Both {
        /** The [`Ipv4Addr`]. */ v4: Ipv4Addr,
        /** The [`Ipv6Addr`]. */ v6: Ipv6Addr,
    },
}

impl BindConfig {
    /// The environment variable checked for the IPv4 bind.
    pub const V4_ENV: &str = "URLC_BIND_V4";
    /// The environment variable checked for the IPv6 bind.
    pub const V6_ENV: &str = "URLC_BIND_V6";

    /// Get from the `URLC_BIND_V4` and `URLC_BIND_V6` environment variables.
    ///
    /// - If neither are found, returns [`Self::default`].
    ///
    /// - If only `URLC_BIND_V4` is found, returns [`Self::V4Only`].
    ///
    /// - If only `URLC_BIND_V6` is found, returns [`Self::V6Only`].
    ///
    /// - If both are found, returns [`Self::Both`].
    /// # Errors
    /// If [`std::env::var`] returns the error [`std::env::VarError::NotUnicode`], returns the error [`InvalidEnvironmentVariable`].
    ///
    /// If [`Ipv4Addr::from_str`] returns an error, that error is returned.
    ///
    /// If [`Ipv6Addr::from_str`] returns an error, that error is returned.
    pub fn from_env() -> Result<Self, BindConfigError> {
        Ok(match (std::env::var(Self::V4_ENV), std::env::var(Self::V6_ENV)) {
            (Err(std::env::VarError::NotUnicode(_)), _) | (_, Err(std::env::VarError::NotUnicode(_))) => Err(InvalidEnvironmentVariable)?,

            (Err(_), Err(_)) => Self::Default,
            (Ok(v4), Err(_)) => Self::V4Only(v4.parse()?),
            (Err(_), Ok(v6)) => Self::V6Only(v6.parse()?),

            (Ok(v4), Ok(v6)) => Self::Both {
                v4: v4.parse()?,
                v6: v6.parse()?,
            }
        })
    }
}

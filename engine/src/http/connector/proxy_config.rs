//! [`ProxyConfig`].

use http::Uri;

#[expect(unused_imports, reason = "Used in doc comments.")]
use hyper_util::client::legacy::connect::proxy::{SocksV5, SocksV4, Tunnel};

use crate::prelude::*;

/// An explicit proxy override.
#[derive(Debug, Clone)]
pub enum ProxyConfig {
    /** Disable proxying. */ NoProxy,
    /** Use [`SocksV5`].  */ SocksV5(Uri),
    /** Use [`SocksV4`].  */ SocksV4(Uri),
    /** Use [`Tunnel`].   */ Tunnel (Uri),
}

impl ProxyConfig {
    /// The environment variable checked for the proxy.
    pub const ENV: &str = "URLC_PROXY";

    /// Read the `URLC_PROXY` environment variable for a proxy [`Uri`].
    /// # Errors
    /// If [`std::env::var`] returns the error [`std::env::VarError::NotUnicode`], returns the error [`InvalidEnvironmentVariable`].
    ///
    /// [`Uri::from_str`] returns an error, that error is returned.
    ///
    /// If the URI's scheme is not a known proxy scheme (`socks5`, `socks5h`, `socks4`, `socks4a`, `http`, and `https`), returns the error [`ProxyConfigError::UnknownProxyScheme`].
    pub fn from_env() -> Result<Self, ProxyConfigError> {
        Ok(match std::env::var(Self::ENV) {
            Ok(value) => {
                let uri = value.parse::<Uri>()?;

                match uri.scheme_str() {
                    Some("socks5" | "socks5h") => Self::SocksV5(uri),
                    Some("socks4" | "socks4a") => Self::SocksV4(uri),
                    Some("http"   | "https"  ) => Self::Tunnel (uri),
                    _ => Err(ProxyConfigError::UnknownProxyScheme)?,
                }
            },
            Err(std::env::VarError::NotPresent   ) => Self::NoProxy,
            Err(std::env::VarError::NotUnicode(_)) => Err(InvalidEnvironmentVariable)?,
        })
    }
}

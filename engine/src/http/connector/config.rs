//! [`ConnectorConfig`].

use hyper_rustls::HttpsConnectorBuilder;
use hyper_util::client::legacy::connect::{HttpConnector, proxy::{SocksV5, SocksV4, Tunnel}};

use crate::prelude::*;

/// Config for a [`Connector`].
#[derive(Debug, Clone, Default)]
pub struct ConnectorConfig {
    /// The [`ProxyConfig`].
    ///
    /// If [`None`], uses [`ProxyConfig::from_env`].
    ///
    /// Defaulted.
    pub proxy: Option<ProxyConfig>,
    /// The [`BindConfig`].
    ///
    /// If [`None`], uses [`BindConfig::from_env`].
    ///
    /// Defaulted.
    pub bind: Option<BindConfig>,
}

impl ConnectorConfig {
    /// Make a [`Connector`].
    /// # Errors
    /// If [`BindConfig::from_env`] returns an error, that error is returned.
    ///
    /// If [`HttpsConnectorBuilder::with_native_roots`] returns an error, that error is returned.
    ///
    /// If [`ProxyConfig::from_env`] returns an error, that error is returned.
    pub fn make(&self) -> Result<Connector, ConnectorConfigError> {
        let mut http = HttpConnector::new();

        http.enforce_http(false);

        match self.bind.map_or_else(BindConfig::from_env, Ok)? {
            BindConfig::Default       => {},
            BindConfig::V4Only(x)     => http.set_local_address(Some(x.into())),
            BindConfig::V6Only(x)     => http.set_local_address(Some(x.into())),
            BindConfig::Both {v4, v6} => http.set_local_addresses(v4, v6),
        }

        let https_builder = HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(rustls::crypto::aws_lc_rs::default_provider())?
            .https_or_http()
            .enable_http1();

        Ok(match self.proxy.clone().map_or_else(ProxyConfig::from_env, Ok)? {
            ProxyConfig::NoProxy      => Connector::NoProxy(https_builder.wrap_connector(                  http )),
            ProxyConfig::SocksV5(uri) => Connector::SocksV5(https_builder.wrap_connector(SocksV5::new(uri, http))),
            ProxyConfig::SocksV4(uri) => Connector::SocksV4(https_builder.wrap_connector(SocksV4::new(uri, http))),
            ProxyConfig::Tunnel (uri) => Connector::Tunnel (https_builder.wrap_connector(Tunnel ::new(uri, http))),
        })
    }
}

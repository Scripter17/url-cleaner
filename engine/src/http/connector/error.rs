//! [`ConnectorError`].

use tower_service::Service;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::{HttpConnector, proxy::{SocksV5, SocksV4, Tunnel}};
use http::uri::Uri;

use crate::prelude::*;

/// The [`Service::Error`] for [`Connector`].
#[derive(Debug, Error)]
pub enum ConnectorError {
    /** [`Connector::NoProxy`]. */ #[error(transparent)] NoProxy(<HttpsConnector<        HttpConnector > as Service<Uri>>::Error),
    /** [`Connector::SocksV5`]. */ #[error(transparent)] SocksV5(<HttpsConnector<SocksV5<HttpConnector>> as Service<Uri>>::Error),
    /** [`Connector::SocksV4`]. */ #[error(transparent)] SocksV4(<HttpsConnector<SocksV4<HttpConnector>> as Service<Uri>>::Error),
    /** [`Connector::Tunnel`].  */ #[error(transparent)] Tunnel (<HttpsConnector<Tunnel <HttpConnector>> as Service<Uri>>::Error),
}

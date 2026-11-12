//! [`ConnectorFuture`].

use std::pin::{Pin, pin};
use std::task::{Poll, Context};

use tower_service::Service;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::{HttpConnector, proxy::{SocksV5, SocksV4, Tunnel}};
use http::uri::Uri;

use crate::prelude::*;

/// The [`Service::Future`] for [`Connector`].
pub enum ConnectorFuture {
    /** [`Connector::NoProxy`]. */ NoProxy(<HttpsConnector<        HttpConnector > as Service<Uri>>::Future),
    /** [`Connector::SocksV5`]. */ SocksV5(<HttpsConnector<SocksV5<HttpConnector>> as Service<Uri>>::Future),
    /** [`Connector::SocksV4`]. */ SocksV4(<HttpsConnector<SocksV4<HttpConnector>> as Service<Uri>>::Future),
    /** [`Connector::Tunnel`].  */ Tunnel (<HttpsConnector<Tunnel <HttpConnector>> as Service<Uri>>::Future),
}

impl std::fmt::Debug for ConnectorFuture {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoProxy(_) => write!(fmt, "NoProxy(..)"),
            Self::SocksV5(_) => write!(fmt, "SocksV5(..)"),
            Self::SocksV4(_) => write!(fmt, "SocksV4(..)"),
            Self::Tunnel (_) => write!(fmt, "Tunnel(..)" ),
        }
    }
}

impl std::future::Future for ConnectorFuture {
    type Output = Result<ConnectorResponse, ConnectorError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match &mut *self {
            Self::NoProxy(x) => std::future::Future::poll(pin!(x), cx).map_ok(ConnectorResponse::NoProxy).map_err(ConnectorError::NoProxy),
            Self::SocksV5(x) => std::future::Future::poll(pin!(x), cx).map_ok(ConnectorResponse::SocksV5).map_err(ConnectorError::SocksV5),
            Self::SocksV4(x) => std::future::Future::poll(pin!(x), cx).map_ok(ConnectorResponse::SocksV4).map_err(ConnectorError::SocksV4),
            Self::Tunnel (x) => std::future::Future::poll(pin!(x), cx).map_ok(ConnectorResponse::Tunnel ).map_err(ConnectorError::Tunnel ),
        }
    }
}

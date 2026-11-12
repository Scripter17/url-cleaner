//! [`Connector`].

use std::task::{Poll, Context};

use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::{HttpConnector, proxy::{SocksV5, SocksV4, Tunnel}};
use http::uri::Uri;

mod response;
mod error;
mod future;
mod config;
mod proxy_config;
mod bind_config;

pub use response::*;
pub use error::*;
pub use future::*;
pub use config::*;
pub use proxy_config::*;
pub use bind_config::*;

/// An absolutely abysmal, but functional, [`hyper_util::client::legacy::connect::Connect`].
#[derive(Debug, Clone)]
pub enum Connector {
    /** No proxy.    */ NoProxy(HttpsConnector<        HttpConnector >),
    /** [`SocksV5`]. */ SocksV5(HttpsConnector<SocksV5<HttpConnector>>),
    /** [`SocksV4`]. */ SocksV4(HttpsConnector<SocksV4<HttpConnector>>),
    /** [`Tunnel`].  */ Tunnel (HttpsConnector<Tunnel <HttpConnector>>),
}

impl tower_service::Service<Uri> for Connector {
    type Response = ConnectorResponse;
    type Error    = ConnectorError;
    type Future   = ConnectorFuture;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        match self {
            Self::NoProxy(x) => x.poll_ready(cx).map_err(ConnectorError::NoProxy),
            Self::SocksV5(x) => x.poll_ready(cx).map_err(ConnectorError::SocksV5),
            Self::SocksV4(x) => x.poll_ready(cx).map_err(ConnectorError::SocksV4),
            Self::Tunnel (x) => x.poll_ready(cx).map_err(ConnectorError::Tunnel ),
        }
    }

    fn call(&mut self, dst: http::uri::Uri) -> Self::Future {
        match self {
            Self::NoProxy(x) => ConnectorFuture::NoProxy(x.call(dst)),
            Self::SocksV5(x) => ConnectorFuture::SocksV5(x.call(dst)),
            Self::SocksV4(x) => ConnectorFuture::SocksV4(x.call(dst)),
            Self::Tunnel (x) => ConnectorFuture::Tunnel (x.call(dst)),
        }
    }
}

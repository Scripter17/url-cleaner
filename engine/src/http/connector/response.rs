//! [`ConnectorResponse`].

use std::pin::{Pin, pin};
use std::task::{Poll, Context};

use tower_service::Service;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::{HttpConnector, Connection, Connected, proxy::{SocksV5, SocksV4, Tunnel}};
use http::uri::Uri;

#[expect(unused_imports, reason = "Used in a doc comment.")]
use crate::prelude::*;

/// The [`Service::Response`] for [`Connector`].
#[derive(Debug)]
pub enum ConnectorResponse {
    /** [`Connector::NoProxy`]. */ NoProxy(<HttpsConnector<        HttpConnector > as Service<Uri>>::Response),
    /** [`Connector::SocksV5`]. */ SocksV5(<HttpsConnector<SocksV5<HttpConnector>> as Service<Uri>>::Response),
    /** [`Connector::SocksV4`]. */ SocksV4(<HttpsConnector<SocksV4<HttpConnector>> as Service<Uri>>::Response),
    /** [`Connector::Tunnel`].  */ Tunnel (<HttpsConnector<Tunnel <HttpConnector>> as Service<Uri>>::Response),
}

impl hyper::rt::Read for ConnectorResponse {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: hyper::rt::ReadBufCursor<'_>) -> Poll<Result<(), std::io::Error>> {
        match &mut *self {
            Self::NoProxy(x) => hyper::rt::Read::poll_read(pin!(x), cx, buf),
            Self::SocksV5(x) => hyper::rt::Read::poll_read(pin!(x), cx, buf),
            Self::SocksV4(x) => hyper::rt::Read::poll_read(pin!(x), cx, buf),
            Self::Tunnel (x) => hyper::rt::Read::poll_read(pin!(x), cx, buf),
        }
    }
}

impl hyper::rt::Write for ConnectorResponse {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<Result<usize, std::io::Error>> {
        match &mut *self {
            Self::NoProxy(x) => hyper::rt::Write::poll_write(pin!(x), cx, buf),
            Self::SocksV5(x) => hyper::rt::Write::poll_write(pin!(x), cx, buf),
            Self::SocksV4(x) => hyper::rt::Write::poll_write(pin!(x), cx, buf),
            Self::Tunnel (x) => hyper::rt::Write::poll_write(pin!(x), cx, buf),
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), std::io::Error>> {
        match &mut *self {
            Self::NoProxy(x) => hyper::rt::Write::poll_flush(pin!(x), cx),
            Self::SocksV5(x) => hyper::rt::Write::poll_flush(pin!(x), cx),
            Self::SocksV4(x) => hyper::rt::Write::poll_flush(pin!(x), cx),
            Self::Tunnel (x) => hyper::rt::Write::poll_flush(pin!(x), cx),
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), std::io::Error>> {
        match &mut *self {
            Self::NoProxy(x) => hyper::rt::Write::poll_shutdown(pin!(x), cx),
            Self::SocksV5(x) => hyper::rt::Write::poll_shutdown(pin!(x), cx),
            Self::SocksV4(x) => hyper::rt::Write::poll_shutdown(pin!(x), cx),
            Self::Tunnel (x) => hyper::rt::Write::poll_shutdown(pin!(x), cx),
        }
    }
}

impl Connection  for ConnectorResponse {
    fn connected(&self) -> Connected {
        match self {
            Self::NoProxy(x) => x.connected(),
            Self::SocksV5(x) => x.connected(),
            Self::SocksV4(x) => x.connected(),
            Self::Tunnel (x) => x.connected(),
        }
    }
}

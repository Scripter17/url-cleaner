//! Site.

use crate::prelude::*;

/// Assert Site is offline.
pub fn assert_no_site() {
    if std::net::TcpStream::connect("127.0.0.1:9148").is_ok() {
        panic!("Site is already started.");
    }
}

/// Await Site.
pub fn await_site(child: &mut std::process::Child) {
    while std::net::TcpStream::connect("127.0.0.1:9148").is_err() {
        if child.try_wait().unwrap().is_some() {
            panic!("Site failed to start.");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
/// The protocol to use.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Protocol {
    /** HTTP.  */ Http ,
    /** HTTPS. */ Https,
    /** WS.    */ Ws   ,
    /** WSS.   */ Wss  ,
}

impl Protocol {
    /// If it has TLS.
    pub fn is_tls(self) -> bool {
        matches!(self, Self::Https | Self::Wss)
    }

    /// The endpoint.
    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Http  => "http://127.0.0.1:9148",
            Self::Https => "https://127.0.0.1:9148",
            Self::Ws    => "ws://127.0.0.1:9148",
            Self::Wss   => "wss://127.0.0.1:9148",
        }
    }

    /// The name as kebab case.
    pub fn kebab(self) -> &'static str {
        match self {
            Self::Http  => "http",
            Self::Https => "https",
            Self::Ws    => "ws",
            Self::Wss   => "wss",
        }
    }

    /// The name as upper.
    pub fn upper(self) -> &'static str {
        match self {
            Self::Http  => "HTTP",
            Self::Https => "HTTPS",
            Self::Ws    => "WS",
            Self::Wss   => "WSS",
        }
    }
}

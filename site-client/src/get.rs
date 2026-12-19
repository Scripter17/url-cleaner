//! Get.

use super::prelude::*;

use hyper_util::{client::legacy::{Client, connect::HttpConnector}, rt::TokioExecutor};
use http_body_util::BodyExt;
use tokio::io::AsyncWriteExt;

use better_url::prelude::*;

/// Get information from URL Cleaner Site.
#[derive(Debug, Parser)]
pub struct Args {
    /// The thing to get.
    pub thing: Thing,
    /// The instance.
    #[arg(default_value = "http://127.0.0.1:9149")]
    pub instance: BetterUrl,
}

/// What to get.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Thing {
    /** `/`           */ Index     ,
    /** `/info`       */ Info      ,
    /** `/cleaner`    */ Cleaner   ,
    /** `/profiles`   */ Profiles  ,
    /** `/userscript` */ Userscript,
}

impl Args {
    /// Do the command.
    pub async fn r#do(self) {
        let mut instance = self.instance;

        instance.set_path(match self.thing {
            Thing::Index      => "/",
            Thing::Info       => "/info",
            Thing::Cleaner    => "/cleaner",
            Thing::Profiles   => "/profiles",
            Thing::Userscript => "/userscript",
        }).unwrap();

        let mut res = match instance.scheme_str() {
            "http"  => Client::builder(TokioExecutor::new()).build::<_, String>(HttpConnector::new()).get(instance.as_str().parse().unwrap()).await.unwrap(),
            "https" => {
                let connector = hyper_rustls::HttpsConnectorBuilder::new().with_provider_and_native_roots(rustls::crypto::aws_lc_rs::default_provider()).expect("No native root CA certificates found.").https_only().enable_http1().build();

                Client::builder(TokioExecutor::new()).build::<_, String>(connector).get(instance.as_str().parse().unwrap()).await.unwrap()
            },
            scheme => panic!("Invalid scheme {scheme}")
        };

        assert_eq!(res.status(), 200);

        let mut stdout = tokio::io::stdout();
        let mut append_newline = false;

        while let Some(frame) = res.body_mut().frame().await {
            if let Ok(chunk) = frame.unwrap().into_data() {
                append_newline = !chunk.ends_with(b"\n");
                stdout.write_all(&chunk).await.unwrap();
                stdout.flush().await.unwrap();
            }
        }

        if append_newline {
            stdout.write_all(b"\n").await.unwrap();
            stdout.flush().await.unwrap();
        }
    }
}

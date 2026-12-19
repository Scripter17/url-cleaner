//! HTTP.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use hyper::{Request, body::Frame};
use http_body_util::BodyExt;
use bytes::Bytes;

use hyper_util::{client::legacy::{Client, connect::HttpConnector}, rt::TokioExecutor};

use better_url::prelude::*;

/// Do an HTTP connection.
pub async fn r#do(instance: BetterUrl) {
    let (mut sender, body) = http_body_util::channel::Channel::<Bytes>::new(1);

    let sender = tokio::spawn(async move {
        let mut stdin = tokio::io::stdin();
        let mut buf   = Vec::new();
        let mut timer = std::time::Instant::now();

        loop {
            let read = stdin.read_buf(&mut buf).await.unwrap();

            if (read == 0 || buf.len() >= 65_536 || timer.elapsed() > std::time::Duration::from_millis(1)) && !buf.is_empty() {
                sender.send(Frame::data(Bytes::copy_from_slice(&buf))).await.unwrap();
                buf.clear();
                timer = std::time::Instant::now();
            }

            if read == 0 {
                break;
            }
        }
    });

    // Building an HttpsConnector is very expensive, and so should only be done when needed.

    let mut res = match instance.scheme_str() {
        "http"  => Client::builder(TokioExecutor::new()).build(HttpConnector ::new()).request(Request::builder().uri(instance.as_str()).method("POST").body(body).unwrap()).await.unwrap(),
        "https" => {
            let connector = hyper_rustls::HttpsConnectorBuilder::new().with_provider_and_native_roots(rustls::crypto::aws_lc_rs::default_provider()).expect("No native root CA certificates found.").https_only().enable_http1().build();

            Client::builder(TokioExecutor::new()).build(connector).request(Request::builder().uri(instance.as_str()).method("POST").body(body).unwrap()).await.unwrap()
        },
        _ => unreachable!()
    };

    assert_eq!(res.status(), 200);

    let receiver = tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();

        while let Some(frame) = res.body_mut().frame().await {
            if let Ok(chunk) = frame.unwrap().into_data() {
                stdout.write_all(&chunk).await.unwrap();
                stdout.flush().await.unwrap();
            }
        }
    });

    tokio::try_join!(sender, receiver).expect("???");
}

//! HTTP.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use hyper::{Request, body::Frame};
use http_body_util::BodyExt;
use futures_util::StreamExt;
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

    let res = match instance.scheme_str() {
        "http"  => Client::builder(TokioExecutor::new()).build(HttpConnector ::new()).request(Request::builder().uri(instance.as_str()).method("POST").body(body).unwrap()),
        "https" => {
            let connector = hyper_rustls::HttpsConnectorBuilder::new().with_native_roots().expect("No native root CA certificates found.").https_only().enable_all_versions().build();

            Client::builder(TokioExecutor::new()).build(connector).request(Request::builder().uri(instance.as_str()).method("POST").body(body).unwrap())
        },
        _ => unreachable!()
    }.await.unwrap();

    assert_eq!(res.status(), 200);

    let receiver = tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        let mut data = res.into_body().into_data_stream();

        while let Some(buf) = data.next().await {
            stdout.write_all(&buf.unwrap()).await.unwrap();
            stdout.flush().await.unwrap();
        }
    });

    tokio::try_join!(sender, receiver).expect("???");
}

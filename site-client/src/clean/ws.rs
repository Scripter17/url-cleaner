//! WebSockets.

use tokio_tungstenite::tungstenite;
use tungstenite::Message;
use futures_util::{StreamExt, SinkExt};
use tokio::io::AsyncReadExt;
use bytes::Bytes;

use better_url::prelude::*;

/// Do a WebSocket connection.
pub async fn r#do(instance: BetterUrl) {
    let (websocket, response) = tokio_tungstenite::connect_async(instance.as_str()).await.unwrap();

    assert_eq!(response.status(), 101);

    let (mut sink, mut stream) = websocket.split();

    let input = tokio::spawn(async move {
        let mut stdin = tokio::io::stdin();
        let mut buf   = Vec::new();
        let mut timer = std::time::Instant::now();
        let mut lines = 0;

        loop {
            let read = stdin.read_buf(&mut buf).await.unwrap();

            if read == 0 {
                if !buf.is_empty() {
                    sink.send(Bytes::copy_from_slice(&buf).into()).await.unwrap();

                    lines += better_url::util::MemchrLines {remainder: Some(&buf)}.filter(|line| !line.is_empty()).count();
                }

                break
            }

            if (buf.len() >= 65_536 || timer.elapsed() > std::time::Duration::from_millis(1)) && let Some(i) = better_url::util::memrchr(&buf, b'\n') {
                let bytes = Bytes::copy_from_slice(&buf[..i]);

                sink.send(bytes.into()).await.unwrap();

                lines += better_url::util::MemchrLines {remainder: Some(&buf[..i])}.filter(|line| !line.is_empty()).count();

                buf.drain(..=i);

                timer = std::time::Instant::now();
            }
        }

        sink.send(Message::Close(None)).await.unwrap();
        sink.flush().await.unwrap();

        lines
    });

    let output = tokio::spawn(async move {
        let mut lines = 0;

        while let Some(msg) = stream.next().await {
            match msg {
                Ok(Message::Text(x)) => {
                    println!("{x}");
                    lines += better_url::util::MemchrLines {remainder: Some(x.as_ref())}.count();
                },
                Ok(Message::Close(_)) => break,

                // TODO: Remove when Axum gets https://github.com/snapview/tungstenite-rs/pull/563
                // This'll also let me remove line counting.
                Err(tungstenite::error::Error::Io(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => panic!("{e:?}"),

                _ => {},
            }
        }

        lines
    });

    let (input_lines, output_lines) = tokio::try_join!(input, output).unwrap();

    assert_eq!(input_lines, output_lines, "Sent {input_lines} input lines but only got {output_lines} output lines");
}

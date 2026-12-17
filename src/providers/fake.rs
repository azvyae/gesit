//! A server for tests: answers one request after the other with what it was
//! given, and passes on what it was asked.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// Reads one request whole: a connection closed with something unread would
/// take the answer with it.
async fn request(stream: &mut tokio::net::TcpStream) -> String {
    let mut read = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let text = String::from_utf8_lossy(&read).into_owned();
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, length)| length.trim().parse::<usize>().ok())
                .unwrap_or(0);
            if body.len() >= length {
                return text;
            }
        }
        match stream.read(&mut chunk).await {
            Ok(n) if n > 0 => read.extend_from_slice(&chunk[..n]),
            _ => return text,
        }
    }
}

/// Starts a server that gives these answers in turn and then no more. Returns
/// its address and the requests that reach it, headers included.
pub async fn server(answers: Vec<(u16, String)>) -> (String, UnboundedReceiver<String>) {
    slow_server(answers, Duration::ZERO).await
}

/// The same, taking its time over each.
pub async fn slow_server(
    answers: Vec<(u16, String)>,
    pause: Duration,
) -> (String, UnboundedReceiver<String>) {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = unbounded_channel();
    tokio::spawn(async move {
        for (status, body) in answers {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let _ = tx.send(request(&mut stream).await);
            tokio::time::sleep(pause).await;
            let kind = if body.starts_with('{') {
                "application/json"
            } else {
                "text/event-stream"
            };
            let head = format!(
                "HTTP/1.1 {status} Answer\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes()).await;
            let _ = stream.write_all(body.as_bytes()).await;
        }
    });
    (base, rx)
}

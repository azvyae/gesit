//! `gesit browser-host`: what the browser starts for the companion extension
//! (native messaging), and all that stands between the two. Each message of
//! the browser is its length in four bytes and then JSON; each of Gesit's is a
//! line of JSON. It ends when the browser closes it.
//!
//! The browser can be open without Gesit. Then this says so to the extension
//! and looks again every few seconds.

use std::future::Future;
use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

use crate::ipc::Request;

/// The most a browser takes from a host in one message.
const TO_BROWSER: usize = 1 << 20;
/// The most taken from the browser: a picture of a page.
const FROM_BROWSER: usize = 32 << 20;
const RETRY: Duration = Duration::from_secs(3);

/// Whether a browser started this. It says nothing of a command: Chrome and
/// its relatives give the extension's address, Firefox the manifest's path and
/// the extension's id.
pub fn started_by_browser(args: &[String]) -> bool {
    args.first()
        .is_some_and(|arg| arg.starts_with("chrome-extension://"))
        || matches!(args, [manifest, id, ..]
            if manifest.ends_with(".json") && id == crate::connect::GECKO_ID)
}

async fn read_frame(from: &mut (impl AsyncRead + Unpin)) -> Result<Option<Value>> {
    let mut length = [0; 4];
    match from.read_exact(&mut length).await {
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        other => other?,
    };
    // In the machine's own order, as the browsers document it.
    let length = u32::from_ne_bytes(length) as usize;
    if length > FROM_BROWSER {
        bail!("the browser sent a message of {length} bytes");
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body).await?;
    Ok(Some(serde_json::from_slice(&body)?))
}

async fn write_frame(to: &mut (impl AsyncWrite + Unpin), message: &Value) -> Result<()> {
    let body = serde_json::to_vec(message)?;
    to.write_all(&(body.len() as u32).to_ne_bytes()).await?;
    to.write_all(&body).await?;
    Ok(to.flush().await?)
}

/// Passes messages on until the browser closes its side. `connect` opens the
/// way to the running Gesit.
async fn relay<S, F>(
    mut from: impl AsyncRead + Unpin + Send + 'static,
    mut to: impl AsyncWrite + Unpin,
    connect: impl Fn() -> F,
    retry: Duration,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Send + 'static,
    F: Future<Output = std::io::Result<S>>,
{
    // The extension speaks first and says which browser it is in.
    let Some(hello) = read_frame(&mut from).await? else {
        return Ok(());
    };
    let browser = hello["browser"].as_str().unwrap_or_default().to_string();
    // So that Gesit can start this browser when it is closed.
    crate::wake::remember(&browser);
    let (frames_tx, mut frames) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok(Some(frame)) = read_frame(&mut from).await {
            if frames_tx.send(frame).is_err() {
                break;
            }
        }
    });

    loop {
        if let Ok(stream) = connect().await {
            let (read, mut write) = tokio::io::split(stream);
            let hello = serde_json::to_string(&Request::Companion {
                browser: browser.clone(),
            })?;
            let mut open = write
                .write_all(format!("{hello}\n").as_bytes())
                .await
                .is_ok();
            let mut lines = BufReader::new(read).lines();
            while open {
                tokio::select! {
                    frame = frames.recv() => {
                        let Some(frame) = frame else { return Ok(()) };
                        // Answers, and what is in front of the browser.
                        if frame["type"] == "result" || frame["type"] == "front" {
                            open = write.write_all(format!("{frame}\n").as_bytes()).await.is_ok();
                        }
                    }
                    line = lines.next_line() => {
                        let Ok(Some(line)) = line else { break };
                        let Ok(message) = serde_json::from_str::<Value>(&line) else { continue };
                        // A Gesit of before the companion answers with an
                        // error and hangs up.
                        if message["type"] == "ready" || message["type"] == "tool" {
                            if line.len() < TO_BROWSER {
                                write_frame(&mut to, &message).await?;
                                continue;
                            }
                            let refused = json!({
                                "type": "result", "id": message["id"], "ok": false,
                                "error": "that is too much for the browser in one go",
                            });
                            open = write.write_all(format!("{refused}\n").as_bytes()).await.is_ok();
                        }
                    }
                }
            }
        }
        write_frame(&mut to, &json!({"type": "gone"})).await?;
        let pause = tokio::time::sleep(retry);
        tokio::pin!(pause);
        loop {
            tokio::select! {
                // An answer to a call nobody waits for any more.
                frame = frames.recv() => if frame.is_none() { return Ok(()) },
                _ = &mut pause => break,
            }
        }
    }
}

/// Serves the browser that started this.
pub fn serve() -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let done = runtime.block_on(relay(
        tokio::io::stdin(),
        tokio::io::stdout(),
        crate::pipe::connect_both_ways,
        RETRY,
    ));
    // Reading standard input cannot be broken off, and must not be waited for.
    runtime.shutdown_background();
    done
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use tokio::io::{DuplexStream, duplex};

    use super::*;

    #[tokio::test]
    async fn a_message_is_its_length_and_then_its_json() {
        let mut sent = Vec::new();
        let message = json!({"type": "tool", "name": "caf\u{e9}"});
        write_frame(&mut sent, &message).await.unwrap();
        let length = u32::from_ne_bytes(sent[..4].try_into().unwrap()) as usize;
        assert_eq!(length, sent.len() - 4);
        let mut from = sent.as_slice();
        assert_eq!(read_frame(&mut from).await.unwrap(), Some(message));
        assert_eq!(read_frame(&mut from).await.unwrap(), None);
        // Neither half a message nor one without end is waited for.
        assert!(read_frame(&mut &sent[..9]).await.is_err());
        let huge = u32::MAX.to_ne_bytes();
        assert!(read_frame(&mut huge.as_slice()).await.is_err());
        assert!(
            read_frame(&mut [1, 0, 0, 0, b'x'].as_slice())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn it_passes_calls_and_answers_on_and_finds_gesit_again() {
        let (mut browser, host) = duplex(1 << 16);
        let (host_in, host_out) = tokio::io::split(host);
        let (gesit_tx, mut gesits) = mpsc::unbounded_channel::<DuplexStream>();
        let tries = Mutex::new(0);
        let connect = || {
            let mut tries = tries.lock().unwrap();
            *tries += 1;
            // Not there at first, there twice after that.
            let there = *tries > 1;
            let gesit_tx = gesit_tx.clone();
            async move {
                if !there {
                    return Err(std::io::ErrorKind::NotFound.into());
                }
                let (ours, theirs) = duplex(1 << 16);
                let _ = gesit_tx.send(theirs);
                Ok(ours)
            }
        };
        let relaying = relay(host_in, host_out, connect, Duration::from_millis(5));
        let talk = async {
            write_frame(&mut browser, &json!({"type": "hello", "browser": "Chrome"}))
                .await
                .unwrap();
            assert_eq!(
                read_frame(&mut browser).await.unwrap().unwrap()["type"],
                "gone"
            );
            for round in 0..2 {
                let mut gesit = BufReader::new(gesits.recv().await.unwrap());
                let mut line = String::new();
                gesit.read_line(&mut line).await.unwrap();
                assert_eq!(
                    serde_json::from_str::<Request>(&line).unwrap(),
                    Request::Companion {
                        browser: "Chrome".into()
                    }
                );
                let call = json!({"type": "tool", "id": round, "name": "tabs_list", "args": {}});
                gesit
                    .write_all(format!("{{\"type\":\"ready\"}}\n{call}\n").as_bytes())
                    .await
                    .unwrap();
                assert_eq!(
                    read_frame(&mut browser).await.unwrap().unwrap()["type"],
                    "ready"
                );
                assert_eq!(read_frame(&mut browser).await.unwrap(), Some(call));
                let answer = json!({"type": "result", "id": round, "ok": true, "text": "a\nb"});
                write_frame(&mut browser, &answer).await.unwrap();
                line.clear();
                gesit.read_line(&mut line).await.unwrap();
                assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), answer);
                // Gesit ends: the extension hears of it.
                drop(gesit);
                assert_eq!(
                    read_frame(&mut browser).await.unwrap().unwrap()["type"],
                    "gone"
                );
            }
            drop(browser);
        };
        let (relayed, ()) = tokio::join!(relaying, talk);
        relayed.unwrap();
    }

    #[test]
    fn a_browser_names_no_command() {
        let args = |line: &str| -> Vec<String> { line.split(' ').map(str::to_string).collect() };
        assert!(started_by_browser(&args("chrome-extension://abc/")));
        assert!(started_by_browser(&args(
            "chrome-extension://abc/ --parent-window=0"
        )));
        assert!(started_by_browser(&args(&format!(
            "/home/u/.mozilla/x.json {}",
            crate::connect::GECKO_ID
        ))));
        assert!(!started_by_browser(&args("ask chrome-extension://abc/")));
        assert!(!started_by_browser(&[]));
    }
}

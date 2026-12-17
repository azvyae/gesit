//! How the `gesit` command and the settings window reach the background
//! process: a Unix socket only the user can open on Linux and macOS, a named
//! pipe on Windows, which lets only its creator write unless told otherwise.
//! Both carry the same lines of JSON.

use std::io::{self, Write};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

use crate::config;

/// One connection, on the side that asks.
#[cfg(unix)]
pub type Client = std::os::unix::net::UnixStream;
#[cfg(windows)]
pub type Client = std::fs::File;

/// One connection, on the side of the background process.
#[cfg(unix)]
pub type Stream = tokio::net::UnixStream;
#[cfg(windows)]
pub type Stream = tokio::net::windows::named_pipe::NamedPipeServer;

#[cfg(windows)]
fn pipe_name() -> String {
    format!(r"\\.\pipe\gesit-{}", config::user())
}

/// Connects to a running Gesit.
#[cfg(unix)]
pub fn connect() -> io::Result<Client> {
    // In a folder somebody else made, whoever answers is not Gesit.
    let dir = config::runtime_dir();
    if dir.exists() {
        crate::private::own(&dir).map_err(io::Error::other)?;
    }
    Client::connect(config::socket_path())
}

#[cfg(windows)]
pub fn connect() -> io::Result<Client> {
    // Windows says "busy" (231) in the moment between one connection being
    // taken and the pipe being ready for the next.
    const BUSY: i32 = 231;
    let mut tries = 0;
    loop {
        let opened = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(pipe_name());
        match opened {
            Err(e) if e.raw_os_error() == Some(BUSY) && tries < 40 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(10));
            }
            other => return other,
        }
    }
}

/// The same connection for who has to send while it waits for something to
/// arrive, which one handle of a Windows pipe can only do without blocking.
#[cfg(unix)]
pub async fn connect_both_ways() -> io::Result<tokio::net::UnixStream> {
    let client = connect()?;
    client.set_nonblocking(true)?;
    tokio::net::UnixStream::from_std(client)
}

#[cfg(windows)]
pub async fn connect_both_ways() -> io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    tokio::net::windows::named_pipe::ClientOptions::new().open(pipe_name())
}

/// Closes a connection that somebody else may be waiting on. A Windows pipe
/// closes only when the process that holds it ends.
pub fn hang_up(client: &Client) {
    #[cfg(unix)]
    let _ = client.shutdown(std::net::Shutdown::Both);
    #[cfg(windows)]
    let _ = client;
}

/// Bounds how long a request may hang on a Gesit that has stopped
/// answering. Windows pipes take no such limit; there the pipe breaks when
/// the process is gone.
pub fn limit(client: &Client, read: Duration, write: Duration) -> io::Result<()> {
    #[cfg(unix)]
    {
        client.set_read_timeout(Some(read))?;
        client.set_write_timeout(Some(write))?;
    }
    #[cfg(windows)]
    let _ = (client, read, write);
    Ok(())
}

/// Where the background process takes connections.
pub struct Listener {
    #[cfg(unix)]
    inner: tokio::net::UnixListener,
    #[cfg(windows)]
    next: Stream,
}

impl Listener {
    /// Starts taking connections. Fails when a Gesit is already running.
    #[cfg(unix)]
    pub async fn bind() -> Result<Self> {
        use std::os::unix::fs::PermissionsExt;
        crate::private::runtime_folder(&config::runtime_dir())?;
        let socket = config::socket_path();
        if tokio::net::UnixStream::connect(&socket).await.is_ok() {
            anyhow::bail!("gesit is already running (it is in the system tray)");
        }
        let _ = std::fs::remove_file(&socket);
        let inner = tokio::net::UnixListener::bind(&socket)
            .with_context(|| format!("could not listen on {}", socket.display()))?;
        let _ = std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600));
        Ok(Self { inner })
    }

    #[cfg(windows)]
    pub async fn bind() -> Result<Self> {
        use tokio::net::windows::named_pipe::ServerOptions;
        let dir = config::runtime_dir();
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("could not create {}", dir.display()))?;
        // Only the first process may create the pipe: a second Gesit is
        // refused here.
        let next = ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .create(pipe_name())
            .context("gesit is already running, or its pipe could not be made")?;
        Ok(Self { next })
    }

    #[cfg(unix)]
    pub async fn accept(&mut self) -> io::Result<Stream> {
        loop {
            let stream = self.inner.accept().await?.0;
            // The folder and the socket are closed to others already; this
            // holds even where a file system ignores that.
            match stream.peer_cred() {
                Ok(peer) if peer.uid() == crate::private::user_id() => return Ok(stream),
                _ => crate::log!("refused a connection from another user"),
            }
        }
    }

    #[cfg(windows)]
    pub async fn accept(&mut self) -> io::Result<Stream> {
        use tokio::net::windows::named_pipe::ServerOptions;
        self.next.connect().await?;
        // Each connection uses up one instance of the pipe; the next
        // caller needs a fresh one.
        let fresh = ServerOptions::new()
            .reject_remote_clients(true)
            .create(pipe_name())?;
        Ok(std::mem::replace(&mut self.next, fresh))
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        #[cfg(unix)]
        let _ = std::fs::remove_file(config::socket_path());
    }
}

// --- The one settings window ---------------------------------------------

/// Blocks until a newer settings window asks this one to close. False when
/// that can no longer happen.
pub type Replaced = Box<dyn FnOnce() -> bool + Send>;

#[cfg(unix)]
fn window_socket() -> std::path::PathBuf {
    config::runtime_dir().join("window.sock")
}

/// Windows has no socket files: the window listens on a port of this
/// machine only and leaves its number here.
#[cfg(windows)]
fn window_port_file() -> std::path::PathBuf {
    config::runtime_dir().join("window.port")
}

/// Makes this the one settings window. A window that is already open is
/// told to close: the new one was opened by the user just now, so it is the
/// one the desktop will bring to the front.
#[cfg(unix)]
pub fn claim_window() -> Option<Replaced> {
    use std::os::unix::net::{UnixListener, UnixStream};
    let path = window_socket();
    crate::private::runtime_folder(&config::runtime_dir()).ok()?;
    if let Ok(mut old) = UnixStream::connect(&path) {
        let _ = old.write_all(b"close\n");
        let deadline = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < deadline && UnixStream::connect(&path).is_ok() {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).ok()?;
    Some(Box::new(move || listener.accept().is_ok()))
}

#[cfg(windows)]
pub fn claim_window() -> Option<Replaced> {
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    let file = window_port_file();
    let _ = std::fs::create_dir_all(config::runtime_dir());
    let old = std::fs::read_to_string(&file)
        .ok()
        .and_then(|port| port.trim().parse::<u16>().ok());
    if let Some(port) = old
        && let Ok(mut old) = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
    {
        let _ = old.write_all(b"close\n");
        let deadline = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < deadline && TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_ok() {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    std::fs::write(&file, port.to_string()).ok()?;
    Some(Box::new(move || listener.accept().is_ok()))
}

/// Gives up being the one settings window, when it closes by itself.
pub fn release_window() {
    #[cfg(unix)]
    let _ = std::fs::remove_file(window_socket());
    #[cfg(windows)]
    let _ = std::fs::remove_file(window_port_file());
}

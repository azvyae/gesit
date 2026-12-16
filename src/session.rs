//! The lock state of the user's graphical session. Gesit does not listen or
//! act while the screen is locked: nobody who should be giving it requests
//! is there, and somebody who should not might be.
//!
//! Linux tells it through logind, as it happens. macOS and Windows do not
//! announce it to a program without a window, so there it is asked for
//! every few seconds.

use tokio::sync::watch;

#[cfg(target_os = "linux")]
use anyhow::Result;
#[cfg(target_os = "linux")]
use ashpd::zbus::{Connection, OwnedObjectPath, Proxy};
#[cfg(target_os = "linux")]
use futures_util::StreamExt;

#[cfg(target_os = "linux")]
const LOGIND: &str = "org.freedesktop.login1";
#[cfg(target_os = "linux")]
const LOCKED: &str = "LockedHint";

/// The session a process started from the desktop belongs to.
#[cfg(target_os = "linux")]
async fn session() -> Result<Proxy<'static>> {
    let bus = Connection::system().await?;
    let manager = Proxy::new(
        &bus,
        LOGIND,
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )
    .await?;
    let path: OwnedObjectPath = manager.call("GetSession", &("auto",)).await?;
    Ok(Proxy::new(&bus, LOGIND, path, "org.freedesktop.login1.Session").await?)
}

/// Follows the screen lock. The receiver holds true while the session is
/// locked. Where logind cannot tell, the session counts as unlocked and the
/// channel closes.
#[cfg(target_os = "linux")]
pub async fn watch_lock() -> watch::Receiver<bool> {
    let (tx, rx) = watch::channel(false);
    let session = match session().await {
        Ok(session) => session,
        Err(e) => {
            crate::log!("cannot follow the screen lock: {e:#}");
            return rx;
        }
    };
    if let Ok(locked) = session.get_property::<bool>(LOCKED).await {
        tx.send_replace(locked);
    }
    tokio::spawn(async move {
        let mut changes = session.receive_property_changed::<bool>(LOCKED).await;
        while let Some(change) = changes.next().await {
            if let Ok(locked) = change.get().await {
                tx.send_if_modified(|now| std::mem::replace(now, locked) != locked);
            }
        }
    });
    rx
}

/// Follows the screen lock by asking the system every few seconds. The
/// receiver holds true while the session is locked.
#[cfg(not(target_os = "linux"))]
pub async fn watch_lock() -> watch::Receiver<bool> {
    const EVERY: std::time::Duration = std::time::Duration::from_secs(3);
    let ask = || async {
        tokio::task::spawn_blocking(crate::os::screen_locked)
            .await
            .unwrap_or(false)
    };
    let (tx, rx) = watch::channel(ask().await);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(EVERY).await;
            let locked = ask().await;
            tx.send_if_modified(|now| std::mem::replace(now, locked) != locked);
            if tx.is_closed() {
                break;
            }
        }
    });
    rx
}

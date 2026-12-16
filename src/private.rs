//! Files nobody else on the computer may read: settings, what Gesit
//! remembers, a meeting, the log, the permission to see the screen. On Linux
//! and macOS each is made for its owner only; on Windows the user's own
//! folders already are.

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result};

/// Makes a folder for the user only, with whatever is missing above it. One
/// that exists is closed to others if it is the user's own.
pub fn folder(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
            .with_context(|| format!("could not create {}", dir.display()))?;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
    Ok(())
}

/// Opens a file for writing from the start, readable by the user only.
pub fn create(path: &Path) -> Result<File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options
        .open(path)
        .with_context(|| format!("could not write {}", path.display()))?;
    // One that was there before keeps its permissions unless told.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
    }
    Ok(file)
}

pub fn write(path: &Path, content: impl AsRef<[u8]>) -> Result<()> {
    use std::io::Write;
    create(path)?
        .write_all(content.as_ref())
        .with_context(|| format!("could not write {}", path.display()))
}

/// Closes a file that may have been made before Gesit did so, or by hand,
/// such as the one the user keeps API keys in.
pub fn close(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.is_file() {
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// The user this process runs as.
#[cfg(unix)]
pub fn user_id() -> u32 {
    rustix::process::geteuid().as_raw()
}

/// Makes the folder for the socket and scratch files, and refuses one that
/// is not the user's own. Without `XDG_RUNTIME_DIR` it stands in `/tmp`,
/// where anyone could have put a folder or a link of that name first.
pub fn runtime_folder(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    if std::fs::symlink_metadata(dir).is_ok() {
        own(dir)?;
    }
    folder(dir)?;
    #[cfg(unix)]
    own(dir)?;
    Ok(())
}

/// Fails unless `dir` is a real folder that belongs to this user.
#[cfg(unix)]
pub fn own(dir: &Path) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let about = std::fs::symlink_metadata(dir)
        .with_context(|| format!("could not look at {}", dir.display()))?;
    if !about.is_dir() || about.uid() != user_id() {
        anyhow::bail!(
            "{} is not a folder of your own: remove it and start Gesit again",
            dir.display()
        );
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn what_is_written_is_for_the_user_only() {
        let root = std::env::temp_dir().join(format!("gesit-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("a/b");
        folder(&dir).unwrap();
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(mode(&root), 0o700);

        let file = dir.join("token");
        write(&file, "one").unwrap();
        assert_eq!(mode(&file), 0o600);
        // A file and a folder left open by an earlier version are closed.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        write(&file, "2").unwrap();
        runtime_folder(&dir).unwrap();
        assert_eq!(mode(&file), 0o600);
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "2");

        // A link where the folder should be is somebody's trick.
        let link = root.join("link");
        symlink(&dir, &link).unwrap();
        assert!(runtime_folder(&link).is_err());
        assert!(own(&file).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }
}

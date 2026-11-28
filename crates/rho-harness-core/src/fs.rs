//! Crash-safe replacement of rho state files.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Tests skip fsync: it costs hundreds of milliseconds per call on macOS and proves nothing in-process.
pub const FSYNC_ENABLED: bool = !cfg!(any(test, feature = "skip-fsync"));

/// Replaces `path` with `contents` via a same-directory temp file, fsync, and rename.
///
/// The temp file is created with `mode` (unix permission bits) and chmod'ed explicitly,
/// so the replacement carries that mode even when the previous file was more permissive.
pub fn write_atomic(path: &Path, contents: &[u8], mode: u32) -> io::Result<()> {
    replace_atomic(path, contents, mode, |_| Ok(())).map(drop)
}

/// Like `write_atomic`, but runs `before_rename` on the written temp file, which fails the
/// replacement if it errs, and returns that file once it has replaced `path`.
pub fn replace_atomic(
    path: &Path,
    contents: &[u8],
    mode: u32,
    before_rename: impl FnOnce(&File) -> io::Result<()>,
) -> io::Result<File> {
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = match target.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    std::fs::create_dir_all(&dir)?;
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let temp = dir.join(format!(".{name}.{}.tmp", uuid::Uuid::new_v4()));
    let result = write_temp_then_rename(&temp, &target, &dir, contents, mode, before_rename);
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

pub(crate) fn read_to_string_if_exists(path: &Path) -> io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Async wrapper that keeps the blocking filesystem work off the runtime threads.
pub async fn write_atomic_async(path: &Path, contents: Vec<u8>, mode: u32) -> io::Result<()> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || write_atomic(&path, &contents, mode))
        .await
        .map_err(io::Error::other)?
}

fn write_temp_then_rename(
    temp: &Path,
    target: &Path,
    dir: &Path,
    contents: &[u8],
    mode: u32,
    before_rename: impl FnOnce(&File) -> io::Result<()>,
) -> io::Result<File> {
    let mut file = create_temp(temp, mode)?;
    file.write_all(contents)?;
    if FSYNC_ENABLED {
        file.sync_all()?;
    }
    before_rename(&file)?;
    std::fs::rename(temp, target)?;
    sync_dir(dir)?;
    Ok(file)
}

fn create_temp(temp: &Path, mode: u32) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(mode);
        let file = options.open(temp)?;
        file.set_permissions(std::fs::Permissions::from_mode(mode))?;
        Ok(file)
    }
    #[cfg(not(unix))]
    {
        let _ = mode;
        options.open(temp)
    }
}

fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    if FSYNC_ENABLED {
        File::open(dir)?.sync_all()?;
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::temp_dir;

    #[cfg(unix)]
    #[test]
    fn replaces_permissive_file_with_requested_mode_and_no_leftover_temp() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir();
        let path = dir.join("state.json");
        std::fs::write(&path, b"old").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

        write_atomic(&path, b"secret", 0o600).unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"secret");
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["state.json".to_string()]);
    }

    #[tokio::test]
    async fn writes_create_missing_parents_and_report_blocked_parent() {
        let dir = temp_dir();
        let sync_path = dir.join("sync").join("index.json");
        write_atomic(&sync_path, b"{}", 0o600).unwrap();
        assert_eq!(std::fs::read(&sync_path).unwrap(), b"{}");

        let nested = dir.join("nested").join("index.json");
        write_atomic_async(&nested, b"{}".to_vec(), 0o600).await.unwrap();
        assert_eq!(std::fs::read(&nested).unwrap(), b"{}");

        let blocker = dir.join("blocker");
        std::fs::write(&blocker, b"file").unwrap();
        let blocked = write_atomic_async(&blocker.join("child.json"), b"{}".to_vec(), 0o600).await;
        assert!(blocked.is_err());
    }
}

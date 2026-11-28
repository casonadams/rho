use std::ffi::OsString;
use std::ops::Deref;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Sets process environment variables until dropped, then restores each one's previous value or unsets it.
/// The lock serializes environment changes across parallel tests, so tests that read these variables must hold it too.
#[derive(Debug)]
pub struct EnvVarGuard {
    saved: Vec<(&'static str, Option<OsString>)>,
    _lock: MutexGuard<'static, ()>,
}

impl EnvVarGuard {
    pub fn set(name: &'static str, value: &str) -> Self {
        Self::set_all(&[(name, Some(value))])
    }

    /// Applies every change under one lock acquisition; a `None` value unsets the variable.
    pub fn set_all(changes: &[(&'static str, Option<&str>)]) -> Self {
        let lock = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let mut saved = Vec::with_capacity(changes.len());
        for &(name, value) in changes {
            saved.push((name, std::env::var_os(name)));
            // SAFETY: every environment write in these tests happens under ENV_LOCK.
            unsafe {
                match value {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
        Self { saved, _lock: lock }
    }
}

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        // SAFETY: ENV_LOCK is still held while this guard drops.
        for (name, previous) in self.saved.drain(..).rev() {
            unsafe {
                match previous {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
    }
}

/// A scratch directory removed on drop, including when the owning test panics.
#[derive(Debug)]
pub struct TestDir(tempfile::TempDir);

impl TestDir {
    pub fn new() -> Self {
        Self(tempfile::tempdir().expect("create test directory"))
    }

    pub fn with_prefix(prefix: &str) -> Self {
        Self(
            tempfile::Builder::new()
                .prefix(prefix)
                .tempdir()
                .expect("create test directory"),
        )
    }
}

impl Default for TestDir {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for TestDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        self.0.path()
    }
}

impl PartialEq<TestDir> for std::path::PathBuf {
    fn eq(&self, other: &TestDir) -> bool {
        self.as_path() == other.0.path()
    }
}

impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        self.0.path()
    }
}

/// An empty file inside its own scratch directory, so sibling files such as `<file>.lock` are removed with it.
#[derive(Debug)]
pub struct TestFile {
    _dir: TestDir,
    path: std::path::PathBuf,
}

impl TestFile {
    pub fn new() -> Self {
        let dir = TestDir::new();
        let path = dir.join("file");
        std::fs::write(&path, b"").expect("create test file");
        Self { _dir: dir, path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Default for TestFile {
    fn default() -> Self {
        Self::new()
    }
}

/// Removes the file at the wrapped path on drop, including when the owning test panics.
#[derive(Debug)]
pub struct RemoveOnDrop(pub std::path::PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Asserts that `text` contains every needle in `contains` and none in `absent`.
pub fn assert_mentions(text: &str, contains: &[&str], absent: &[&str]) {
    for needle in contains {
        assert!(text.contains(needle), "{needle:?} missing from {text:?}");
    }
    for needle in absent {
        assert!(!text.contains(needle), "{needle:?} found in {text:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_exists_while_held_and_is_removed_on_drop() {
        let dir = TestDir::with_prefix("rho-test-support-");
        let path = dir.to_path_buf();
        assert!(path.is_dir());
        drop(dir);
        assert!(!path.exists());
    }

    #[test]
    fn env_var_guard_sets_the_variable_and_removes_it_on_drop() {
        const NAME: &str = "RHO_TEST_SUPPORT_ENV_GUARD";
        {
            let _guard = EnvVarGuard::set(NAME, "held");
            assert_eq!(std::env::var(NAME).as_deref(), Ok("held"));
        }
        assert!(std::env::var(NAME).is_err());
    }

    #[test]
    fn env_var_guard_restores_previous_values_and_unsets_new_ones() {
        const ABSENT: &str = "RHO_TEST_SUPPORT_ABSENT";
        let home_before = std::env::var_os("HOME");
        {
            let _guard = EnvVarGuard::set_all(&[("HOME", Some("/rho/test/home")), (ABSENT, Some("held"))]);
            assert_eq!(std::env::var("HOME").as_deref(), Ok("/rho/test/home"));
            assert_eq!(std::env::var(ABSENT).as_deref(), Ok("held"));
        }
        assert_eq!(std::env::var_os("HOME"), home_before);
        assert!(std::env::var(ABSENT).is_err());
    }

    #[test]
    fn env_var_guard_unset_change_is_restored_on_drop() {
        let home_before = std::env::var_os("HOME");
        {
            let _guard = EnvVarGuard::set_all(&[("HOME", None)]);
            assert!(std::env::var_os("HOME").is_none());
        }
        assert_eq!(std::env::var_os("HOME"), home_before);
    }

    #[test]
    fn directory_is_removed_when_the_owner_panics() {
        let leaked = std::sync::Mutex::new(None);
        let result = std::panic::catch_unwind(|| {
            let dir = TestDir::new();
            *leaked.lock().unwrap() = Some(dir.to_path_buf());
            panic!("assertion failed");
        });
        assert!(result.is_err());
        assert!(!leaked.lock().unwrap().take().unwrap().exists());
    }
}

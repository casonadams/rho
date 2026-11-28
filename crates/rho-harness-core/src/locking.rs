use std::fs::{File, TryLockError};
use std::sync::{Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::{Duration, Instant};

const FILE_LOCK_RETRY: Duration = Duration::from_millis(10);

/// Takes an exclusive lock on `file`, retrying while another holder has it. Returns `Ok(false)`
/// once `timeout` passes without the lock. Blocks the calling thread between retries.
pub fn lock_file_within(file: &File, timeout: Duration) -> std::io::Result<bool> {
    let deadline = Instant::now() + timeout;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(true),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => std::thread::sleep(FILE_LOCK_RETRY),
            Err(TryLockError::WouldBlock) => return Ok(false),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}

/// Locks `mutex` even if a panicking holder poisoned it: the state behind these locks stays
/// consistent across a panic, and one failed task must not take the process down with it.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes the value out of `mutex`, recovering it like [`lock`] if a panicking holder poisoned it.
pub fn into_inner<T>(mutex: Mutex<T>) -> T {
    mutex.into_inner().unwrap_or_else(PoisonError::into_inner)
}

/// Read-locks `rwlock` the way [`lock`] locks a mutex.
pub fn read<T>(rwlock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    rwlock.read().unwrap_or_else(PoisonError::into_inner)
}

/// Write-locks `rwlock` the way [`lock`] locks a mutex.
pub fn write<T>(rwlock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    rwlock.write().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::{into_inner, lock, lock_file_within, read, write};
    use std::sync::{Arc, Mutex, RwLock};
    use std::time::Duration;

    #[test]
    fn file_lock_gives_up_at_the_deadline_while_another_handle_holds_it() {
        let dir = rho_test_support::TestDir::new();
        let path = dir.join("held.lock");
        let holder = std::fs::File::create(&path).unwrap();
        let waiter = std::fs::File::open(&path).unwrap();
        holder.lock().unwrap();

        assert!(!lock_file_within(&waiter, Duration::ZERO).unwrap());

        holder.unlock().unwrap();
        assert!(lock_file_within(&waiter, Duration::ZERO).unwrap());
    }

    fn poisoned_by_panicking_holder<L: Send + Sync + 'static>(guarded: L, hold_and_panic: fn(&L)) -> Arc<L> {
        let shared = Arc::new(guarded);
        let holder = Arc::clone(&shared);
        let joined = std::thread::spawn(move || hold_and_panic(&holder)).join();
        assert!(joined.is_err());
        shared
    }

    #[test]
    fn lock_recovers_the_value_after_a_holder_panicked() {
        let shared = poisoned_by_panicking_holder(Mutex::new(7), |mutex| {
            let _guard = mutex.lock().unwrap();
            panic!("poison the mutex");
        });
        assert!(shared.is_poisoned());
        assert_eq!(*lock(&shared), 7);
        let owned = Arc::into_inner(shared).expect("the holder thread released its handle");
        assert_eq!(into_inner(owned), 7);
    }

    #[test]
    fn read_and_write_recover_the_value_after_a_holder_panicked() {
        let shared = poisoned_by_panicking_holder(RwLock::new(7), |rwlock| {
            let _guard = rwlock.write().unwrap();
            panic!("poison the rwlock");
        });
        assert!(shared.is_poisoned());
        assert_eq!(*read(&shared), 7);
        *write(&shared) = 8;
        assert_eq!(*read(&shared), 8);
    }
}

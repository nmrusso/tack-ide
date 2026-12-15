use std::sync::{Mutex, MutexGuard, PoisonError};

/// `Mutex::lock` for state that stays consistent even if a holder panicked: the guard is
/// returned whether or not the mutex is poisoned. Use it where a panic elsewhere must not take
/// every later caller down with it (registries, caches, subscriber lists).
pub trait MutexExt<T: ?Sized> {
    /// Locks the mutex, ignoring poisoning.
    fn lock_unpoisoned(&self) -> MutexGuard<'_, T>;
}

impl<T: ?Sized> MutexExt<T> for Mutex<T> {
    fn lock_unpoisoned(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn locks_a_healthy_mutex() {
        let mutex = Mutex::new(1);
        *mutex.lock_unpoisoned() += 1;
        assert_eq!(*mutex.lock_unpoisoned(), 2);
    }

    #[test]
    fn returns_the_data_after_a_panic_poisoned_the_mutex() {
        let mutex = Mutex::new(vec![1]);
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            let mut data = mutex.lock_unpoisoned();
            data.push(2);
            panic!("poison it");
        }));
        assert!(panicked.is_err());
        assert!(mutex.is_poisoned());

        assert_eq!(*mutex.lock_unpoisoned(), [1, 2]);
    }
}

//! A latest-wins hand-over: the engine puts without waiting, a worker takes the newest value,
//! and a value no worker took yet is replaced.

use std::{
    sync::{Condvar, Mutex, PoisonError},
    time::Duration,
};

#[derive(Debug)]
pub struct Slot<T> {
    value: Mutex<Option<T>>,
    ready: Condvar,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self { value: Mutex::new(None), ready: Condvar::new() }
    }
}

impl<T> Slot<T> {
    /// Returns the value it replaced, which no worker will see.
    pub fn put(&self, value: T) -> Option<T> {
        let replaced = self.value.lock().unwrap_or_else(PoisonError::into_inner).replace(value);
        self.ready.notify_one();
        replaced
    }

    /// A value waits: whatever the taker is doing is already out of date.
    pub fn pending(&self) -> bool {
        self.value.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    /// The value, if one comes before `wait` is over.
    pub fn take_within(&self, wait: Duration) -> Option<T> {
        let slot = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self.ready.wait_timeout_while(slot, wait, |value| value.is_none());
        waited.unwrap_or_else(PoisonError::into_inner).0.take()
    }

    pub fn take(&self) -> T {
        let slot = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        let mut slot = self.ready.wait_while(slot, |value| value.is_none()).unwrap_or_else(PoisonError::into_inner);
        slot.take().unwrap_or_else(|| unreachable!("waited until a value arrived"))
    }
}

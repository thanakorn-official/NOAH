//! One at a time for each file, however many AIs there are.
use crate::Refusal;
use crate::place::within;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

const LONGEST: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Locks {
    taken: Mutex<Vec<String>>,
    free: Condvar,
}

pub struct Lock<'a> {
    all: &'a Locks,
    own: Vec<String>,
}

impl Locks {
    /// Waits until nobody works on any of these, on a folder above or on something within.
    pub fn take(&self, paths: &[&str]) -> Result<Lock<'_>, Refusal> {
        self.take_within(paths, LONGEST)
    }

    fn take_within(&self, paths: &[&str], longest: Duration) -> Result<Lock<'_>, Refusal> {
        let taken = self.taken.lock().unwrap_or_else(PoisonError::into_inner);
        let in_the_way = |taken: &mut Vec<String>| {
            (taken.iter()).any(|other| {
                paths
                    .iter()
                    .any(|own| within(own, other) || within(other, own))
            })
        };
        let waited = self.free.wait_timeout_while(taken, longest, in_the_way);
        let (mut taken, waited) = waited.unwrap_or_else(PoisonError::into_inner);
        if waited.timed_out() {
            return Err(Refusal::Busy);
        }
        let own: Vec<_> = paths.iter().map(ToString::to_string).collect();
        taken.extend(own.iter().cloned());
        Ok(Lock { all: self, own })
    }
}

impl Drop for Lock<'_> {
    fn drop(&mut self) {
        let mut taken = self
            .all
            .taken
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for own in &self.own {
            if let Some(at) = taken.iter().position(|path| path == own) {
                taken.swap_remove(at);
            }
        }
        drop(taken);
        self.all.free.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_and_what_is_in_it_are_not_free_at_once() {
        let locks = Locks::default();
        let short = Duration::from_millis(20);
        let one = locks.take(&[r"C:\a\b", r"C:\x"]).unwrap();
        for path in [r"C:\A\B", r"C:\a", r"C:\a\b\c", r"C:\x\y"] {
            assert!(locks.take_within(&[path], short).is_err(), "{path}");
        }
        assert!(locks.take_within(&[r"C:\a\bc"], short).is_ok());
        drop(one);
        assert!(locks.take_within(&[r"C:\a"], short).is_ok());
    }
}

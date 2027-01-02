//! Provides a mechanism for generating unique IDs for unit tests.
//!
//! The IDs are generated using an atomic counter that starts at 0 and increments with each call to `new_id`.
//! This ensures that each ID is unique for the duration of the tests's execution, but the counter resets on each run.
use std::sync::atomic::{AtomicU32, Ordering};

/// This counter resets on every build, so if data persists, it will need to account for that
static NEXT_ID: AtomicU32 = AtomicU32::new(0);

/// Returns a new ID, unique for this run of the program.
pub fn new_id() -> u32 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        assert_ne!(new_id(), new_id());
    }
}

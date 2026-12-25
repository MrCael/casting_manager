use std::sync::atomic::{AtomicU64, Ordering};

/// This counter resets on every build, so if data persists, it will need to account for that
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Returns a new ID, unique for this run of the program.
pub fn new_id() -> u64 {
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

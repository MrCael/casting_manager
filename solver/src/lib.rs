//! Casting Manager solver.
//!
//! Encodes a show's casting and running-order rules as CNF and solves them
//! with weighted `MaxSAT`. Compiled to WebAssembly and run in a Web Worker.

mod cardinality;
mod casting;
mod cnf;
mod decoder;
mod id;
mod ordering;
mod sat;
mod types;
mod verifier;
mod wasm;

pub use cardinality::{at_least, at_most, exactly};
pub use casting::encode_casting;
pub use cnf::{Clause, Cnf, Lit, Var};
pub use decoder::decode;
pub use id::new_id;
pub use ordering::encode_ordering;
pub use sat::{BatsatSolver, SolveResult, Solver};
pub use types::{CNFResult, Casting, Dance, Dancer, Gender, Show};
pub use verifier::{Violation, verify};
pub use wasm::greet;

/// Returns this crate's version, as set in `Cargo.toml`.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_semver_shaped() {
        assert_eq!(version().split('.').count(), 3);
    }
}

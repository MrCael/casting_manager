//! Casting Manager solver.
//!
//! Encodes a show's casting and running-order rules as CNF and solves them
//! with weighted `MaxSAT`. Compiled to WebAssembly and run in a Web Worker.

mod cardinality;
mod cnf;
mod sat;
mod wasm;

pub use cardinality::{
    gen_seq_vars, sequential_at_least, sequential_at_least_explicit, sequential_at_most,
    sequential_at_most_explicit, sequential_exactly,
};
pub use cnf::{Clause, Cnf, Lit, Var};
pub use sat::{BatsatSolver, SolveResult, Solver};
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

//! The JavaScript-facing API, exported with `wasm-bindgen`.
//!
//! The `#[wasm_bindgen]` macro generates `unsafe` FFI glue code. The crate
//! denies `unsafe_code`, so this module, and only this one, allows it.
#![allow(unsafe_code)]

use wasm_bindgen::prelude::wasm_bindgen;

/// Dummy export for roadmap stage 0.7: proves JS can call into Rust and get a
/// string back. Replaced by `solve(problem)` in stage 1.8.
#[wasm_bindgen]
#[must_use]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}, from solver v{}", crate::version())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_includes_name_and_version() {
        let message: String = greet("Casting Manager");
        assert!(message.contains("Casting Manager"));
        assert!(message.contains(crate::version()));
    }
}

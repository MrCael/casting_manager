//! The JavaScript-facing API, exported with `wasm-bindgen`.
//!
//! The `#[wasm_bindgen]` macro generates `unsafe` FFI glue code. The crate
//! denies `unsafe_code`, so this module, and only this one, allows it.
#![allow(unsafe_code)]

use crate::{Problem, SolveOutcome, solve_problem};
use wasm_bindgen::{JsError, JsValue, prelude::wasm_bindgen};

/// Solves a `Problem` object and returns a `SolveOutcome` object.
///
/// # Errors
///
/// Throws a JavaScript `Error` if the input is not a valid `Problem` or if the
/// solver fails.
#[wasm_bindgen]
pub fn solve(problem: JsValue) -> Result<JsValue, JsError> {
    let problem: Problem = serde_wasm_bindgen::from_value(problem)?;
    let outcome: SolveOutcome = solve_problem(&problem)?;

    Ok(serde_wasm_bindgen::to_value(&outcome)?)
}

//! Provides functionality for solving casting and ordering problems using a SAT solver.
//!
//! This module encodes the problem into CNF, invokes the SAT solver, and decodes the resulting model into a structured solution.
use crate::{
    BatsatSolver, CNFResult, Cnf, Problem, SolveResult, Solver, decode, encode_casting,
    encode_ordering,
};

use serde::{Deserialize, Serialize};
use std::fmt;
use ts_rs::TS;

/// The answer to a problem. Both variants are normal results, not errors.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "lowercase")]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum SolveOutcome {
    /// A casting and running order that meet every hard constraint.
    Solved { result: CNFResult },

    /// No casting and running order can meet every hard constraint.
    Infeasible,
}

/// A failure in the solver itself, which says nothing about the problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveError {
    /// The problem needs more variables than the CNF can number.
    TooLarge,

    /// The SAT backend stopped without an answer.
    NoAnswer,

    /// The SAT backend's model did not match the variable tables.
    InvalidModel,
}

impl fmt::Display for SolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "the problem is too large to encode",
            Self::NoAnswer => "the solver stopped without an answer",
            Self::InvalidModel => "the solver returned a model that could not be decoded",
        })
    }
}

impl std::error::Error for SolveError {}

/// Encodes a problem as CNF, solves it, and decodes the model.
///
/// # Errors
///
/// Returns a [`SolveError`] if any step fails. An impossible problem is not an
/// error: it returns [`SolveOutcome::Infeasible`].
pub fn solve_problem(problem: &Problem) -> Result<SolveOutcome, SolveError> {
    let Problem { dancers, dances } = problem;
    let mut cnf: Cnf = Cnf::new();

    let casting = encode_casting(&mut cnf, dances, dancers).ok_or(SolveError::TooLarge)?;
    let ordering = encode_ordering(&mut cnf, dances).ok_or(SolveError::TooLarge)?;

    match BatsatSolver.solve(&cnf).ok_or(SolveError::NoAnswer)? {
        SolveResult::Sat(model) => decode(&model, dancers, dances, &casting, &ordering)
            .map(|result: CNFResult| SolveOutcome::Solved { result })
            .ok_or(SolveError::InvalidModel),
        SolveResult::Unsat => Ok(SolveOutcome::Infeasible),
        SolveResult::Unknown => Err(SolveError::NoAnswer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dance, Dancer, Gender, new_id, verify};

    fn problem(min_cast: u32, max_cast: u32) -> Problem {
        Problem {
            dancers: vec![
                Dancer::new(
                    new_id(),
                    "Abigail".to_owned(),
                    "Erickson".to_owned(),
                    Gender::Female,
                    None,
                ),
                Dancer::new(
                    new_id(),
                    "Ben".to_owned(),
                    "Lopez".to_owned(),
                    Gender::Male,
                    None,
                ),
            ],
            dances: vec![
                Dance::new(new_id(), "Opener".to_owned(), 180, min_cast, max_cast),
                Dance::new(new_id(), "Finale".to_owned(), 240, 1, 2),
            ],
        }
    }

    #[test]
    fn solves_a_feasible_problem() {
        let problem: Problem = problem(1, 2);

        let Ok(SolveOutcome::Solved { result }) = solve_problem(&problem) else {
            panic!("expected a solution");
        };

        assert_eq!(verify(&result, &problem.dancers, &problem.dances), vec![]);
    }

    #[test]
    fn reports_an_impossible_problem_as_infeasible() {
        // Three dancers are needed, but the problem has two.
        assert!(matches!(
            solve_problem(&problem(3, 3)),
            Ok(SolveOutcome::Infeasible)
        ));
    }
}

//! Provides functionality for solving CNF formulas using the Batsat SAT solver.
//!
//! This module defines a `Solver` trait and an implementation for the Batsat solver.
//! It translates CNF formulas into the format expected by Batsat, invokes the solver, and interprets the results.
use batsat::{BasicSolver, Lit as BatsatLit, SolverInterface, lbool};

use crate::{Cnf, Lit};

#[derive(Debug, Eq, PartialEq)]
pub enum SolveResult {
    Sat(Vec<bool>),
    Unsat,
    Unknown,
}

pub trait Solver {
    fn solve(&self, cnf: &Cnf) -> Option<SolveResult>;
}

#[derive(Default)]
pub struct BatsatSolver;

impl Solver for BatsatSolver {
    fn solve(&self, cnf: &Cnf) -> Option<SolveResult> {
        // Batsat uses u32 variable indexes. Return Unknown if this CNF's
        // variable count cannot be represented by its API.
        let variable_count: u32 = cnf.variable_count();

        let mut backend = BasicSolver::default();

        // Allocate variables in the same order as the CNF builder.
        let variables: Vec<_> = (0..variable_count)
            .map(|_| backend.new_var_default())
            .collect();

        for clause in cnf.clauses() {
            let backend_clause: Option<Vec<BatsatLit>> = clause
                .iter()
                .map(|lit: &Lit| {
                    let index: usize = usize::try_from(lit.var().index()).ok()?;
                    let backend_var = variables.get(index).copied()?;
                    Some(BatsatLit::new(backend_var, lit.is_positive()))
                })
                .collect();
            let mut backend_clause: Vec<BatsatLit> = backend_clause?;

            // An empty clause is allowed by Cnf and means immediate UNSAT.
            if !backend.add_clause_reuse(&mut backend_clause) {
                return Some(SolveResult::Unsat);
            }
        }

        match backend.solve_limited(&[]) {
            result if result == lbool::TRUE => {
                let model: Vec<bool> = variables
                    .iter()
                    .map(|&var| backend.value_var(var) == lbool::TRUE)
                    .collect();
                Some(SolveResult::Sat(model))
            }
            result if result == lbool::FALSE => Some(SolveResult::Unsat),
            _ => Some(SolveResult::Unknown),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cnf, Lit, Var};

    #[test]
    fn solves_a_satisfiable_cnf() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        cnf.add_clause(vec![Lit::positive(x), Lit::positive(y)]);
        cnf.add_clause(vec![Lit::negative(x)]);

        let result = BatsatSolver.solve(&cnf).expect("solution");

        let SolveResult::Sat(model) = result else {
            panic!("expected SAT");
        };

        assert_eq!(model.len(), 2);

        let x_index: usize = usize::try_from(x.index()).expect("calculate index");
        let y_index: usize = usize::try_from(y.index()).expect("calculate index");

        assert!(!model.get(x_index).copied().expect("index into model"));
        assert!(model.get(y_index).copied().expect("index into model"));
    }

    #[test]
    fn solves_an_unsatisfiable_cnf() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");

        cnf.add_clause(vec![Lit::positive(x)]);
        cnf.add_clause(vec![Lit::negative(x)]);

        assert_eq!(
            BatsatSolver.solve(&cnf).expect("solution"),
            SolveResult::Unsat
        );
    }
}

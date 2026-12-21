use batsat::{BasicSolver, Lit as BatsatLit, SolverInterface, lbool};

use crate::{Cnf, Lit};

#[derive(Debug, Eq, PartialEq)]
pub enum SolveResult {
    Sat(Vec<bool>),
    Unsat,
    Unknown,
}

pub trait Solver {
    fn solve(&self, cnf: &Cnf) -> SolveResult;
}

#[derive(Default)]
pub struct BatsatSolver;

impl Solver for BatsatSolver {
    fn solve(&self, cnf: &Cnf) -> SolveResult {
        // Batsat uses u32 variable indexes. Return Unknown if this CNF's
        // variable count cannot be represented by its API.
        let Ok(variable_count) = u32::try_from(cnf.variable_count()) else {
            return SolveResult::Unknown;
        };

        let mut backend = BasicSolver::default();

        // Allocate variables in the same order as the CNF builder.
        let variables: Vec<_> = (0..variable_count)
            .map(|_| backend.new_var_default())
            .collect();

        for clause in cnf.clauses() {
            let mut backend_clause: Vec<BatsatLit> = clause
                .iter()
                .map(|lit: &Lit| {
                    let backend_var = variables[lit.var().index() as usize];
                    BatsatLit::new(backend_var, lit.is_positive())
                })
                .collect();

            // An empty clause is allowed by Cnf and means immediate UNSAT.
            if !backend.add_clause_reuse(&mut backend_clause) {
                return SolveResult::Unsat;
            }
        }

        match backend.solve_limited(&[]) {
            result if result == lbool::TRUE => {
                let model: Vec<bool> = variables
                    .iter()
                    .map(|&var| backend.value_var(var) == lbool::TRUE)
                    .collect();
                SolveResult::Sat(model)
            }
            result if result == lbool::FALSE => SolveResult::Unsat,
            _ => SolveResult::Unknown,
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

        let result = BatsatSolver.solve(&cnf);

        let SolveResult::Sat(model) = result else {
            panic!("expected SAT");
        };

        assert_eq!(model.len(), 2);
        assert!(!model[x.index() as usize]);
        assert!(model[y.index() as usize]);
    }

    #[test]
    fn solves_an_unsatisfiable_cnf() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");

        cnf.add_clause(vec![Lit::positive(x)]);
        cnf.add_clause(vec![Lit::negative(x)]);

        assert_eq!(BatsatSolver.solve(&cnf), SolveResult::Unsat);
    }
}

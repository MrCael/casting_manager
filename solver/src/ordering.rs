//! Provides functionality for encoding the ordering of dances into a CNF formula for the solver.
//!
//! Each row represents a slot, each column represents a dance, and each variable is true when that dance is placed in that slot.
//! The constraints ensure that each slot contains exactly one dance and each dance appears in exactly one slot.
use crate::{Cnf, Dance, Lit, Var, exactly};

/// Allocates show order variables.
///
/// Returns a two-dimensional table of variables where each row corresponds to a slot and each column corresponds to a dance.
/// The variable at `ordering_variables[slot][dance]` is true if and only if the dance is placed in that slot.
/// Returns `None` if variable allocation fails.
pub fn encode_ordering(cnf: &mut Cnf, dances: &[Dance]) -> Option<Vec<Vec<Var>>> {
    let ordering_variables: Vec<Vec<Var>> = (0..dances.len())
        .map(|_| {
            (0..dances.len())
                .map(|_| cnf.new_var())
                .collect::<Option<Vec<Var>>>()
        })
        .collect::<Option<Vec<Vec<Var>>>>()?;

    for variables in &ordering_variables {
        let literals: Vec<Lit> = variables.iter().copied().map(Lit::positive).collect();

        exactly(cnf, &literals, 1)?;
    }

    for i in 0..dances.len() {
        let literals: Vec<Lit> = ordering_variables
            .iter()
            .map(|row: &Vec<Var>| Lit::positive(row[i]))
            .collect();

        exactly(cnf, &literals, 1)?;
    }

    Some(ordering_variables)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BatsatSolver, SolveResult, Solver, new_id};

    /// Creates a vec of dances.
    fn dances(count: usize) -> Vec<Dance> {
        (0..count)
            .map(|index: usize| Dance::new(new_id(), format!("dance_{}", index + 1), 60, 4, 8))
            .collect()
    }

    /// Pins every dance-slot variable and reports whether the ordering is accepted.
    fn pinned_ordering_is_satisfiable(ordering: &[Vec<bool>]) -> bool {
        let dance_count: usize = ordering.len();
        assert!(
            ordering
                .iter()
                .all(|row: &Vec<bool>| row.len() == dance_count)
        );

        let mut cnf: Cnf = Cnf::new();
        let dance_pool: Vec<Dance> = dances(dance_count);
        let ordering_variables: Vec<Vec<Var>> =
            encode_ordering(&mut cnf, &dance_pool).expect("ordering variable allocation");

        assert_eq!(ordering_variables.len(), dance_count);
        assert!(
            ordering_variables
                .iter()
                .all(|row: &Vec<Var>| row.len() == dance_count)
        );

        for (ordering_row, variable_row) in ordering.iter().zip(&ordering_variables) {
            for (&is_placed_here, &variable) in ordering_row.iter().zip(variable_row) {
                let literal: Lit = Lit::positive(variable);
                cnf.add_clause(vec![if is_placed_here {
                    literal
                } else {
                    literal.negate()
                }]);
            }
        }

        match BatsatSolver.solve(&cnf).expect("solver result") {
            SolveResult::Sat(_) => true,
            SolveResult::Unsat => false,
            SolveResult::Unknown => panic!("solver returned Unknown"),
        }
    }

    #[test]
    fn ordering_encoding_accepts_a_permutation() {
        assert!(pinned_ordering_is_satisfiable(&[
            vec![true, false, false],
            vec![false, true, false],
            vec![false, false, true],
        ]));
    }

    #[test]
    fn ordering_encoding_rejects_a_dance_in_multiple_slots() {
        assert!(!pinned_ordering_is_satisfiable(&[
            vec![true, true, false],
            vec![false, true, false],
            vec![false, false, true],
        ]));
    }

    #[test]
    fn ordering_encoding_rejects_a_dance_without_a_slot() {
        assert!(!pinned_ordering_is_satisfiable(&[
            vec![false, false, false],
            vec![false, true, false],
            vec![false, false, true],
        ]));
    }

    #[test]
    fn ordering_encoding_rejects_multiple_dances_in_one_slot() {
        assert!(!pinned_ordering_is_satisfiable(&[
            vec![true, false, false],
            vec![true, false, false],
            vec![false, false, true],
        ]));
    }
}

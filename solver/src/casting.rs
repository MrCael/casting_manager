//! Provides functionality for encoding dance casting constraints into a CNF formula for the solver.
//!
//! Each dance has a minimum and maximum or exact cast size, and this module ensures that the solver respects these bounds.
use crate::{Cnf, Dance, Dancer, Lit, Var, at_least, at_most, exactly};
use std::cmp::Ordering;

/// Allocates variables and adds H9 cast-size constraints to the CNF.
///
/// Each row represents a dance, each column represents a dancer, and each
/// variable is true when that dancer is cast in that dance. The returned table
/// can be used to decode the solver's model.
#[allow(clippy::similar_names)]
pub fn encode_casting(
    cnf: &mut Cnf,
    dances: &[Dance],
    dancers: &[Dancer],
) -> Option<Vec<Vec<Var>>> {
    let casting_variables: Vec<Vec<Var>> = (0..dances.len())
        .map(|_| {
            (0..dancers.len())
                .map(|_| cnf.new_var())
                .collect::<Option<Vec<Var>>>()
        })
        .collect::<Option<Vec<Vec<Var>>>>()?;

    for (dance, variables) in dances.iter().zip(&casting_variables) {
        let literals: Vec<Lit> = variables.iter().copied().map(Lit::positive).collect();

        match dance.max_cast.cmp(&dance.min_cast) {
            Ordering::Less => cnf.make_unsat(),
            Ordering::Equal => exactly(cnf, &literals, dance.max_cast)?,
            Ordering::Greater => {
                at_most(cnf, &literals, dance.max_cast)?;
                at_least(cnf, &literals, dance.min_cast)?;
            }
        }
    }

    Some(casting_variables)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BatsatSolver, Gender, SolveResult, Solver, new_id};

    /// Generates a vec of dancers.
    fn dancers(count: usize) -> Vec<Dancer> {
        (0..count)
            .map(|index| {
                Dancer::new(
                    new_id(),
                    "Dancer".to_owned(),
                    index.to_string(),
                    if index.is_multiple_of(2) {
                        Gender::Male
                    } else {
                        Gender::Female
                    },
                    None,
                )
            })
            .collect()
    }

    /// Pins the proposed cast and reports whether H9 accepts it.
    fn pinned_casting_is_satisfiable(
        dancer_count: usize,
        min_cast: u32,
        max_cast: u32,
        casting: &[bool],
    ) -> bool {
        assert_eq!(casting.len(), dancer_count);

        let mut cnf: Cnf = Cnf::new();
        let dancer_pool: Vec<Dancer> = dancers(dancer_count);
        let dance_list: Vec<Dance> = vec![Dance::new(
            new_id(),
            "test dance".to_owned(),
            60,
            min_cast,
            max_cast,
        )];

        let casting_variables: Vec<Vec<Var>> = encode_casting(&mut cnf, &dance_list, &dancer_pool)
            .expect("casting variable allocation");

        assert_eq!(casting_variables.len(), 1);
        assert_eq!(casting_variables[0].len(), dancer_count);

        for (&is_cast, &variable) in casting.iter().zip(&casting_variables[0]) {
            let literal: Lit = Lit::positive(variable);
            cnf.add_clause(vec![if is_cast { literal } else { literal.negate() }]);
        }

        match BatsatSolver.solve(&cnf).expect("solver result") {
            SolveResult::Sat(_) => true,
            SolveResult::Unsat => false,
            SolveResult::Unknown => panic!("solver returned Unknown"),
        }
    }

    #[test]
    fn cast_size_encoding_accepts_casts_within_both_bounds() {
        assert!(pinned_casting_is_satisfiable(
            4,
            2,
            3,
            &[true, true, false, false]
        ));

        assert!(pinned_casting_is_satisfiable(
            4,
            2,
            3,
            &[true, true, true, false]
        ));
    }

    #[test]
    fn cast_size_encoding_rejects_casts_outside_either_bound() {
        assert!(!pinned_casting_is_satisfiable(
            4,
            2,
            3,
            &[true, false, false, false]
        ));

        assert!(!pinned_casting_is_satisfiable(
            4,
            2,
            3,
            &[true, true, true, true]
        ));
    }

    #[test]
    fn cast_size_encoding_rejects_minimum_above_maximum() {
        assert!(!pinned_casting_is_satisfiable(
            4,
            3,
            2,
            &[true, true, true, false]
        ));
    }
}

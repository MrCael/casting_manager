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
                let model = variables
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
    use crate::{
        Cnf, Lit, Var, gen_seq_vars, sequential_at_least_explicit, sequential_at_most_explicit,
    };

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

    // Claude tests

    /// Signature shared by every encoder under test.
    type Encoder = fn(&mut Cnf, &[Lit], &[Vec<Var>]) -> Option<()>;

    /// Largest number of inputs tested. Each `n` costs about `n * 2^n` solver calls.
    const MAX_N: usize = 8;

    /// Both encodings applied to the same inputs. This is still a valid
    /// "exactly k" because each function allocates its own registers; swap in
    /// the shared-register version here once it exists.
    // fn exactly_unshared(cnf: &mut Cnf, inputs: &[Lit], n: usize, k: usize) -> Option<()> {
    // 	let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;
    //     sequential_at_most_explicit(cnf, inputs, &seq_vars)?;
    //     sequential_at_least_explicit(cnf, inputs, &seq_vars)
    // }
    /// Builds a formula with `n` fresh input variables and the encoding over them.
    fn build(encoder: Encoder, n: usize, k: usize) -> (Cnf, Vec<Lit>) {
        let mut cnf = Cnf::new();
        let inputs: Vec<Lit> = (0..n)
            .map(|_| Lit::positive(cnf.new_var().expect("variable space exhausted")))
            .collect();

        let seq_vars: Vec<Vec<Var>> =
            gen_seq_vars(&mut cnf, n, k).expect("register variable generation failed");
        encoder(&mut cnf, &inputs, &seq_vars).expect("encoding failed");
        (cnf, inputs)
    }

    /// Returns true if `model` makes every clause of `cnf` true.
    fn satisfies(cnf: &Cnf, model: &[bool]) -> bool {
        cnf.clauses().iter().all(|clause| {
            clause
                .iter()
                .any(|lit| model[lit.var().index() as usize] == lit.is_positive())
        })
    }

    /// For every `n` in `1..=MAX_N`, every `k` in `1..=n` and every assignment
    /// to the inputs, checks that the solver agrees with `allowed(count, k)`,
    /// where `count` is how many inputs are true.
    fn check_every_assignment(name: &str, encoder: Encoder, allowed: fn(usize, usize) -> bool) {
        let solver = BatsatSolver;

        for n in 1..=MAX_N {
            for k in 1..=n {
                let (cnf, inputs) = build(encoder, n, k);

                for mask in 0..(1_u32 << n) {
                    // Pin every input to its value in this assignment.
                    let mut pinned = cnf.clone();
                    for (i, &input) in inputs.iter().enumerate() {
                        let value = (mask >> i) & 1 == 1;
                        pinned.add_clause(vec![if value { input } else { input.negate() }]);
                    }

                    let count = mask.count_ones() as usize;
                    let context = format!("{name}: n={n}, k={k}, inputs={mask:0n$b}");

                    match solver.solve(&pinned) {
                        SolveResult::Sat(model) => {
                            assert!(allowed(count, k), "{context}: expected UNSAT, got SAT");
                            assert!(
                                satisfies(&pinned, &model),
                                "{context}: solver model violates a clause"
                            );
                        }
                        SolveResult::Unsat => {
                            assert!(!allowed(count, k), "{context}: expected SAT, got UNSAT");
                        }
                        SolveResult::Unknown => panic!("{context}: solver returned Unknown"),
                    }
                }
            }
        }
    }

    #[test]
    fn at_most_accepts_exactly_the_assignments_with_at_most_k_true() {
        check_every_assignment("at_most", sequential_at_most_explicit, |count, k| {
            count <= k
        });
    }

    #[test]
    fn at_least_accepts_exactly_the_assignments_with_at_least_k_true() {
        check_every_assignment("at_least", sequential_at_least_explicit, |count, k| {
            count >= k
        });
    }

    // #[test]
    // fn combined_encodings_accept_exactly_the_assignments_with_k_true() {
    //     check_every_assignment("exactly", exactly_unshared, |count, k| count == k);
    // }

    #[test]
    fn at_most_with_unconstrained_inputs_is_satisfiable() {
        // Sanity check: the encoding alone must not be accidentally UNSAT.
        let solver = BatsatSolver;
        for n in 1..=MAX_N {
            for k in 1..=n {
                let (cnf, _) = build(sequential_at_most_explicit, n, k);
                assert!(
                    matches!(solver.solve(&cnf), SolveResult::Sat(_)),
                    "at_most: n={n}, k={k} should be satisfiable"
                );
            }
        }
    }
}

use crate::{Cnf, Lit, Var};

/// This function generates sequence variables.
///
/// It generates a table with the following representation:
/// Rows - variables being counted (n)
/// Columns - Integers up to the condition number (3 in 'at most 3') (k)
///
/// However, that table has some redundancies. Every cell where j (col) > i (row) is not possible,
/// And every cell where n - i < k - j doesn't allow the count to be met.
///
/// To account for this, those symetrical groups of cells are removed and the table is shifted.
/// The shifted table whill represents integersup to the condition number with columns,
/// But it represents each variable being counted on diagonals pointing up and to the right.
/// The clauses in each function that uses this generated table accounts for that shift in their calculation.
pub fn gen_seq_vars(cnf: &mut Cnf, n: usize, k: usize) -> Option<Vec<Vec<Var>>> {
    (0..=(n - k))
        .map(|_| (0..k).map(|_| cnf.new_var()).collect::<Option<Vec<Var>>>())
        .collect::<Option<Vec<Vec<Var>>>>()
}

fn get_cell_above(i: usize, j: usize, seq_vars: &[Vec<Var>]) -> Option<Var> {
    i.checked_sub(1)
        .and_then(|r: usize| seq_vars.get(r)?.get(j))
        .copied()
}

fn get_cell_adj(i: usize, j: usize, seq_vars: &[Vec<Var>]) -> Option<Var> {
    j.checked_sub(1)
        .and_then(|c: usize| seq_vars.get(i)?.get(c))
        .copied()
}

fn negated_inputs(inputs: &[Lit]) -> Vec<Lit> {
    inputs
        .iter()
        .map(|lit: &Lit| lit.negate())
        .collect::<Vec<Lit>>()
}

pub fn sequential_at_most_explicit(
    cnf: &mut Cnf,
    inputs: &[Lit],
    seq_vars: &[Vec<Var>],
) -> Option<()> {
    let n: usize = inputs.len();
    let k: usize = seq_vars[0].len();

    for (i, row) in seq_vars.iter().enumerate() {
        for (j, &s) in row.iter().enumerate() {
            // Condition 1:
            // Standard Table - NOT s[i-1][j] OR s[i][j]
            // Adjusted Table - NOT s[i-1][j] OR s[i][j]
            if let Some(prev) = get_cell_above(i, j, seq_vars) {
                cnf.add_clause(vec![Lit::negative(prev), Lit::positive(s)]);
            }

            // Condition 2:
            // Standard Table - NOT x[i] OR NOT s[i-1][j-1] OR s[i][j]
            // Adjusted Table - NOT x[i+j] OR NOT s[i][j-1] OR s[i][j]
            let mut clause = vec![inputs[i + j].negate(), Lit::positive(s)];

            if let Some(adj) = get_cell_adj(i, j, seq_vars) {
                clause.push(Lit::negative(adj));
            }

            cnf.add_clause(clause);

            // Condition 3:
            // Standard Table - NOT s[i-1][k] OR NOT x[i]
            // Adjusted Table - NOT s[i][k] OR NOT x[i+j+1]
            if i < n - k && j == k - 1 {
                cnf.add_clause(vec![Lit::negative(s), inputs[i + j + 1].negate()]);
            }
        }
    }

    Some(())
}

pub fn sequential_at_least_explicit(
    cnf: &mut Cnf,
    inputs: &[Lit],
    seq_vars: &[Vec<Var>],
) -> Option<()> {
    for (i, row) in seq_vars.iter().enumerate() {
        for (j, &s) in row.iter().enumerate() {
            // Condition 1:
            // Standard Table - NOT s[i][j] OR x[i] OR s[i-1][j]
            // Adjusted Table - NOT s[i][j] OR x[i+j] OR s[i-1][j]
            let mut clause: Vec<Lit> = vec![Lit::negative(s), inputs[i + j]];

            if let Some(prev) = get_cell_above(i, j, seq_vars) {
                clause.push(Lit::positive(prev));
            }

            cnf.add_clause(clause);

            // Condition 2:
            // Standard Table - NOT s[i][j] OR s[i-1][j-1]
            // Adjusted Table - NOT s[i][j] OR s[i][j-1]
            if let Some(adj) = get_cell_adj(i, j, seq_vars) {
                cnf.add_clause(vec![Lit::negative(s), Lit::positive(adj)]);
            }
        }
    }

    // Condition 3:
    // Standard Table - s[n][k]
    // Adjusted Table - s[n-k][k]
    cnf.add_clause(vec![Lit::positive(*seq_vars.last()?.last()?)]);

    Some(())
}

pub fn sequential_at_most(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    let n: usize = inputs.len();

    // If none can be true, we negate all inputs
    if k == 0 {
        for lit in inputs {
            cnf.add_clause(vec![lit.negate()]);
        }
    // If we have more variables than the max allowed, we need to add clauses to enforce the cardinality constraint
    } else if n > k {
        if 5 * k < 2 * n {
            let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;
            sequential_at_most_explicit(cnf, inputs, &seq_vars)?;
        } else {
            let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, n - k)?;
            let negated: Vec<Lit> = negated_inputs(inputs);

            sequential_at_least_explicit(cnf, &negated, &seq_vars)?;
        }
    }
    // If we have less than or equal to variables than the max allowed, we don't need to add any clauses

    Some(())
}

pub fn sequential_at_least(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    let n: usize = inputs.len();

    // If we have no variables and need some or we need more variables than we have, we get Unsat
    if (n == 0 && k > 0) || n < k {
        cnf.make_unsat();
    }
    // If we need at least 0, we don't need to do anything
    // If we have the least number of allowed variables, all must be true
    if n == k {
        for lit in inputs {
            cnf.add_clause(vec![*lit]);
        }
    // If we have more variables than the least number allowed, we need more conditions
    } else if n > k && k > 0 {
        if 3 * n < 5 * k {
            let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, n - k)?;
            let negated: Vec<Lit> = negated_inputs(inputs);

            sequential_at_most_explicit(cnf, &negated, &seq_vars)?;
        } else {
            let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;

            sequential_at_least_explicit(cnf, inputs, &seq_vars)?;
        }
    }

    Some(())
}

pub fn sequential_exactly(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    let n: usize = inputs.len();

    if n < k {
        cnf.make_unsat();
    } else if k == 0 {
        for lit in inputs {
            cnf.add_clause(vec![lit.negate()]);
        }
    } else if n == k {
        for lit in inputs {
            cnf.add_clause(vec![*lit]);
        }
    } else {
        let use_at_most: bool = 2 * k < n;
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, if use_at_most { k } else { n - k })?;
        let used_inputs: Vec<Lit> = if use_at_most {
            Vec::from(inputs)
        } else {
            negated_inputs(inputs)
        };

        sequential_at_most_explicit(cnf, &used_inputs, &seq_vars)?;
        sequential_at_least_explicit(cnf, &used_inputs, &seq_vars)?;
    }

    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cnf, Lit, Var};

    #[test]
    fn gen_seq_vars_returns_correct_dimensions() {
        let mut cnf: Cnf = Cnf::new();
        let n: usize = 5;
        let k: usize = 1;
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(&mut cnf, n, k).expect("variable allocation");

        assert_eq!(seq_vars.len(), n - k + 1);
        assert_eq!(seq_vars[0].len(), k);
    }

    #[test]
    fn sequential_at_most_explicit_gives_correct_results() {
        for (n, k, expected) in &[(5, 1, 13), (9, 5, 49), (21, 4, 157), (28, 5, 258)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            let seq_vars: Vec<Vec<Var>> =
                gen_seq_vars(&mut cnf, *n, *k).expect("sequence variable allocation");

            sequential_at_most_explicit(&mut cnf, &inputs, &seq_vars)
                .expect("calculate sequencing conditions");

            assert_eq!(cnf.clauses().len(), *expected);
        }
    }

    #[test]
    fn sequential_at_least_explicit_gives_correct_results() {
        for (n, k, expected) in &[(5, 1, 6), (9, 5, 46), (21, 4, 127), (28, 5, 217)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            let seq_vars: Vec<Vec<Var>> =
                gen_seq_vars(&mut cnf, *n, *k).expect("sequence variable allocation");

            sequential_at_least_explicit(&mut cnf, &inputs, &seq_vars)
                .expect("calculate sequencing conditions");

            assert_eq!(cnf.clauses().len(), *expected);
        }
    }

    #[test]
    fn sequential_at_most_gives_correct_results() {
        for (n, k, expected) in &[(5, 4, 6), (9, 7, 25), (21, 4, 157), (28, 5, 258)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            sequential_at_most(&mut cnf, &inputs, *k).expect("calculate sequencing conditions");

            assert_eq!(cnf.clauses().len(), *expected);
        }
    }

    #[test]
    fn sequential_at_most_generates_no_clauses_when_inputs_equal_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        sequential_at_most(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 2);

        assert_eq!(cnf.clauses().len(), 0);
    }

    #[test]
    fn sequential_at_most_generates_no_clauses_when_inputs_are_fewer_than_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        sequential_at_most(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 3);

        assert_eq!(cnf.clauses().len(), 0);
    }

    #[test]
    fn sequential_at_least_gives_correct_results() {
        for (n, k, expected) in &[(5, 4, 13), (9, 7, 37), (21, 4, 127), (28, 5, 217)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            sequential_at_least(&mut cnf, &inputs, *k).expect("calculate sequencing conditions");

            assert_eq!(cnf.clauses().len(), *expected);
        }
    }

    #[test]
    fn sequential_at_least_generates_n_clauses_when_inputs_equal_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        sequential_at_least(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 2);

        assert_eq!(cnf.clauses().len(), 2);
    }

    #[test]
    fn sequential_at_least_generates_one_unsat_clause_when_inputs_are_fewer_than_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        sequential_at_least(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 3);

        assert_eq!(cnf.clauses().len(), 1);
        assert!(cnf.is_unsat());
    }

    #[test]
    fn sequential_exactly_generates_correct_number_of_clauses() {
        for (n, k, expected) in &[(5, 4, 19), (9, 7, 62), (21, 4, 284), (28, 5, 475)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            sequential_exactly(&mut cnf, &inputs, *k).expect("calculate sequencing conditions");

            assert_eq!(cnf.clauses().len(), *expected);
        }
    }

    #[test]
    fn sequential_exactly_generates_n_clauses_when_inputs_equal_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        sequential_exactly(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 2);

        assert_eq!(cnf.clauses().len(), 2);
    }

    #[test]
    fn sequential_exactly_generates_one_unsat_clause_when_inputs_are_fewer_than_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        sequential_exactly(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 3);

        let clauses: &[Vec<Lit>] = cnf.clauses();

        assert_eq!(clauses.len(), 1);
        assert_eq!(clauses[0].len(), 0);
    }

    #[test]
    fn sequential_exactly_generates_one_unsat_clause_when_inputs_are_empty() {
        let mut cnf: Cnf = Cnf::new();

        sequential_exactly(&mut cnf, &[], 1);

        let clauses: &[Vec<Lit>] = cnf.clauses();

        assert_eq!(clauses.len(), 1);
        assert_eq!(clauses[0].len(), 0);
    }

    use std::collections::BTreeSet;

    use crate::sat::{BatsatSolver, SolveResult, Solver};

    /// Signature shared by the three public encoders.
    type Encoder = fn(&mut Cnf, &[Lit], usize) -> Option<()>;

    /// Largest number of inputs for the truth-table tests (about `(n + 3) * 2^n` solves per `n`).
    const MAX_N: usize = 9;

    /// Largest number of inputs for the model-counting test.
    const MAX_N_MODELS: usize = 8;

    /// Largest number of inputs for the cost tests, which never call the solver.
    const MAX_N_COST: usize = 60;

    /// Builds a formula with `n` fresh input variables and applies `encoder` to them.
    fn build(encoder: Encoder, n: usize, k: usize) -> (Cnf, Vec<Lit>) {
        let mut cnf = Cnf::new();
        let inputs: Vec<Lit> = (0..n)
            .map(|_| Lit::positive(cnf.new_var().expect("variable space exhausted")))
            .collect();
        encoder(&mut cnf, &inputs, k).expect("encoding failed");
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

    /// For every `n` in `0..=MAX_N`, every `k` in `0..=n + 2` (so `k > n` is
    /// covered) and every assignment to the inputs, checks that the solver
    /// agrees with `allowed(count, k)`, where `count` is how many inputs are true.
    fn check_every_assignment(name: &str, encoder: Encoder, allowed: fn(usize, usize) -> bool) {
        let solver = BatsatSolver;

        for n in 0..=MAX_N {
            for k in 0..=(n + 2) {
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
    fn at_most_matches_truth_table() {
        check_every_assignment("at_most", sequential_at_most, |count, k| count <= k);
    }

    #[test]
    fn at_least_matches_truth_table() {
        check_every_assignment("at_least", sequential_at_least, |count, k| count >= k);
    }

    #[test]
    fn exactly_matches_truth_table() {
        check_every_assignment("exactly", sequential_exactly, |count, k| count == k);
    }

    // ---- Model counting: registers must be uniquely determined by the inputs ----

    fn binomial(n: u64, k: u64) -> u64 {
        if k > n {
            return 0;
        }

        (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
    }

    /// Counts the models of `cnf` over ALL of its variables (inputs and
    /// registers) by blocking each model found. Stops early past `limit`.
    fn count_models(cnf: &Cnf, limit: u64) -> u64 {
        if *cnf.is_unsat() {
            return 0;
        }
        let vars: BTreeSet<Var> = cnf
            .clauses()
            .iter()
            .flatten()
            .map(|lit| lit.var())
            .collect();
        assert_eq!(
            vars.len() as u64,
            cnf.variable_count(),
            "a variable appears in no clause, so model counting would be unsound"
        );

        let solver = BatsatSolver;
        let mut cnf = cnf.clone();
        let mut count = 0;

        while let SolveResult::Sat(model) = solver.solve(&cnf) {
            count += 1;
            if count > limit {
                break;
            }
            let blocking = vars
                .iter()
                .map(|&var| {
                    let lit = Lit::positive(var);
                    if model[var.index() as usize] {
                        lit.negate()
                    } else {
                        lit
                    }
                })
                .collect();
            cnf.add_clause(blocking);
        }
        count
    }

    #[test]
    fn exactly_has_one_model_per_satisfying_input_assignment() {
        // If the registers are fully determined by the inputs, the number of
        // models over inputs AND registers is exactly C(n, k).
        for n in 0..=MAX_N_MODELS {
            for k in 0..=(n + 2) {
                let (cnf, _) = build(sequential_exactly, n, k);
                let expected = binomial(n as u64, k as u64);
                let actual = count_models(&cnf, expected);
                assert_eq!(actual, expected, "exactly: n={n}, k={k}");
            }
        }
    }

    // ---- Cost: each encoder must pick the cheaper of its two encodings ----

    /// Cost of one encoder call: new variables plus clauses, excluding the inputs.
    fn cost(encoder: Encoder, n: usize, k: usize) -> usize {
        let (cnf, _) = build(encoder, n, k);
        (usize::try_from(cnf.variable_count()).expect("converting u64 to usize") - n)
            + cnf.clauses().len()
    }

    #[test]
    fn at_most_picks_the_cheaper_encoding() {
        for n in 2..=MAX_N_COST {
            for k in 1..n {
                let direct = 3 * k * (n - k) + k + n;
                let inverse = 3 * k * (n - k) + 3 * n - 4 * k;
                assert_eq!(
                    cost(sequential_at_most, n, k),
                    direct.min(inverse),
                    "at_most: n={n}, k={k}"
                );
            }
        }
    }

    #[test]
    fn at_least_picks_the_cheaper_encoding() {
        for n in 2..=MAX_N_COST {
            for k in 1..n {
                let direct = 3 * k * (n - k) + 4 * k - n;
                let inverse = 3 * k * (n - k) + 2 * n - k;
                assert_eq!(
                    cost(sequential_at_least, n, k),
                    direct.min(inverse),
                    "at_least: n={n}, k={k}"
                );
            }
        }
    }

    #[test]
    fn exactly_picks_the_cheaper_encoding() {
        for n in 2..=MAX_N_COST {
            for k in 1..n {
                let direct = 5 * k * (n - k) + 4 * k;
                let inverse = 5 * k * (n - k) + 4 * (n - k);
                assert_eq!(
                    cost(sequential_exactly, n, k),
                    direct.min(inverse),
                    "exactly: n={n}, k={k}"
                );
            }
        }
    }
}

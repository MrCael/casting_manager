use crate::{Cnf, Lit, Var};

fn gen_seq_vars(cnf: &mut Cnf, n: usize, k: usize) -> Option<Vec<Vec<Var>>> {
    // Adjust this function to generate the registers shifted into a rectangle
    // Will have to figure out how to adjust the clause calculations later
    (0..n)
        .map(|i| {
            (0..k.min(i + 1))
                .map(|_| cnf.new_var())
                .collect::<Option<Vec<Var>>>()
        })
        .collect::<Option<Vec<Vec<Var>>>>()
}

fn get_cell_above(i: usize, j: usize, seq_vars: &[Vec<Var>]) -> Option<Var> {
    i.checked_sub(1)
        .and_then(|r: usize| seq_vars.get(r)?.get(j))
        .copied()
}

#[allow(dead_code, reason = "This function will be implemented later")]
pub fn sequential_at_most_explicit(
    cnf: &mut Cnf,
    inputs: &[Lit],
    n: usize,
    k: usize,
) -> Option<()> {
    let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;

    for (i, row) in seq_vars.iter().enumerate() {
        for (j, &s) in row.iter().enumerate() {
            // Condition 1 - NOT s[i-1][j] OR s[i][j]
            if let Some(prev) = get_cell_above(i, j, &seq_vars) {
                cnf.add_clause(vec![Lit::negative(prev), Lit::positive(s)]);
            }

            // Condition 2 - NOT x[i] OR NOT s[i-1][j-1] OR s[i][j]
            let mut clause = vec![inputs[i].negate(), Lit::positive(s)];

            if i > 0 && j > 0 {
                clause.push(Lit::negative(seq_vars[i - 1][j - 1]));
            }

            cnf.add_clause(clause);

            // Condition 3 - NOT s[i-1][k] OR NOT x[i]
            if j == k - 1
                && let Some(prev) = get_cell_above(i, j, &seq_vars)
            {
                cnf.add_clause(vec![Lit::negative(prev), inputs[i].negate()]);
            }
        }
    }

    Some(())
}

#[allow(dead_code, reason = "This function will be implemented later")]
pub fn sequential_at_least_explicit(
    cnf: &mut Cnf,
    inputs: &[Lit],
    n: usize,
    k: usize,
) -> Option<()> {
    let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;

    for (i, row) in seq_vars.iter().enumerate() {
        for (j, &s) in row.iter().enumerate() {
            // Condition 1 - NOT s[i][j] OR x[i] OR s[i-1][j]
            let mut clause: Vec<Lit> = vec![Lit::negative(s), inputs[i]];

            if let Some(prev) = get_cell_above(i, j, &seq_vars) {
                clause.push(Lit::positive(prev));
            }

            cnf.add_clause(clause);

            // Condition 2: NOT s[i][j] OR s[i-1][j-1]  (j = 0 is vacuous)
            if j > 0 {
                cnf.add_clause(vec![
                    Lit::negative(s),
                    Lit::positive(seq_vars[i - 1][j - 1]),
                ]);
            }
        }
    }

    cnf.add_clause(vec![Lit::positive(seq_vars[n - 1][k - 1])]);

    Some(())
}

#[allow(dead_code, reason = "This function will be implemented later")]
pub fn sequential_at_most(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    let n: usize = inputs.len();

    // If there are no inputs, we get Unsat
    if n == 0 {
        cnf.make_unsat();
    // If none can be true, we negate all inputs
    } else if k == 0 {
        for lit in inputs {
            cnf.add_clause(vec![lit.negate()]);
        }
    // If we have more variables than the max allowed, we need to add clauses to enforce the cardinality constraint
    } else if n > k {
        if (3 * k * n) - k <= (3 * ((n * n) / 2)) + (n / 2) {
            sequential_at_most_explicit(cnf, inputs, n, k)?;
        } else {
            let negated: Vec<Lit> = inputs.iter().map(|lit: &Lit| lit.negate()).collect();

            sequential_at_least_explicit(cnf, &negated, n, n - k)?;
        }
    }
    // If we have less than or equal to variables than the max allowed, we don't need to add any clauses

    Some(())
}

#[allow(dead_code, reason = "This function will be implemented later")]
pub fn sequential_at_least(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    let n: usize = inputs.len();

    // If we have no variables or we need more variables than we have, we get Unsat
    if n == 0 || n < k {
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
        if (3 * ((n * n) / 2)) - 3 * (n / 2) + k <= 3 * k * n {
            let negated: Vec<Lit> = inputs.iter().map(|lit: &Lit| lit.negate()).collect();

            sequential_at_most_explicit(cnf, &negated, n, n - k)?;
        } else {
            sequential_at_least_explicit(cnf, inputs, n, k)?;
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
        // exactly_explicit
    }

    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cnf, Lit, Var};

    #[test]
    fn get_seq_vars_returns_correct_dimensions() {
        let mut cnf: Cnf = Cnf::new();
        let n: usize = 5;
        let k: usize = 3;
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(&mut cnf, n, k).expect("variable allocation");

        assert_eq!(seq_vars.len(), n);

        for (i, row) in seq_vars.iter().enumerate() {
            assert_eq!(row.len(), k.min(i + 1));
        }
    }

    #[test]
    fn sequential_at_most_explicit_gives_correct_results() {
        for (n, k, expected) in &[(5, 1, 12), (9, 5, 86), (21, 4, 219), (28, 5, 371)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            let seq_vars: Vec<Vec<Var>> =
                gen_seq_vars(&mut cnf, *n - 1, *k).expect("sequence variable allocation");

            let num_seq_vars: usize = seq_vars.iter().flatten().collect::<Vec<_>>().len();

            sequential_at_most_explicit(&mut cnf, &inputs, *n, *k)
                .expect("calculate sequencing conditions");

            let cost: usize = cnf.clauses().len() + num_seq_vars;

            assert_eq!(cost, *expected);
        }
    }

    #[test]
    fn sequential_at_least_explicit_gives_correct_results() {
        for (n, k, expected) in &[(5, 1, 11), (9, 5, 97), (21, 4, 214), (28, 5, 363)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            let seq_vars: Vec<Vec<Var>> =
                gen_seq_vars(&mut cnf, *n, *k).expect("sequence variable allocation");

            let num_seq_vars: usize = seq_vars.iter().flatten().collect::<Vec<_>>().len();

            sequential_at_least_explicit(&mut cnf, &inputs, *n, *k)
                .expect("calculate sequencing conditions");

            let cost: usize = cnf.clauses().len() + num_seq_vars;

            assert_eq!(cost, *expected);
        }
    }

    #[test]
    fn sequential_at_most_gives_correct_results() {
        for (n, k, expected) in &[(5, 1, 12), (9, 5, 82), (21, 4, 219), (28, 5, 371)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            sequential_at_most(&mut cnf, &inputs, *k).expect("calculate sequencing conditions");

            let num_seq_vars: u64 = cnf.variable_count() - n;
            let num_clauses: u64 = cnf.clauses().len() as u64;

            assert_eq!(num_seq_vars + num_clauses, *expected);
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
    fn sequential_at_most_generates_one_unsat_clause_when_inputs_are_empty() {
        let mut cnf: Cnf = Cnf::new();

        sequential_at_most(&mut cnf, &[], 1);

        assert_eq!(cnf.clauses().len(), 1);
        assert!(cnf.is_unsat());
    }

    #[test]
    fn sequential_at_least_gives_correct_results() {
        for (n, k, expected) in &[(5, 1, 11), (9, 5, 75), (21, 4, 214), (28, 5, 363)] {
            let mut cnf: Cnf = Cnf::new();
            let inputs: Vec<Lit> = (0..*n)
                .map(|_| Lit::positive(cnf.new_var().expect("variable allocation")))
                .collect();

            sequential_at_least(&mut cnf, &inputs, *k).expect("calculate sequencing conditions");

            let num_seq_vars: u64 = cnf.variable_count() - n;
            let num_clauses: u64 = cnf.clauses().len() as u64;

            assert_eq!(num_seq_vars + num_clauses, *expected);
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
    fn sequential_at_least_generates_one_unsat_clause_when_inputs_are_empty() {
        let mut cnf: Cnf = Cnf::new();

        sequential_at_least(&mut cnf, &[], 1);

        assert_eq!(cnf.clauses().len(), 1);
        assert!(cnf.is_unsat());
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
}

use crate::{Cnf, Lit, Var};

fn gen_seq_vars(cnf: &mut Cnf, n: usize, k: usize) -> Option<Vec<Vec<Var>>> {
    (0..n)
        .map(|i| {
            (0..k.min(i + 1))
                .map(|_| cnf.new_var())
                .collect::<Option<Vec<Var>>>()
        })
        .collect::<Option<Vec<Vec<Var>>>>()
}

#[allow(dead_code, reason = "This function will be implemented later")]
fn calc_at_most_explicit_variables(n: usize, k: usize) -> usize {
    // I think there might be some issues with overflow in cases with large numbers
    (k * n) - ((k * k) / 2) - (k / 2) - (k % 2)
}

#[allow(dead_code, reason = "This function will be implemented later")]
fn calc_at_most_explicit_clauses(n: usize, k: usize) -> usize {
    // I think there might be some issues with overflow in cases with large numbers
    (2 * k * n) - (2 * k) - (k * k) + 1
}

#[allow(dead_code, reason = "This function will be implemented later")]
fn calc_at_most_explicit_cost(n: usize, k: usize) -> usize {
    // I think there might be some issues with overflow in cases with large numbers

    // TODO: Add scalars to account for influence of each term on runtime if needed
    calc_at_most_explicit_variables(n, k) + calc_at_most_explicit_clauses(n, k)
}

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
    // If we have less than or equal to variables than the max allowed, we don't need to add any clauses
    // If we have more variables than the max allowed, we need to add clauses to enforce the cardinality constraint
    } else if n > k {
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;

        for i in 0..n {
            // Rule 1: Start counting
            cnf.add_clause(vec![inputs[i].negate(), Lit::positive(seq_vars[i][0])]);

            if i > 0 {
                for j in 0..seq_vars[i - 1].len() {
                    // Rule 2: If the previous count is already j, then the current count is at least j
                    cnf.add_clause(vec![
                        Lit::negative(seq_vars[i - 1][j]),
                        Lit::positive(seq_vars[i][j]),
                    ]);
                }

                for j in 1..seq_vars[i].len() {
                    // Rule 3: If the previous count is j-1 and the current input is true, then the current count is j
                    cnf.add_clause(vec![
                        inputs[i].negate(),
                        Lit::negative(seq_vars[i - 1][j - 1]),
                        Lit::positive(seq_vars[i][j]),
                    ]);
                }
            }
        }

        // Rule 4: We can't have seen our number already and have another one true
        cnf.add_clause(vec![
            Lit::negative(seq_vars[n - 2][k - 1]),
            inputs[n - 1].negate(),
        ]);
    }

    // Return Some(()) to indicate success
    // Required because the function returns Option<()> to accomodate early return if a variable can't be allocated
    Some(())
}

pub fn sequential_at_least(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    let n: usize = inputs.len();

    let Some(max_negated) = n.checked_sub(k) else {
        cnf.make_unsat();
        return Some(());
    };

    let negated: Vec<Lit> = inputs.iter().map(|lit: &Lit| lit.negate()).collect();
    sequential_at_most(cnf, &negated, max_negated)
}

#[allow(dead_code, reason = "This function will be implemented later")]
fn at_least_explicit(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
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
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, k)?;

        for (i, row) in seq_vars.iter().enumerate() {
            for (j, &s) in row.iter().enumerate() {
                // Condition 1: NOT s_i_j OR x_i OR s_{i-1}_j
                let mut clause: Vec<Lit> = vec![Lit::negative(s), inputs[i]];

                // If the cell above the current cell exists, add it to the condition
                if let Some(&prev) = i.checked_sub(1).and_then(|r: usize| seq_vars[r].get(j)) {
                    clause.push(Lit::positive(prev));
                }

                cnf.add_clause(clause);

                // Condition 2: NOT s_i_j OR s_{i-1}_{j-1}  (j = 0 is vacuous)
                if j > 0 {
                    cnf.add_clause(vec![
                        Lit::negative(s),
                        Lit::positive(seq_vars[i - 1][j - 1]),
                    ]);
                }
            }
        }

        cnf.add_clause(vec![Lit::positive(seq_vars[n - 1][k - 1])]);
    }

    Some(())
}

pub fn sequential_exactly(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    sequential_at_most(cnf, inputs, k)?;

    if !cnf.is_unsat() {
        return sequential_at_least(cnf, inputs, k);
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
    fn sequential_at_most_generates_correct_clauses_three_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        sequential_at_most(
            &mut cnf,
            &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
            2,
        );

        assert_eq!(cnf.clauses().len(), 9);
    }

    #[test]
    #[allow(
        clippy::many_single_char_names,
        reason = "short names are clear for SAT variables in tests"
    )]
    fn sequential_at_most_generates_correct_clauses_five_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let v: Var = cnf.new_var().expect("variable allocation");
        let w: Var = cnf.new_var().expect("variable allocation");
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        sequential_at_most(
            &mut cnf,
            &[
                Lit::positive(v),
                Lit::positive(w),
                Lit::positive(x),
                Lit::positive(y),
                Lit::positive(z),
            ],
            3,
        );

        assert_eq!(cnf.clauses().len(), 22);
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

        let clauses: &[Vec<Lit>] = cnf.clauses();

        assert_eq!(clauses.len(), 1);
        assert_eq!(clauses[0].len(), 0);
    }

    #[test]
    fn sequential_at_least_generates_correct_clauses_three_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        sequential_at_least(
            &mut cnf,
            &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
            2,
        );

        assert_eq!(cnf.clauses().len(), 6);
    }

    #[test]
    #[allow(
        clippy::many_single_char_names,
        reason = "short names are clear for SAT variables in tests"
    )]
    fn sequential_at_least_generates_correct_clauses_five_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let v: Var = cnf.new_var().expect("variable allocation");
        let w: Var = cnf.new_var().expect("variable allocation");
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        sequential_at_least(
            &mut cnf,
            &[
                Lit::positive(v),
                Lit::positive(w),
                Lit::positive(x),
                Lit::positive(y),
                Lit::positive(z),
            ],
            3,
        );

        assert_eq!(cnf.clauses().len(), 17);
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
        assert_eq!(cnf.clauses()[0].len(), 0);
    }

    #[test]
    fn sequential_at_least_generates_one_unsat_clause_when_inputs_are_empty() {
        let mut cnf: Cnf = Cnf::new();

        sequential_at_least(&mut cnf, &[], 1);

        let clauses: &[Vec<Lit>] = cnf.clauses();

        assert_eq!(clauses.len(), 1);
        assert_eq!(clauses[0].len(), 0);
    }

    #[test]
    fn sequential_exactly_generates_correct_clauses_three_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        sequential_exactly(
            &mut cnf,
            &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
            2,
        );

        assert_eq!(cnf.clauses().len(), 15);
    }

    #[test]
    #[allow(
        clippy::many_single_char_names,
        reason = "short names are clear for SAT variables in tests"
    )]
    fn sequential_exactly_generates_correct_clauses_five_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let v: Var = cnf.new_var().expect("variable allocation");
        let w: Var = cnf.new_var().expect("variable allocation");
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        sequential_exactly(
            &mut cnf,
            &[
                Lit::positive(v),
                Lit::positive(w),
                Lit::positive(x),
                Lit::positive(y),
                Lit::positive(z),
            ],
            3,
        );

        assert_eq!(cnf.clauses().len(), 39);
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

    #[test]
    fn at_least_explicit_generates_correct_clauses_three_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        at_least_explicit(
            &mut cnf,
            &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
            2,
        );

        assert_eq!(cnf.clauses().len(), 8);
    }

    #[test]
    #[allow(
        clippy::many_single_char_names,
        reason = "short names are clear for SAT variables in tests"
    )]
    fn at_least_explicit_generates_correct_clauses_five_inputs() {
        let mut cnf: Cnf = Cnf::new();
        let v: Var = cnf.new_var().expect("variable allocation");
        let w: Var = cnf.new_var().expect("variable allocation");
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");
        let z: Var = cnf.new_var().expect("variable allocation");

        at_least_explicit(
            &mut cnf,
            &[
                Lit::positive(v),
                Lit::positive(w),
                Lit::positive(x),
                Lit::positive(y),
                Lit::positive(z),
            ],
            3,
        );

        assert_eq!(cnf.clauses().len(), 20);
    }

    #[test]
    fn at_least_explicit_generates_n_clauses_when_inputs_equal_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        at_least_explicit(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 2);

        assert_eq!(cnf.clauses().len(), 2);
    }

    #[test]
    fn at_least_explicit_generates_one_unsat_clause_when_inputs_are_fewer_than_k() {
        let mut cnf: Cnf = Cnf::new();
        let x: Var = cnf.new_var().expect("variable allocation");
        let y: Var = cnf.new_var().expect("variable allocation");

        at_least_explicit(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 3);

        let clauses: &[Vec<Lit>] = cnf.clauses();

        assert_eq!(clauses.len(), 1);
        assert_eq!(clauses[0].len(), 0);
    }

    #[test]
    fn at_least_explicit_generates_one_unsat_clause_when_inputs_are_empty() {
        let mut cnf: Cnf = Cnf::new();

        at_least_explicit(&mut cnf, &[], 1);

        let clauses: &[Vec<Lit>] = cnf.clauses();

        assert_eq!(clauses.len(), 1);
        assert_eq!(clauses[0].len(), 0);
    }

    #[test]
    fn calc_at_most_explicit_variables_generates_accurate_numbers() {
        assert_eq!(calc_at_most_explicit_variables(5, 2), 7);
        assert_eq!(calc_at_most_explicit_variables(9, 5), 30);
        assert_eq!(calc_at_most_explicit_variables(20, 10), 145);
        assert_eq!(calc_at_most_explicit_variables(28, 20), 350);
    }

    #[test]
    fn calc_at_most_explicit_clauses_generates_accurate_numbers() {
        assert_eq!(calc_at_most_explicit_clauses(5, 2), 13);
        assert_eq!(calc_at_most_explicit_clauses(9, 5), 56);
        assert_eq!(calc_at_most_explicit_clauses(20, 10), 281);
        assert_eq!(calc_at_most_explicit_clauses(28, 20), 681);
    }

    #[test]
    fn calc_at_most_explicit_cost_generates_accurate_numbers() {
        assert_eq!(calc_at_most_explicit_cost(5, 2), 20);
        assert_eq!(calc_at_most_explicit_cost(9, 5), 86);
        assert_eq!(calc_at_most_explicit_cost(20, 10), 426);
        assert_eq!(calc_at_most_explicit_cost(28, 20), 1031);
    }
}

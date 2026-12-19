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
fn should_use_at_most(n: usize, k: usize) -> bool {
    n <= 4 * k
}

// #[allow(dead_code, reason = "This function will be implemented later")]
// fn sequential_at_most_explicit(cnf: &mut Cnf, inputs: &[Lit], seq_vars: Vec<Vec<Var>>) -> Option<()> {
// 	for i in 0..seq_vars.len() {
// 		// Rule 1: Start counting
// 		cnf.add_clause(vec![inputs[i].negate(), Lit::positive(seq_vars[i][0])]);

// 		if i > 0 {
// 			for j in 0..seq_vars[i - 1].len() {
// 				// Rule 2: If the previous count is already j, then the current count is at least j
// 				cnf.add_clause(vec![
// 					Lit::negative(seq_vars[i - 1][j]),
// 					Lit::positive(seq_vars[i][j]),
// 				]);
// 			}

// 			for j in 1..seq_vars[i].len() {
// 				// Rule 3: If the previous count is j-1 and the current input is true, then the current count is j
// 				cnf.add_clause(vec![
// 					inputs[i].negate(),
// 					Lit::negative(seq_vars[i - 1][j - 1]),
// 					Lit::positive(seq_vars[i][j]),
// 				]);
// 			}
// 		}
// 	}

// 	// Rule 4: We can't have seen our number already and have another one true
// 	cnf.add_clause(vec![
// 		Lit::negative(*seq_vars.last()?.last()?),
// 		inputs.last()?.negate(),
// 	]);

// 	Some(())
// }

// fn sequential_at_least_explicit(cnf: &mut Cnf, inputs: &[Lit], seq_vars: Vec<Vec<Var>>) -> Option<()> {
// 	for (i, row) in seq_vars.iter().enumerate() {
// 		for (j, &s) in row.iter().enumerate() {
// 			// Condition 1: NOT s_i_j OR x_i OR s_{i-1}_j
// 			let mut clause: Vec<Lit> = vec![Lit::negative(s), inputs[i]];

// 			// If the cell above the current cell exists, add it to the condition
// 			if let Some(&prev) = i.checked_sub(1).and_then(|row: usize| seq_vars[row].get(j)) {
// 				clause.push(Lit::positive(prev));
// 			}

// 			cnf.add_clause(clause);

// 			// Condition 2: NOT s_i_j OR s_{i-1}_{j-1}  (j = 0 is vacuous)
// 			if j > 0 {
// 				cnf.add_clause(vec![
// 					Lit::negative(s),
// 					Lit::positive(seq_vars[i - 1][j - 1]),
// 				]);
// 			}
// 		}
// 	}

// 	cnf.add_clause(vec![Lit::positive(*seq_vars.last()?.last()?)]);

// 	Some(())
// }

#[allow(dead_code, reason = "This function will be implemented later")]
fn sequential_at_most_at_least_explicit(
    cnf: &mut Cnf,
    inputs: &[Lit],
    n: usize,
    k: usize,
) -> Option<()> {
    if should_use_at_most(n, k) {
        // at_most conditions
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n - 1, k)?;

        for i in 0..seq_vars.len() {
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
            Lit::negative(*seq_vars.last()?.last()?),
            inputs.last()?.negate(),
        ]);
    } else {
        // at_least conditions
        let seq_vars: Vec<Vec<Var>> = gen_seq_vars(cnf, n, n - k)?;

        for (i, row) in seq_vars.iter().enumerate() {
            for (j, &s) in row.iter().enumerate() {
                // Condition 1: NOT s_i_j OR x_i OR s_{i-1}_j
                let mut clause: Vec<Lit> = vec![Lit::negative(s), inputs[i]];

                // If the cell above the current cell exists, add it to the condition
                if let Some(&prev) = i.checked_sub(1).and_then(|row: usize| seq_vars[row].get(j)) {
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

        cnf.add_clause(vec![Lit::positive(*seq_vars.last()?.last()?)]);
    }

    Some(())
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
        sequential_at_most_at_least_explicit(cnf, inputs, n, k)?;
    }

    Some(())
}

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
        sequential_at_most_at_least_explicit(cnf, inputs, n, k)?;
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
    fn should_use_at_most_gives_correct_result() {
        assert!(should_use_at_most(5, 3));
        assert!(should_use_at_most(12, 3));
        assert!(!should_use_at_most(20, 3));
        assert!(!should_use_at_most(10, 2));
    }

    #[test]
    fn sequential_at_most_at_least_explicit_gives_correct_results() {
        // Test multiple inputs here
    }

    // Tests for each at_most and at_least edge case

    // #[test]
    // fn sequential_at_most_explicit_correct_clauses_three_inputs() {
    // 	let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");
    // 	let seq_vars: Vec<Vec<Var>> = gen_seq_vars(&mut cnf, 3, 2).expect("generated sequence variables");

    //     sequential_at_most_explicit(
    //         &mut cnf,
    //         &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
    // 		seq_vars
    //     );

    //     assert_eq!(cnf.clauses().len(), 9);
    // }

    // #[test]
    // #[allow(
    //     clippy::many_single_char_names,
    //     reason = "short names are clear for SAT variables in tests"
    // )]
    // fn sequential_at_most_explicit_generates_correct_clauses_five_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let v: Var = cnf.new_var().expect("variable allocation");
    //     let w: Var = cnf.new_var().expect("variable allocation");
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");
    // 	let seq_vars: Vec<Vec<Var>> = gen_seq_vars(&mut cnf, 5, 3).expect("generated sequence variables");

    //     sequential_at_most_explicit(
    //         &mut cnf,
    //         &[
    //             Lit::positive(v),
    //             Lit::positive(w),
    //             Lit::positive(x),
    //             Lit::positive(y),
    //             Lit::positive(z),
    //         ],
    //         seq_vars
    //     );

    //     assert_eq!(cnf.clauses().len(), 22);
    // }

    // #[test]
    // fn sequential_at_least_explicit_generates_correct_clauses_three_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");
    // 	let seq_vars: Vec<Vec<Var>> = gen_seq_vars(&mut cnf, 3, 2).expect("generated sequence variables");

    //     sequential_at_least_explicit(
    //         &mut cnf,
    //         &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
    //         seq_vars,
    //     );

    //     assert_eq!(cnf.clauses().len(), 8);
    // }

    // #[test]
    // #[allow(
    //     clippy::many_single_char_names,
    //     reason = "short names are clear for SAT variables in tests"
    // )]
    // fn sequential_at_least_explicit_generates_correct_clauses_five_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let v: Var = cnf.new_var().expect("variable allocation");
    //     let w: Var = cnf.new_var().expect("variable allocation");
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");
    // 	let seq_vars: Vec<Vec<Var>> = gen_seq_vars(&mut cnf, 5, 3).expect("generated sequence variables");

    //     sequential_at_least_explicit(
    //         &mut cnf,
    //         &[
    //             Lit::positive(v),
    //             Lit::positive(w),
    //             Lit::positive(x),
    //             Lit::positive(y),
    //             Lit::positive(z),
    //         ],
    //         seq_vars,
    //     );

    //     assert_eq!(cnf.clauses().len(), 20);
    // }

    // #[test]
    // fn sequential_at_most_generates_correct_clauses_three_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     sequential_at_most(
    //         &mut cnf,
    //         &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
    //         2,
    //     );

    //     assert_eq!(cnf.clauses().len(), 9);
    // }

    // #[test]
    // #[allow(
    //     clippy::many_single_char_names,
    //     reason = "short names are clear for SAT variables in tests"
    // )]
    // fn sequential_at_most_generates_correct_clauses_five_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let v: Var = cnf.new_var().expect("variable allocation");
    //     let w: Var = cnf.new_var().expect("variable allocation");
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     sequential_at_most(
    //         &mut cnf,
    //         &[
    //             Lit::positive(v),
    //             Lit::positive(w),
    //             Lit::positive(x),
    //             Lit::positive(y),
    //             Lit::positive(z),
    //         ],
    //         3,
    //     );

    //     assert_eq!(cnf.clauses().len(), 22);
    // }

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

    // #[test]
    // fn sequential_at_least_generates_correct_clauses_three_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     sequential_at_least(
    //         &mut cnf,
    //         &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
    //         2,
    //     );

    //     assert_eq!(cnf.clauses().len(), 8);
    // }

    // #[test]
    // #[allow(
    //     clippy::many_single_char_names,
    //     reason = "short names are clear for SAT variables in tests"
    // )]
    // fn sequential_at_least_generates_correct_clauses_five_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let v: Var = cnf.new_var().expect("variable allocation");
    //     let w: Var = cnf.new_var().expect("variable allocation");
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     sequential_at_least(
    //         &mut cnf,
    //         &[
    //             Lit::positive(v),
    //             Lit::positive(w),
    //             Lit::positive(x),
    //             Lit::positive(y),
    //             Lit::positive(z),
    //         ],
    //         3,
    //     );

    //     assert_eq!(cnf.clauses().len(), 20);
    // }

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

    // #[test]
    // fn sequential_exactly_generates_correct_clauses_three_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     sequential_exactly(
    //         &mut cnf,
    //         &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
    //         2,
    //     );

    //     assert_eq!(cnf.clauses().len(), 15);
    // }

    // #[test]
    // #[allow(
    //     clippy::many_single_char_names,
    //     reason = "short names are clear for SAT variables in tests"
    // )]
    // fn sequential_exactly_generates_correct_clauses_five_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let v: Var = cnf.new_var().expect("variable allocation");
    //     let w: Var = cnf.new_var().expect("variable allocation");
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     sequential_exactly(
    //         &mut cnf,
    //         &[
    //             Lit::positive(v),
    //             Lit::positive(w),
    //             Lit::positive(x),
    //             Lit::positive(y),
    //             Lit::positive(z),
    //         ],
    //         3,
    //     );

    //     assert_eq!(cnf.clauses().len(), 39);
    // }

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

    // #[test]
    // fn at_least_explicit_generates_correct_clauses_three_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     at_least_explicit(
    //         &mut cnf,
    //         &[Lit::positive(x), Lit::positive(y), Lit::positive(z)],
    //         2,
    //     );

    //     assert_eq!(cnf.clauses().len(), 8);
    // }

    // #[test]
    // #[allow(
    //     clippy::many_single_char_names,
    //     reason = "short names are clear for SAT variables in tests"
    // )]
    // fn at_least_explicit_generates_correct_clauses_five_inputs() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let v: Var = cnf.new_var().expect("variable allocation");
    //     let w: Var = cnf.new_var().expect("variable allocation");
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");
    //     let z: Var = cnf.new_var().expect("variable allocation");

    //     at_least_explicit(
    //         &mut cnf,
    //         &[
    //             Lit::positive(v),
    //             Lit::positive(w),
    //             Lit::positive(x),
    //             Lit::positive(y),
    //             Lit::positive(z),
    //         ],
    //         3,
    //     );

    //     assert_eq!(cnf.clauses().len(), 20);
    // }

    // #[test]
    // fn at_least_explicit_generates_n_clauses_when_inputs_equal_k() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");

    //     at_least_explicit(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 2);

    //     assert_eq!(cnf.clauses().len(), 2);
    // }

    // #[test]
    // fn at_least_explicit_generates_one_unsat_clause_when_inputs_are_fewer_than_k() {
    //     let mut cnf: Cnf = Cnf::new();
    //     let x: Var = cnf.new_var().expect("variable allocation");
    //     let y: Var = cnf.new_var().expect("variable allocation");

    //     at_least_explicit(&mut cnf, &[Lit::positive(x), Lit::positive(y)], 3);

    //     let clauses: &[Vec<Lit>] = cnf.clauses();

    //     assert_eq!(clauses.len(), 1);
    //     assert_eq!(clauses[0].len(), 0);
    // }

    // #[test]
    // fn at_least_explicit_generates_one_unsat_clause_when_inputs_are_empty() {
    //     let mut cnf: Cnf = Cnf::new();

    //     at_least_explicit(&mut cnf, &[], 1);

    //     let clauses: &[Vec<Lit>] = cnf.clauses();

    //     assert_eq!(clauses.len(), 1);
    //     assert_eq!(clauses[0].len(), 0);
    // }
}

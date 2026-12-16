use crate::{Cnf, Lit, Var};

pub fn sequential_at_most(cnf: &mut Cnf, inputs: &[Lit], k: usize) -> Option<()> {
    if inputs.len() > k {
        let width = k + 1;
        let seq_vars: Vec<Vec<Var>> = (0..inputs.len())
            .map(|i| {
                (0..width.min(i + 1))
                    .map(|_| cnf.new_var())
                    .collect::<Option<Vec<Var>>>()
            })
            .collect::<Option<Vec<Vec<Var>>>>()?;

        for i in 0..inputs.len() {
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

        // Rule 4: The final count must be at most k
        cnf.add_clause(vec![Lit::negative(seq_vars[inputs.len() - 1][k])]);
    }

    // Return Some(()) to indicate success
    // Required because the function returns Option<()> to accomodate early return if a variable can't be allocated
    Some(())
}

pub fn sequential_at_least(_cnf: &mut Cnf, _inputs: &[Lit], _k: usize) -> Option<()> {
    // code

    Some(())
}

pub fn sequential_exactly(_cnf: &mut Cnf, _inputs: &[Lit], _k: usize) -> Option<()> {
    // code

    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cnf, Lit, Var};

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

        assert_eq!(cnf.clauses().len(), 10);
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

        assert_eq!(cnf.clauses().len(), 25);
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
    fn sequential_at_most_generates_no_clauses_when_inputs_are_empty() {
        let mut cnf: Cnf = Cnf::new();

        sequential_at_most(&mut cnf, &[], 1);

        assert_eq!(cnf.clauses().len(), 0);
    }
}

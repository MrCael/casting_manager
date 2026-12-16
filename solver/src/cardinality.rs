use crate::{Cnf, Lit};

pub fn sequential_at_most(cnf: &mut Cnf, k: usize) {
	let width = k + 1;
	let clauses = Vec<Vec<Lit>>::new();
	let seq_vars: Vec<Var> = (0..width * k + 1).map(|_| cnf.new_var()).collect();
}
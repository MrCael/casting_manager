//! Basic types for building formulas in conjunctive normal form (CNF).

/// The identity of one Boolean variable.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Var(u32);

impl Var {
    /// Returns this variable's zero-based index.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.0
    }
}

/// A variable that is either positive (`x`) or negated (`!x`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Lit {
    var: Var,
    positive: bool,
}

impl Lit {
    /// Creates the positive literal `x`.
    #[must_use]
    pub const fn positive(var: Var) -> Self {
        Self {
            var,
            positive: true,
        }
    }

    /// Creates the negative literal `!x`.
    #[must_use]
    pub const fn negative(var: Var) -> Self {
        Self {
            var,
            positive: false,
        }
    }

    /// Returns the variable used by this literal.
    #[must_use]
    pub const fn var(self) -> Var {
        self.var
    }

    /// Returns true for a positive literal.
    #[must_use]
    pub const fn is_positive(self) -> bool {
        self.positive
    }

    /// Returns the opposite literal: `x` becomes `!x`, and vice versa.
    #[must_use]
    pub const fn negate(self) -> Self {
        Self {
            var: self.var,
            positive: !self.positive,
        }
    }
}

/// A disjunction of literals, such as `(a OR !b OR c)`.
pub type Clause = Vec<Lit>;

/// Assigns a distinct, zero-based ID to each new Boolean variable.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct VarAllocator {
    next: u32,
}

impl VarAllocator {
    /// Returns the next variable, or `None` if its ID cannot fit in a `u32`.
    fn allocate(&mut self) -> Option<Var> {
        let index: u32 = self.next;
        self.next = self.next.checked_add(1)?;
        Some(Var(index))
    }
}

/// A CNF formula: a collection of clauses, all of which must be true.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cnf {
    variables: VarAllocator,
    clauses: Vec<Clause>,
    is_unsat: bool,
}

impl Cnf {
    /// Creates an empty CNF formula.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Allocates a new variable with an ID not used by this formula.
    ///
    /// Returns `None` if the variable ID space is exhausted.
    pub fn new_var(&mut self) -> Option<Var> {
        self.variables.allocate()
    }

    /// Adds a clause to the formula and marks Unsat if clause is empty
    pub fn add_clause(&mut self, clause: Clause) {
        self.is_unsat |= clause.is_empty();
        self.clauses.push(clause);
    }

    /// Adds an Unsat clause.
    pub fn make_unsat(&mut self) {
        self.add_clause(vec![]);
    }

    /// Returns true if cnf is known to be Unsat/has an empty clause
    #[must_use]
    pub fn is_unsat(&self) -> bool {
        self.is_unsat
    }

    /// Returns the number of variables allocated by this formula.
    #[must_use]
    pub fn variable_count(&self) -> u32 {
        self.variables.next
    }

    /// Returns the formula's clauses without copying them.
    #[must_use]
    pub fn clauses(&self) -> &[Clause] {
        &self.clauses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn var_index_returns_the_stored_id() {
        let var: Var = Var(7);

        assert_eq!(var.index(), 7);
    }

    #[test]
    fn literal_constructors_set_the_sign() {
        let var: Var = Var(3);
        let positive: Lit = Lit::positive(var);
        let negative: Lit = Lit::negative(var);

        assert_eq!(positive.var(), var);
        assert!(positive.is_positive());

        assert_eq!(negative.var(), var);
        assert!(!negative.is_positive());
    }

    #[test]
    fn negating_a_literal_flips_its_sign() {
        let var: Var = Var(4);
        let positive: Lit = Lit::positive(var);
        let negative: Lit = positive.negate();

        assert_eq!(negative.var(), var);
        assert!(!negative.is_positive());
        assert_eq!(negative.negate(), positive);
    }

    #[test]
    fn cnf_allocates_variables_with_increasing_ids() {
        let mut cnf: Cnf = Cnf::new();

        assert_eq!(cnf.new_var().map(Var::index), Some(0));
        assert_eq!(cnf.new_var().map(Var::index), Some(1));
        assert_eq!(cnf.variable_count(), 2);
    }

    #[test]
    fn cnf_stores_added_clauses() {
        let mut cnf: Cnf = Cnf::new();
        let first: Var = Var(0);
        let second: Var = Var(1);
        let clause: Vec<Lit> = vec![Lit::positive(first), Lit::negative(second)];

        cnf.add_clause(clause.clone());

        assert_eq!(cnf.clauses(), &[clause]);
    }

    #[test]
    fn cnf_accepts_an_empty_clause() {
        let mut cnf: Cnf = Cnf::new();

        cnf.add_clause(Vec::new());

        assert_eq!(cnf.clauses(), &[Vec::<Lit>::new()]);
        assert!(cnf.is_unsat());
    }
}

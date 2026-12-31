use crate::{CNFResult, Cast, Dance, Dancer};
use std::cmp::Ordering;
use std::collections::HashSet;

/// One way a result breaks a hard constraint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    /// H3: the dance is not in the order exactly once.
    DancePlacement { dance: u32, times: usize },

    /// H9: the cast size is outside the dance's bounds.
    CastSize { dance: u32, size: usize },

    /// The result has no cast entry for this dance.
    MissingCast { dance: u32 },

    /// The same dancer is listed more than once in one dance.
    DuplicateDancer { dance: u32, dancer: u32 },

    /// The result has more than one cast entry for this dance.
    DuplicateCast { dance: u32 },

    /// The result mentions a dance that is not in the problem.
    UnknownDance(u32),

    /// The result mentions a dancer who is not in the problem.
    UnknownDancer(u32),
}

/// Every dance in the result must exist in the problem.
fn check_dance_ids(result: &CNFResult, dances: &[Dance], violations: &mut Vec<Violation>) {
    let known: HashSet<u32> = dances.iter().map(Dance::id).collect();
    let used: HashSet<u32> = result
        .ordering
        .iter()
        .chain(result.casting.iter().map(|cast: &Cast| &cast.dance))
        .copied()
        .collect();

    violations.extend(
        used.difference(&known)
            .copied()
            .map(Violation::UnknownDance),
    );
}

/// H3: every dance appears in the order exactly once.
fn check_placement(result: &CNFResult, dances: &[Dance], violations: &mut Vec<Violation>) {
    for dance in dances {
        let times: usize = result
            .ordering
            .iter()
            .filter(|&&id| id == dance.id())
            .count();

        if times != 1 {
            violations.push(Violation::DancePlacement {
                dance: dance.id(),
                times,
            });
        }
    }
}

/// H9: every dance has a cast of real, distinct dancers within its size bounds.
#[allow(clippy::similar_names)]
fn check_casts(
    result: &CNFResult,
    dancers: &[Dancer],
    dances: &[Dance],
    violations: &mut Vec<Violation>,
) -> Option<()> {
    let known: HashSet<u32> = dancers.iter().map(Dancer::id).collect();

    for dance in dances {
        // Ensure exactly one casting per dance is included in result
        let cast: &[u32] = match result
            .casting
            .iter()
            .filter(|cast: &&Cast| cast.dance == dance.id())
            .count()
            .cmp(&1)
        {
            Ordering::Less => {
                violations.push(Violation::MissingCast { dance: dance.id() });
                continue;
            }
            Ordering::Equal => result.cast_for(dance.id())?,
            Ordering::Greater => {
                violations.push(Violation::DuplicateCast { dance: dance.id() });
                continue;
            }
        };

        let mut seen: HashSet<u32> = HashSet::new();

        for dancer in cast {
            if !known.contains(dancer) {
                violations.push(Violation::UnknownDancer(*dancer));
            }

            if !seen.insert(*dancer) {
                violations.push(Violation::DuplicateDancer {
                    dance: dance.id(),
                    dancer: *dancer,
                });
            }
        }

        let size: usize = seen.len();

        if size < dance.min_cast as usize || size > dance.max_cast as usize {
            violations.push(Violation::CastSize {
                dance: dance.id(),
                size,
            });
        }
    }

    Some(())
}

/// Checks a result against the problem and returns every broken hard constraint.
///
/// An empty list means the result is valid. This never looks at the CNF, so a
/// bug in an encoder cannot hide itself here.
#[must_use]
#[allow(clippy::similar_names)]
pub fn verify(result: &CNFResult, dancers: &[Dancer], dances: &[Dance]) -> Vec<Violation> {
    let mut violations: Vec<Violation> = Vec::new();

    check_dance_ids(result, dances, &mut violations);
    check_placement(result, dances, &mut violations);
    check_casts(result, dancers, dances, &mut violations);

    violations
}

#[cfg(test)]
#[allow(clippy::similar_names)]
mod tests {
    use super::*;
    use crate::{
        BatsatSolver, Cnf, Gender, SolveResult, Solver, Var, decode, encode_casting,
        encode_ordering,
    };

    use proptest::prelude::*;

    fn dancers(count: usize) -> Vec<Dancer> {
        (0..count)
            .map(|index: usize| Dancer::new(format!("dancer_{index}"), Gender::Female))
            .collect()
    }

    /// Two dances that each need 1 or 2 dancers, three dancers, and a valid result.
    fn fixture() -> (Vec<Dancer>, Vec<Dance>, CNFResult) {
        let dancers: Vec<Dancer> = dancers(3);

        let dances: Vec<Dance> = vec![
            Dance::new("Opener".to_owned(), 180, 1, 2),
            Dance::new("Finale".to_owned(), 240, 1, 2),
        ];

        let casting: Vec<Cast> = vec![
            Cast::new(dances[0].id(), vec![dancers[0].id(), dancers[1].id()]),
            Cast::new(dances[1].id(), vec![dancers[2].id()]),
        ];

        let ordering: Vec<u32> = vec![dances[1].id(), dances[0].id()];

        (dancers, dances, CNFResult::new(casting, ordering))
    }

    #[test]
    fn accepts_a_valid_result() {
        let (dancers, dances, result) = fixture();

        assert_eq!(verify(&result, &dancers, &dances), vec![]);
    }

    #[test]
    fn reports_a_missing_cast() {
        let (dancers, dances, mut result) = fixture();

        let opener: u32 = dances[0].id();
        result.casting.retain(|cast: &Cast| cast.dance != opener);

        assert_eq!(
            verify(&result, &dancers, &dances),
            vec![Violation::MissingCast { dance: opener }]
        );
    }

    #[test]
    fn reports_invalid_dance_placement() {
        let (dancers, dances, mut result) = fixture();
        let opener: u32 = dances[0].id();
        let finale: u32 = dances[1].id();
        result.ordering = vec![opener, opener];

        assert_eq!(
            verify(&result, &dancers, &dances),
            vec![
                Violation::DancePlacement {
                    dance: opener,
                    times: 2
                },
                Violation::DancePlacement {
                    dance: finale,
                    times: 0
                }
            ]
        );
    }

    #[test]
    fn reports_invalid_cast_size() {
        let (dancers, dances, mut result) = fixture();

        let opener: u32 = dances[0].id();
        let finale: u32 = dances[1].id();
        result.casting[0].dancers = vec![];
        result.casting[1].dancers = (0..dancers.len()).map(|i: usize| dancers[i].id()).collect();

        assert_eq!(
            verify(&result, &dancers, &dances),
            vec![
                Violation::CastSize {
                    dance: opener,
                    size: 0
                },
                Violation::CastSize {
                    dance: finale,
                    size: 3
                }
            ]
        );
    }

    #[test]
    fn reports_duplicate_dancer() {
        let (dancers, dances, mut result) = fixture();

        let finale: u32 = dances[1].id();
        let dancer: u32 = dancers[0].id();
        result.casting[1].dancers = vec![dancer, dancer];

        assert_eq!(
            verify(&result, &dancers, &dances),
            vec![Violation::DuplicateDancer {
                dance: finale,
                dancer
            }]
        );
    }

    #[test]
    fn reports_duplicate_cast() {
        let (dancers, dances, mut result) = fixture();

        let finale: u32 = dances[1].id();
        let finale_cast: &[u32] = result.cast_for(finale).expect("find finale cast");

        result.casting.push(Cast::new(finale, finale_cast.to_vec()));

        assert_eq!(
            verify(&result, &dancers, &dances),
            vec![Violation::DuplicateCast { dance: finale }]
        );
    }

    #[test]
    fn reports_unknown_dances_and_dancers() {
        let (dancers, dances, mut result) = fixture();

        result.ordering.push(u32::MAX);
        result.casting[1].dancers = vec![u32::MAX];

        assert_eq!(
            verify(&result, &dancers, &dances),
            vec![
                Violation::UnknownDance(u32::MAX),
                Violation::UnknownDancer(u32::MAX)
            ]
        );
    }

    /// Encodes, solves and decodes a problem. `None` means it has no solution.
    fn solve(dancers: &[Dancer], dances: &[Dance]) -> Option<CNFResult> {
        let mut cnf: Cnf = Cnf::new();

        let casting: Vec<Vec<Var>> =
            encode_casting(&mut cnf, dances, dancers).expect("casting variables");

        let ordering: Vec<Vec<Var>> =
            encode_ordering(&mut cnf, dances).expect("ordering variables");

        match BatsatSolver.solve(&cnf).expect("solver result") {
            SolveResult::Sat(model) => Some(
                decode(&model, dancers, dances, &casting, &ordering).expect("model should decode"),
            ),
            SolveResult::Unsat => None,
            SolveResult::Unknown => panic!("solver returned Unknown"),
        }
    }

    proptest! {
        #[test]
        fn solved_results_break_no_hard_constraints(
            dancer_count in 0_usize..=12,
            bounds in prop::collection::vec((0_u32..=14, 0_u32..=14), 0..=4),
        ) {
            let dancers: Vec<Dancer> = dancers(dancer_count);

            let dances: Vec<Dance> = bounds
                .iter()
                .map(|&(min, max)| Dance::new("dance".to_owned(), 180, min, max))
                .collect();

            let solvable: bool = bounds
                .iter()
                .all(|&(min, max)| min <= max && min as usize <= dancer_count);

            match solve(&dancers, &dances) {
                Some(result) => {
                    prop_assert!(solvable, "solver accepted an impossible problem");
                    prop_assert_eq!(verify(&result, &dancers, &dances), vec![]);
                }
                None => prop_assert!(!solvable, "solver rejected a solvable problem"),
            }
        }
    }
}

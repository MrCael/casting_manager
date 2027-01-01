//! Provides functionality for decoding the results of the SAT solver into a structured `CNFResult`.
//!
//! This module interprets the variable assignments for casting and ordering, ensuring that the decoded result respects the constraints imposed during encoding.
use crate::{CNFResult, Cast, Dance, Dancer, Var};

/// This function takes the results of the SAT solver and turns them into a result object
///
/// It uses the variable ids the CNF generated to index into the returned SAT model
#[must_use]
#[allow(clippy::similar_names)]
pub fn decode(
    model: &[bool],
    dancers: &[Dancer],
    dances: &[Dance],
    casting_variables: &[Vec<Var>],
    ordering_variables: &[Vec<Var>],
) -> Option<CNFResult> {
    // Casting has one row per dance and one column per dancer.
    if casting_variables.len() != dances.len()
        || casting_variables
            .iter()
            .any(|row: &Vec<Var>| row.len() != dancers.len())
    {
        return None;
    }

    // Ordering has one row per slot and one column per dance.
    if ordering_variables.len() != dances.len()
        || ordering_variables
            .iter()
            .any(|row: &Vec<Var>| row.len() != dances.len())
    {
        return None;
    }

    // Every variable referenced by either table must have a model value.
    if casting_variables
        .iter()
        .chain(ordering_variables)
        .flatten()
        .any(|variable: &Var| model.get(variable.index() as usize).is_none())
    {
        return None;
    }

    // Each slot must contain exactly one dance. `position` alone would accept
    // a row with multiple true values, so count them before decoding.
    if ordering_variables.iter().any(|row: &Vec<Var>| {
        row.iter()
            .filter(|variable: &&Var| model[variable.index() as usize])
            .count()
            != 1
    }) {
        return None;
    }

    // Each dance must also appear in exactly one slot, so the decoded order
    // is a permutation of the input dances rather than a list with duplicates.
    for dance_index in 0..dances.len() {
        let appearances: usize = ordering_variables
            .iter()
            .filter(|row: &&Vec<Var>| model[row[dance_index].index() as usize])
            .count();

        if appearances != 1 {
            return None;
        }
    }

    // Decode model
    let casting_results: Vec<Cast> = casting_variables
        .iter()
        .enumerate()
        .map(|(i, dance): (usize, &Vec<Var>)| {
            let cast: Vec<u32> = dance
                .iter()
                .enumerate()
                .filter_map(|(j, dancer): (usize, &Var)| {
                    model[dancer.index() as usize].then_some(dancers[j].id())
                })
                .collect();

            Cast::new(dances[i].id(), cast)
        })
        .collect();

    let ordering_results: Vec<u32> = ordering_variables
        .iter()
        .map(|slot: &Vec<Var>| {
            let i: usize = slot
                .iter()
                .position(|dance: &Var| model[dance.index() as usize])?;

            Some(dances[i].id())
        })
        .collect::<Option<Vec<u32>>>()?;

    Some(CNFResult::new(casting_results, ordering_results))
}

#[cfg(test)]
#[allow(clippy::similar_names)]
mod tests {
    use super::*;
    use crate::{Cnf, Gender, new_id};

    struct Fixture {
        dancers: Vec<Dancer>,
        dances: Vec<Dance>,
        casting_variables: Vec<Vec<Var>>,
        ordering_variables: Vec<Vec<Var>>,
        model: Vec<bool>,
    }

    fn fixture() -> Fixture {
        let dancers: Vec<Dancer> = vec![
            Dancer::new(
                new_id(),
                "Abigail".to_owned(),
                "Erickson".to_owned(),
                Gender::Female,
                None,
            ),
            Dancer::new(
                new_id(),
                "Ben".to_owned(),
                "Lopez".to_owned(),
                Gender::Male,
                None,
            ),
            Dancer::new(
                new_id(),
                "Conner".to_owned(),
                "Phillips".to_owned(),
                Gender::Male,
                None,
            ),
        ];

        let dances: Vec<Dance> = vec![
            Dance::new(new_id(), "Opener".to_owned(), 180, 0, 3),
            Dance::new(new_id(), "Finale".to_owned(), 240, 0, 3),
        ];

        let mut cnf: Cnf = Cnf::new();

        let casting_variables: Vec<Vec<Var>> = (0..dances.len())
            .map(|_| {
                (0..dancers.len())
                    .map(|_| cnf.new_var().expect("casting variable"))
                    .collect()
            })
            .collect();

        let ordering_variables: Vec<Vec<Var>> = (0..dances.len())
            .map(|_| {
                (0..dances.len())
                    .map(|_| cnf.new_var().expect("ordering variable"))
                    .collect()
            })
            .collect();

        let mut model = vec![false; cnf.variable_count() as usize];

        // Dance row 0 includes dancers 0 and 2; dance row 1 includes dancer 1.
        for (dance_index, dancer_index) in [(0, 0), (0, 2), (1, 1)] {
            let variable = casting_variables[dance_index][dancer_index];
            model[variable.index() as usize] = true;
        }

        // Slot 0 is Finale, slot 1 is Opening.
        for (slot_index, dance_index) in [(0, 1), (1, 0)] {
            let variable: Var = ordering_variables[slot_index][dance_index];
            model[variable.index() as usize] = true;
        }

        Fixture {
            dancers,
            dances,
            casting_variables,
            ordering_variables,
            model,
        }
    }

    #[test]
    fn decodes_casting_and_slot_order() {
        let fixture_result: Fixture = fixture();
        let model: Vec<bool> = fixture_result.model;
        let dancers: Vec<Dancer> = fixture_result.dancers;
        let dances: Vec<Dance> = fixture_result.dances;
        let casting_variables: Vec<Vec<Var>> = fixture_result.casting_variables;
        let ordering_variables: Vec<Vec<Var>> = fixture_result.ordering_variables;

        let result: CNFResult = decode(
            &model,
            &dancers,
            &dances,
            &casting_variables,
            &ordering_variables,
        )
        .expect("valid model should decode");

        assert_eq!(
            result.cast_for(dances[0].id()).expect("find dance cast"),
            [dancers[0].id(), dancers[2].id()].as_slice()
        );

        assert_eq!(
            result.cast_for(dances[1].id()).expect("find dance cast"),
            [dancers[1].id()].as_slice()
        );

        assert_eq!(result.ordering, vec![dances[1].id(), dances[0].id()]);
    }

    #[test]
    fn rejects_variable_tables_with_wrong_dimensions() {
        let fixture_result: Fixture = fixture();
        let model: Vec<bool> = fixture_result.model;
        let dancers: Vec<Dancer> = fixture_result.dancers;
        let dances: Vec<Dance> = fixture_result.dances;
        let mut casting_variables: Vec<Vec<Var>> = fixture_result.casting_variables;
        let ordering_variables: Vec<Vec<Var>> = fixture_result.ordering_variables;

        casting_variables.pop();

        assert!(
            decode(
                &model,
                &dancers,
                &dances,
                &casting_variables,
                &ordering_variables,
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_a_model_that_does_not_cover_every_variable() {
        let fixture_result: Fixture = fixture();
        let mut model: Vec<bool> = fixture_result.model;
        let dancers: Vec<Dancer> = fixture_result.dancers;
        let dances: Vec<Dance> = fixture_result.dances;
        let casting_variables: Vec<Vec<Var>> = fixture_result.casting_variables;
        let ordering_variables: Vec<Vec<Var>> = fixture_result.ordering_variables;

        model.pop();

        assert!(
            decode(
                &model,
                &dancers,
                &dances,
                &casting_variables,
                &ordering_variables,
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_a_slot_with_multiple_dances() {
        let fixture_result: Fixture = fixture();
        let mut model: Vec<bool> = fixture_result.model;
        let dancers: Vec<Dancer> = fixture_result.dancers;
        let dances: Vec<Dance> = fixture_result.dances;
        let casting_variables: Vec<Vec<Var>> = fixture_result.casting_variables;
        let ordering_variables: Vec<Vec<Var>> = fixture_result.ordering_variables;

        let second_dance_in_first_slot: Var = ordering_variables[0][0];
        model[second_dance_in_first_slot.index() as usize] = true;

        assert!(
            decode(
                &model,
                &dancers,
                &dances,
                &casting_variables,
                &ordering_variables,
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_a_dance_assigned_to_multiple_slots() {
        let fixture_result: Fixture = fixture();
        let mut model: Vec<bool> = fixture_result.model;
        let dancers: Vec<Dancer> = fixture_result.dancers;
        let dances: Vec<Dance> = fixture_result.dances;
        let casting_variables: Vec<Vec<Var>> = fixture_result.casting_variables;
        let ordering_variables: Vec<Vec<Var>> = fixture_result.ordering_variables;

        let finale_in_first_slot = ordering_variables[0][1];
        let opening_in_first_slot = ordering_variables[0][0];
        model[finale_in_first_slot.index() as usize] = false;
        model[opening_in_first_slot.index() as usize] = true;

        assert!(
            decode(
                &model,
                &dancers,
                &dances,
                &casting_variables,
                &ordering_variables,
            )
            .is_none()
        );
    }
}

//! Defines the core types used throughout the casting manager solver, including shows, dancers, dances, casts, and problem definitions.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum Bound {
    Exact(u32),
    Range { min: u32, max: u32 },
}

/// Stores relevant show information
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Show {
    pub name: String,
    pub runtime: Bound,
    pub global_min_change_time: u32,
    pub global_dance_bound: Option<Bound>,
}

impl Show {
    #[must_use]
    #[allow(clippy::similar_names)]
    pub fn new(
        name: String,
        runtime: Bound,
        global_min_change_time: u32,
        global_dance_bound: Option<Bound>,
    ) -> Self {
        Self {
            name,
            runtime,
            global_min_change_time,
            global_dance_bound,
        }
    }
}

/// A simple male/female option
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum Gender {
    Male,
    Female,
}

/// Stores relevant dancer information
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Dancer {
    id: u32,
    pub first_name: String,
    pub last_name: String,
    pub gender: Gender,
    pub dance_bound: Option<Bound>,
}

impl Dancer {
    #[must_use]
    pub fn new(
        id: u32,
        first_name: String,
        last_name: String,
        gender: Gender,
        dance_bound: Option<Bound>,
    ) -> Self {
        Self {
            id,
            first_name,
            last_name,
            gender,
            dance_bound,
        }
    }

    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }
}

/// Stores relevant dance information
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Dance {
    id: u32,
    pub name: String,
    pub length_seconds: u32,
    pub min_cast: u32,
    pub max_cast: u32,
}

impl Dance {
    #[must_use]
    pub fn new(id: u32, name: String, length_seconds: u32, min_cast: u32, max_cast: u32) -> Self {
        Self {
            id,
            name,
            length_seconds,
            min_cast,
            max_cast,
        }
    }

    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }
}

/// Stores dance casting
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Cast {
    pub dance: u32,
    pub dancers: Vec<u32>,
}

impl Cast {
    #[must_use]
    pub fn new(dance: u32, dancers: Vec<u32>) -> Self {
        Self { dance, dancers }
    }
}

/// A decoded solution: who is cast in each dance, and the running order.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct CNFResult {
    pub casting: Vec<Cast>,
    pub ordering: Vec<u32>,
}

impl CNFResult {
    #[must_use]
    pub fn new(casting: Vec<Cast>, ordering: Vec<u32>) -> Self {
        Self { casting, ordering }
    }

    /// Returns the dancers cast in this dance, or `None` if it has no entry.
    #[must_use]
    pub fn cast_for(&self, dance: u32) -> Option<&[u32]> {
        self.casting
            .iter()
            .find(|cast: &&Cast| cast.dance == dance)
            .map(|cast: &Cast| cast.dancers.as_slice())
    }
}

/// Everything the solver needs to know about a show.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Problem {
    pub dancers: Vec<Dancer>,
    pub dances: Vec<Dance>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_for_dance_returns_correct_cast() {
        let cast: Cast = Cast::new(1, vec![2, 3, 4]);
        let cnf_result: CNFResult = CNFResult::new(vec![cast], vec![1]);
        let result: Option<&[u32]> = cnf_result.cast_for(1);

        assert_eq!(result, Some([2, 3, 4].as_slice()));
    }

    #[test]
    fn cast_for_dance_returns_none_for_missing_dance() {
        let cast: Cast = Cast::new(1, vec![2, 3, 4]);
        let cnf_result: CNFResult = CNFResult::new(vec![cast], vec![1]);
        let result: Option<&[u32]> = cnf_result.cast_for(2);

        assert_eq!(result, None);
    }
}

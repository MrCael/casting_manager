//! Defines the core types used throughout the casting manager solver, including shows, dancers, dances, casts, and problem definitions.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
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

#[cfg(test)]
impl Show {
    #[must_use]
    pub fn new_test() -> Self {
        Self {
            name: "Journey".to_owned(),
            runtime: Bound::Exact(3600),
            global_min_change_time: 240,
            global_dance_bound: Some(Bound::Range { min: 9, max: 11 }),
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
    pub fn id(&self) -> u32 {
        self.id
    }
}

#[cfg(test)]
impl Dancer {
    #[must_use]
    pub fn new_test(first_name: &str, last_name: &str, gender: Gender) -> Self {
        Self {
            id: crate::new_id(),
            first_name: first_name.to_owned(),
            last_name: last_name.to_owned(),
            gender,
            dance_bound: None,
        }
    }
}

/// Stores relevant makeup information for a casting shape
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum Makeup {
    Anyone,
    Partner,
    AllMale,
    AllFemale,
}

/// Stores relevant variant information for a casting shape
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum Variant {
    Single { alt_bound: Bound },
    Double,
    DoubleIfNeeded { alt_bound: Bound },
}

/// Stores relevant casting information
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct CastingShape {
    pub size_bound: Bound,
    pub makeup: Makeup,
    pub variant: Variant,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum Requirement {
    Required,
    Optional { priority: u32 },
}

impl Requirement {
    #[must_use]
    pub fn is_required(&self) -> bool {
        matches!(self, Requirement::Required)
    }
}

impl Requirement {
    #[must_use]
    pub fn priority(&self) -> Option<u32> {
        match self {
            Requirement::Required => None,
            Requirement::Optional { priority } => Some(*priority),
        }
    }
}

/// Stores relevant dance information
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Dance {
    id: u32,
    pub name: String,
    pub length_seconds: u32,
    pub cast_shape: CastingShape,
    pub named_roles: Vec<String>,
    pub energy: u32,
    pub style: String,
    pub late_entrances: Vec<u32>,
    pub early_exits: Vec<u32>,
    pub requirement: Requirement,
}

impl Dance {
    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }

    #[must_use]
    pub fn get_cast_bounds(&self) -> (u32, u32) {
        match self.cast_shape.size_bound {
            Bound::Exact(limit) => (limit, limit),
            Bound::Range { min, max } => (min, max),
        }
    }
}

#[cfg(test)]
impl Dance {
    /// Builds a dance for tests, filling in the fields most tests ignore.
    #[must_use]
    pub fn new_test(name: &str, length_seconds: u32, min_cast: u32, max_cast: u32) -> Self {
        Self {
            id: crate::new_id(),
            name: name.to_owned(),
            length_seconds,
            cast_shape: CastingShape {
                size_bound: Bound::Range {
                    min: min_cast,
                    max: max_cast,
                },
                makeup: Makeup::Anyone,
                variant: Variant::Single {
                    alt_bound: Bound::Exact(0),
                },
            },
            named_roles: vec![],
            energy: 3,
            style: String::new(),
            late_entrances: vec![],
            early_exits: vec![],
            requirement: Requirement::Required,
        }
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

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
#[allow(dead_code)]
pub struct BandNumber {
    id: u32,
    pub name: String,
    pub length_seconds: u32,
    pub requirement: Requirement,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
#[allow(dead_code)]
pub struct Intermission {
    id: u32,
    pub length_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
#[allow(dead_code)]
pub enum Piece {
    Dance(Dance),
    BandNumber(BandNumber),
    Intermission(Intermission),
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
    // TODO: Add the show to the problem struct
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

    #[test]
    fn test_requirement_is_required() {
        let requirement: Requirement = Requirement::Required;
        assert!(requirement.is_required());

        let optional_requirement: Requirement = Requirement::Optional { priority: 5 };
        assert!(!optional_requirement.is_required());
    }

    #[test]
    fn test_requirement_priority() {
        let requirement: Requirement = Requirement::Required;
        assert_eq!(requirement.priority(), None);

        let optional_requirement: Requirement = Requirement::Optional { priority: 5 };
        assert_eq!(optional_requirement.priority(), Some(5));
    }
}

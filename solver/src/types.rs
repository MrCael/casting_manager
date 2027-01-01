//! Defines the core types used throughout the casting manager solver, including shows, dancers, dances, casts, and problem definitions.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Stores relevant show information
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Show {
    id: u32,
    pub name: String,
    pub dances: Vec<u32>,
    pub dancers: Vec<u32>,
}

impl Show {
    #[must_use]
    #[allow(clippy::similar_names)]
    pub fn new(id: u32, name: String, dances: Vec<u32>, dancers: Vec<u32>) -> Self {
        Self {
            id,
            name,
            dances,
            dancers,
        }
    }

    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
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
}

impl Dancer {
    #[must_use]
    pub fn new(id: u32, first_name: String, last_name: String, gender: Gender) -> Self {
        Self {
            id,
            first_name,
            last_name,
            gender,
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

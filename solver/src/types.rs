use crate::new_id;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ts_rs::TS;

/// This is the type of the casting result.
///
/// The outer hash map holds dances indexed by dance id.
///
/// The inner vec holds casting assignments referenced by dancer id.
pub type Casting = HashMap<u32, Vec<u32>>;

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
    pub fn new(name: String, dances: Vec<u32>, dancers: Vec<u32>) -> Self {
        Self {
            id: new_id(),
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

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub enum Gender {
    Male,
    Female,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Dancer {
    id: u32,
    pub name: String,
    pub gender: Gender,
}

impl Dancer {
    #[must_use]
    pub fn new(name: String, gender: Gender) -> Self {
        Self {
            id: new_id(),
            name,
            gender,
        }
    }

    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }
}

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
    pub fn new(name: String, length_seconds: u32, min_cast: u32, max_cast: u32) -> Self {
        Self {
            id: new_id(),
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

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct CNFResult {
    pub casting: Casting,
    pub ordering: Vec<u32>,
}

impl CNFResult {
    #[must_use]
    pub fn new(casting: Casting, ordering: Vec<u32>) -> Self {
        Self { casting, ordering }
    }
}

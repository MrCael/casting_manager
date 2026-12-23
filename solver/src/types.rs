use crate::new_id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Show {
    id: u64,
    pub name: String,
    pub dances: Vec<u64>,
    pub dancers: Vec<u64>,
}

impl Show {
    #[must_use]
    #[allow(clippy::similar_names)]
    pub fn new(name: String, dances: Vec<u64>, dancers: Vec<u64>) -> Self {
        Self {
            id: new_id(),
            name,
            dances,
            dancers,
        }
    }

    #[must_use]
    pub fn id(&self) -> u64 {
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
    id: u64,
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
    pub fn id(&self) -> u64 {
        self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../shared/src/generated/")]
pub struct Dance {
    id: u64,
    pub name: String,
    pub length: u64,
    pub min_cast: u64,
    pub max_cast: u64,
}

impl Dance {
    #[must_use]
    pub fn new(name: String, length: u64, min_cast: u64, max_cast: u64) -> Self {
        Self {
            id: new_id(),
            name,
            length,
            min_cast,
            max_cast,
        }
    }

    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }
}

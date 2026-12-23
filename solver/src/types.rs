use crate::new_id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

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
    pub length: u32,
}

impl Dance {
    #[must_use]
    pub fn new(name: String, length: u32) -> Self {
        Self {
            id: new_id(),
            name,
            length,
        }
    }

    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }
}

use std::path::PathBuf;
use rocket::serde::{Deserialize, Serialize};

// Struttura per la mappa dei mapping
#[derive(Clone,Debug, Serialize, Deserialize)]
pub struct MappingNode {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub children: Vec<MappingNode>,
}

#[derive(Clone,Debug, Serialize, Deserialize)]
pub struct MappingsNodeConfig {
    pub name: String,
    pub display_type: String,
    pub background_file: Option<String>,
    pub entities: Option<Vec<MappedEntity>>,
}

#[derive(Clone,Debug, Serialize, Deserialize)]
pub struct MappedEntity {
    pub entity_id: String,
    pub widget: String,
    pub position: Option<MappedEntityPosition>,
}

#[derive(Clone,Debug, Serialize, Deserialize)]
pub struct MappedEntityPosition {
    pub x: u16,
    pub y: u16,
}
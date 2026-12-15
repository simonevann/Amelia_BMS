use rocket::serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]

pub(crate) struct Login {
    pub id: i64,
    pub(crate) timestamp_ms: i64,
    pub(crate) user: String,
}
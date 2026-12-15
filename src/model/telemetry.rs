use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Telemetry {
    pub id: i64,
    pub timestamp_ms: i64,
    pub topic: String,
    pub payload: String,
}
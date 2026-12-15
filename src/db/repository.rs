use anyhow::Result;
use rusqlite::{params, Connection};
use crate::model::alarm_event::AlarmEvent;
use crate::model::login::Login;
use crate::model::project::{Alarm, User};
use crate::model::telemetry::Telemetry;
use crate::model::token::Token;

// Definisce le operazioni disponibili, indipendentemente dal database.
pub trait TelemetryRepository {
    fn save(
        &self,
        topic: &str,
        payload: &str,
    ) -> Result<()>;

    fn find_latest_telemetry(
        &self,
        limit: usize,
    ) -> Result<Vec<Telemetry>>;
    fn init(&self) -> Result<()>;
    // Find the latest telemetry for a specific topic
    fn find_latest_telemetry_by_topic(&self, topic: &str, limit: usize) -> Result<Vec<Telemetry>>;
}

pub trait LoginRepository {
    fn save(&self, user: &str) -> Result<()>;
    fn find_latest_login(&self, limit: usize) -> Result<Vec<Login>>;
    fn init(&self) -> Result<()>;
}

pub trait TokenRepository {
    fn save(&self, token: &str, user: &str) -> Result<()>;
    fn find_token(&self, token: &str) -> Result<Option<String>>;
    fn init(&self) -> Result<()>;
    fn get_all_tokens(&self) -> Result<Vec<Token>>;
}

pub trait AlarmRepository {
    fn save(&self, alarm: Option<Alarm>) -> Result<()>;
    fn acknowledge_alarm(&self, id: i64,) -> Result<()>;
    fn find_latest_alarms(&self, limit: usize) -> Result<Vec<AlarmEvent>>;
    fn init(&self) -> Result<()>;
}
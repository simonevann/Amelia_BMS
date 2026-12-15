use anyhow::Result;
use rusqlite::{params, types::Type, Connection};
use chrono::{DateTime, NaiveDateTime};

use crate::db::repository::{AlarmRepository, LoginRepository, TelemetryRepository, TokenRepository};
use crate::model::alarm_event::AlarmEvent;
use crate::model::login::Login;
use crate::model::telemetry::Telemetry;
use crate::model::token::Token;
use crate::model::project::Alarm;

pub struct SqliteRepository {
    db_path: String,
}

impl SqliteRepository {
    pub fn new(path: &str) -> Self {
        Self {
            db_path: path.to_string(),
        }
    }

    pub fn init_db(&self) -> Result<()> {
        LoginRepository::init(self)?;
        TelemetryRepository::init(self)?;
        TokenRepository::init(self)?;
        AlarmRepository::init(self)?;
        Ok(())
    }
}

impl AlarmRepository for SqliteRepository {
    fn save(&self, alarm: Option<Alarm>) -> Result<()> {
        let now = chrono::Local::now();
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "INSERT INTO alarms (topic, level, operator, value, msg, datetime)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                alarm.clone().unwrap().topic,
                alarm.clone().unwrap().level,
                alarm.clone().unwrap().operator,
                alarm.clone().unwrap().value,
                alarm.clone().unwrap().msg,
                now.format("%Y-%m-%dT%H:%M:%S").to_string(),
            ],
        )?;
        Ok(())
    }

    fn acknowledge_alarm(&self, id: i64,) -> Result<()> {
        let now = chrono::Local::now();
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "UPDATE alarms
             SET acknowledged = ?1
             WHERE id = ?2",
            params![
                now.format("%Y-%m-%dT%H:%M:%S").to_string(),
                id,
            ],
        )?;
        Ok(())
    }

    fn find_latest_alarms(&self, limit: usize) -> Result<Vec<AlarmEvent>> {
        let mut list: Vec<AlarmEvent> = Vec::new();
        let conn = Connection::open(&self.db_path)?;
        let mut stmt = conn.prepare(
            "SELECT * FROM alarms
                WHERE acknowledged IS NULL
             ORDER BY datetime DESC, id DESC
             LIMIT ?1",
        )?;
        //Per ogni riga dello statement, aggiungi un oggetto AlarmEvent alla list
        let rows = stmt.query_map(params![limit as i64], |row| {
            let parse_datetime = |idx| -> rusqlite::Result<toml::value::Datetime> {
                let value: String = row.get(idx)?;
                value.parse().map_err(|err| {
                    rusqlite::Error::FromSqlConversionFailure(idx, Type::Text, Box::new(err))
                })
            };

            let parse_optional_datetime = |idx| -> rusqlite::Result<Option<toml::value::Datetime>> {
                let value: Option<String> = row.get(idx)?;
                value
                    .map(|value| {
                        value.parse().map_err(|err| {
                            rusqlite::Error::FromSqlConversionFailure(idx, Type::Text, Box::new(err))
                        })
                    })
                    .transpose()
            };

            Ok(AlarmEvent {
                id: row.get(0)?,
                topic: row.get(1)?,
                level: row.get(2)?,
                operator: row.get(3)?,
                value: row.get(4)?,
                msg: row.get(5)?,
                datetime: parse_datetime(6)?,
                acknowledged: parse_optional_datetime(7)?,
                aknowledge_by: row.get(8)?,
                deleted: parse_optional_datetime(9)?,
            })
        })?;
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    fn init(&self) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS alarms (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                topic TEXT NOT NULL,
                level INTEGER NOT NULL,
                operator TEXT NOT NULL,
                value TEXT NOT NULL,
                msg TEXT NOT NULL,
                datetime DATETIME NOT NULL,
                acknowledged DATETIME,
                aknowledge_by TEXT,
                deleted DATETIME
            )",
            []
        )?;
        Ok(())
    }
}

impl TokenRepository for SqliteRepository {
    fn init(&self) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS token (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                token TEXT NOT NULL,
                user TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    fn save(&self, token: &str, user: &str) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "INSERT INTO token (token, user) VALUES (?1, ?2)",
            params![token, user],
        )?;
        Ok(())
    }

    fn find_token(&self, token: &str) -> Result<Option<String>> {
        let conn = Connection::open(&self.db_path)?;
        let mut stmt = conn.prepare("SELECT user FROM token WHERE token = ?1")?;
        let row = stmt.query_row(params![token], |row| row.get(0))?;
        Ok(Some(row))
    }

    fn get_all_tokens(&self) -> Result<Vec<Token>> {
        let conn = Connection::open(&self.db_path)?;
        let mut stmt = conn.prepare("SELECT * FROM token")?;
        let rows = stmt.query_map(params![], |row| {
            Ok(Token {
                id: row.get(0)?,
                token: row.get(1)?,
                user: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}

impl LoginRepository for SqliteRepository {
    fn init(&self) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS login (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp_ms INTEGER NOT NULL,
                user TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }
    fn save(&self, user: &str) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        let timestamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis() as i64;
        conn.execute(
            "INSERT INTO login
             (timestamp_ms, user)
             VALUES (?1, ?2)",
            params![timestamp_ms, user],
        )?;

        Ok(())
    }

    fn find_latest_login(&self, limit: usize) -> Result<Vec<Login>> {
        let conn = Connection::open(&self.db_path)?;

        let mut stmt = conn.prepare(
            "SELECT id, timestamp_ms, user
             FROM login
             ORDER BY timestamp_ms DESC, id DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(Login {
                id: row.get(0)?,
                timestamp_ms: row.get(1)?,
                user: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}

impl TelemetryRepository for SqliteRepository {

    fn init(&self) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS telemetry (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp_ms INTEGER NOT NULL,
                topic TEXT NOT NULL,
                payload TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }
    fn save(&self, topic: &str, payload: &str) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;

        let timestamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis() as i64;

        conn.execute(
            "INSERT INTO telemetry
             (timestamp_ms, topic, payload)
             VALUES (?1, ?2, ?3)",
            params![timestamp_ms, topic, payload],
        )?;

        Ok(())
    }

    fn find_latest_telemetry(&self, limit: usize) -> Result<Vec<Telemetry>> {
        let conn = Connection::open(&self.db_path)?;

        let mut stmt = conn.prepare(
            "SELECT id, timestamp_ms, topic, payload
             FROM telemetry
             ORDER BY timestamp_ms DESC, id DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(Telemetry {
                id: row.get(0)?,
                timestamp_ms: row.get(1)?,
                topic: row.get(2)?,
                payload: row.get(3)?,
            })
        })?;

        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    // Find the latest telemetry for a specific topic
    fn find_latest_telemetry_by_topic(&self, topic: &str, limit: usize) -> Result<Vec<Telemetry>> {
        let conn = Connection::open(&self.db_path)?;

        let mut stmt = conn.prepare(
            "SELECT id, timestamp_ms, topic, payload
             FROM telemetry
             WHERE topic = ?1
             ORDER BY timestamp_ms DESC, id DESC
             LIMIT ?2",
        )?;

        let rows = stmt.query_map(params![topic, limit as i64], |row| {
            Ok(Telemetry {
                id: row.get(0)?,
                timestamp_ms: row.get(1)?,
                topic: row.get(2)?,
                payload: row.get(3)?,
            })
        })?;

        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}
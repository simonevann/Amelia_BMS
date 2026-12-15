use rocket::serde::json::Json;
use crate::db::repository::AlarmRepository;
use crate::db::sqlite::SqliteRepository;
use crate::model::alarm_event::AlarmEvent;
use crate::model::telemetry::Telemetry;

pub struct AlarmController;

impl AlarmController {
    pub async fn get_all() -> Result<Json<Vec<AlarmEvent>>, (rocket::http::Status, String)>{
        let repo = SqliteRepository::new("telemetry.db");
        match repo.find_latest_alarms(100) {
            Ok(alarms) => Ok(Json(alarms)),
            Err(err) => Err((rocket::http::Status::InternalServerError, err.to_string())),
        }
    }

    pub async fn acknowledge_alarm(id: i64) -> Result<(), (rocket::http::Status, String)> {
        let repo = SqliteRepository::new("telemetry.db");
        match repo.acknowledge_alarm(id) {
            Ok(_) => {
                Ok(()
                )
            },
            Err(err) => Err((rocket::http::Status::InternalServerError, err.to_string())),
        }
    }
}
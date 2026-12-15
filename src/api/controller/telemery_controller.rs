use rocket::serde::json::Json;
use rocket::tokio::task;

use crate::db::repository::TelemetryRepository;
use crate::db::sqlite::SqliteRepository;
use crate::model::telemetry::Telemetry;

pub struct TelemetryController;

impl TelemetryController {
    pub async fn get_all() -> Result<Json<Vec<Telemetry>>, (rocket::http::Status, String)> {
        task::spawn_blocking(|| {
            let repo = SqliteRepository::new("telemetry.db");

            repo.find_latest_telemetry(100)
                .map(Json)
                .map_err(|err| {
                    (
                        rocket::http::Status::InternalServerError,
                        err.to_string(),
                    )
                })
        })
            .await
            .map_err(|err| {
                (
                    rocket::http::Status::InternalServerError,
                    err.to_string(),
                )
            })?
    }
}

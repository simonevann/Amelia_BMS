use std::mem::take;
use std::sync::{Arc, Mutex};
use rocket::http::Status;
use rocket::response::status;
use rocket::response::status::Custom;
use rocket::serde::json::Json;
use rocket::State;
use rocket::tokio::task;
use crate::api::route::Credentials;
use crate::db::repository::{LoginRepository, TelemetryRepository, TokenRepository};
use crate::db::sqlite::SqliteRepository;
use crate::dto::api_response::ApiResponse;
use crate::dto::token_data::TokenData;
use crate::model::login::Login;
use crate::model::token::Token;
use crate::model::project::Project;
use crate::util::auth::Auth;
use crate::util::Util;

pub struct LoginController;

impl LoginController {
    pub(crate) async fn get_all_token() -> Result<Json<Vec<Token>>, (rocket::http::Status, String)> {
        task::spawn_blocking(|| {
            let repo = SqliteRepository::new("telemetry.db");
            TokenRepository::get_all_tokens(&repo)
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

    pub fn authentication(credentials: Credentials, project: &State<Arc<Mutex<Project>>>,) -> Custom<Json<ApiResponse<TokenData>>> {
        let (users, config) = match project.lock() {
            Ok(project) => (
                project.users.clone(),
                project.project_config.clone(),
            ),
            Err(_) => {
                Util::log("ERROR".to_string(), "Unable to lock Project".to_string());
                return status::Custom(
                    Status::InternalServerError,
                    Json(ApiResponse::error(
                        "Internal server error :)"
                    )),
                );
            }
        };

        match Auth::login(&credentials.username, &credentials.password, users) {
            Ok(true) => {
                let token = Auth::release_token(config, credentials.username.clone());
                Util::log("INFO".to_string(), format!("Login successful: {}", credentials.username), );
                //Salva in database
                let repo = SqliteRepository::new("telemetry.db");
                LoginRepository::save(&repo, &credentials.username).unwrap_or_else(|err| {
                    log::error!("Failed to save login: {}", err);
                });
                TokenRepository::save(&repo, &token, &credentials.username).unwrap_or_else(|err| {
                    log::error!("Failed to save token: {}", err);
                });

                status::Custom(
                    Status::Ok,
                    Json(ApiResponse::success(
                        "Authentication successful",
                        TokenData {
                            token,
                            token_type: "Bearer".to_string(),
                        },
                    )),
                )
            }

            Ok(false) => status::Custom(
                Status::Unauthorized,
                Json(ApiResponse::error(
                    "Invalid username or password"
                )),
            ),

            Err(e) => {
                Util::log("ERROR".to_string(), format!("Authentication error: {}", e));
                status::Custom(
                    Status::InternalServerError,
                    Json(ApiResponse::error(
                        "Internal server error"
                    )),
                )
            }
        }
    }

    pub async fn get_all_login() ->  Result<Json<Vec<Login>>, (rocket::http::Status, String)>  {
        task::spawn_blocking(|| {
            let repo = SqliteRepository::new("telemetry.db");

            repo.find_latest_login(100)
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
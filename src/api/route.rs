use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::Sender;
use std::time::Duration;
use fjall::Keyspace;
use rocket::{get, Request, State};
use rocket::request::Outcome;
use rocket::figment::providers::Env;
use rocket::futures::SinkExt;
use rocket::http::Status;
use rocket::request::FromRequest;
use rocket::response::status;
use rocket::routes;
use rocket::serde::json::Json;
use rocket_ws::{Message, WebSocket};
use rusqlite::fallible_iterator::FallibleIterator;
use rusqlite::Name;
use serde::Deserialize;
use serde_json::Value;
use crate::api::controller::telemery_controller::*;
use crate::dto::mqtt_msg::MqttMsg;
use crate::model::project::{DomainEntities, Project};
use crate::model::mapping_node::{MappingNode, MappingsNodeConfig};
use crate::model::telemetry::Telemetry;
use crate::model::login::Login;
use crate::model::entity::Entity;
use crate::api::controller::login_controller::LoginController;
use crate::db::repository::{AlarmRepository, TokenRepository};
use crate::db::sqlite::SqliteRepository;
use crate::util::auth::Auth;
use crate::util::Util;
use crate::validate::validate_mqtt::MqttValidator;
use crate::dto::api_response::ApiResponse;
use crate::dto::token_data::TokenData;
use crate::model::token::Token;
use crate::{SharedBus, SharedProject};
use crate::db::cache::Cache;
use crate::model::alarm_event::AlarmEvent;
use crate::api::controller::alarm_controller::AlarmController;
pub(crate) struct ApiRoute;

/// Tipo personalizzato usato come gate
struct ApiKey(String);

// Struttura per deserializzare il body della richiesta POST
#[derive(Deserialize)]
struct ApiBodyRecived {
    value: String,
}

#[derive(Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl ApiRoute {
    pub fn routes() -> Vec<rocket::Route> {
        // Inserisci le route qui sotto, poi crea la funzione con ad es. #[get("...")]
        // indicando l'azione da eseguire per quella route.
        routes![
            index,
            authentication,
            get_latest_login,
            api_get_all_entities,
            api_get_topic,
            api_post_topic,
            api_get_entity,
            api_get_project_informations,
            api_get_mappings, //
            api_get_mapping_node, //
            get_latest_token,
            api_get_alarm_list,
            api_acknowledge_alarm,
            api_get_ws_alarm
        ]
    }
}

/// Implementazione della request guard
#[rocket::async_trait]
impl<'r> FromRequest<'r> for ApiKey {
    type Error = ();
    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let repo = SqliteRepository::new("telemetry.db");
        
        match TokenRepository::find_token(&repo, req.headers().get_one("api-key").unwrap()) {
            Ok(Some(_)) => Outcome::Success(ApiKey("valid".to_string())),
            Ok(None) => Outcome::Error((Status::Unauthorized, ())),
            Err(_) => Outcome::Error((Status::Unauthorized, ())),
        }
    }
}

#[get("/ws/alarms")]
fn api_get_ws_alarm(ws: WebSocket, bus: &State<SharedBus>) -> rocket_ws::Channel<'static> {
    let mut bus_rx = bus.lock().unwrap().add_rx();

    ws.channel(move |mut stream| {
        Box::pin(async move {
            let (tx, mut rx) = rocket::tokio::sync::mpsc::channel::<String>(100);

            std::thread::spawn(move || {
                while let Ok(alarm_thread) = bus_rx.recv() {
                    match serde_json::to_string(&alarm_thread) {
                        Ok(json) => {
                            println!("ws: {}", json);
                            if tx.blocking_send(json).is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            eprintln!("Errore serializzazione alarm: {e}");
                        }
                    }
                }
            });

            while let Some(msg) = rx.recv().await {
                stream.send(Message::Text(msg)).await?;
            }

            Ok(())
        })
    })
}

#[get("/")]
pub fn index(_apikey: ApiKey) -> &'static str {
    "Hello, world!"
}

// route /authentication get the user and password from the request headers and check if the user is valid
#[post("/authentication")]
pub fn authentication( credentials: Credentials, project: &State<Arc<Mutex<Project>>>, ) -> status::Custom<Json<ApiResponse<TokenData>>> {
    LoginController::authentication(credentials, project)
}

#[get("/alarm/list")]
async fn api_get_alarm_list(project: &State<SharedProject>, _apikey: ApiKey) -> Json<Vec<AlarmEvent>> {
    AlarmController::get_all().await.unwrap_or_else(|err| {
        Util::log("ERROR".to_string(), format!("Failed to get latest alarm: {}", err.1));
        Json(vec![])
    })
}

#[put("/alarm/acknowledge/<id>")]
async fn api_acknowledge_alarm(id: i64, _api_key: ApiKey) -> Json<String> {
    let repo = SqliteRepository::new("telemetry.db");
    match repo.acknowledge_alarm(id) {
        Ok(_) => {
            Json(format!("Alarm with id {} acknowledged", id))
        },
        Err(err) => {
            Util::log("ERROR".to_string(), format!("Failed to acknowledge alarm: {}", err));
            Json(format!("Failed to acknowledge alarm with id {}: {}", id, err))
        }
    }
}

#[get("/entities")]
fn api_get_all_entities(project: &State<SharedProject>, _apikey: ApiKey) -> Json<Vec<DomainEntities>> {
    let project = project.lock().unwrap();
    Json(project.domain_entities.clone())
}

#[get("/mapping/node/<path..>")]
fn api_get_mapping_node(path: PathBuf, _apikey: ApiKey, db_keyspace: &State<Keyspace>, project: &State<SharedProject>) -> Json<MappingsNodeConfig> {
    //let config_path = PathBuf::new().join("./").join(&path).join("config.toml");
    let config_path = PathBuf::new().join("/").join(&path).join("config.toml");
    let config_content = fs::read_to_string(config_path).unwrap();
    let config: MappingsNodeConfig = toml::from_str(&config_content).unwrap();

    Json(config)
}

#[get("/entities/entity/<id>")]
fn api_get_entity(id: &str, project: &State<SharedProject>, _apikey: ApiKey,db_keyspace: &State<Keyspace>) -> Option<Json<Entity>> {
    let entity_id = id.parse::<u16>().ok()?;
    let project = project.lock().unwrap().clone();

    let found_entity = project.domain_entities.iter()
        .find_map(|domain| {
            domain.entity.iter()
                .find(|entity| entity.id == entity_id)
                .cloned()
        })?;

    let mut entity_with_values = found_entity;
    populate_subtopic_values(&mut entity_with_values, db_keyspace);

    Some(Json(entity_with_values))
}

fn populate_subtopic_values(entity: &mut Entity, db_keyspace: &State<Keyspace>) {
    if let Some(sub_topics) = &mut entity.sub_topic {

        let db_keyspace = db_keyspace.inner();

        for sub_topic in sub_topics.iter_mut() {

            let value = Cache::get_kv(&sub_topic.topic, db_keyspace.clone()).unwrap();
            sub_topic.value = value.iter().map(|b| String::from_utf8_lossy(b).to_string()).collect();

            // If the sub_topic has a mapping_field, we can apply some transformation to the value here
            sub_topic.value = apply_mapping(&sub_topic.value, sub_topic.mapping_field.as_deref().unwrap_or(""));
        }

    }
}

fn apply_mapping(value: &str, path_pointer: &str) -> String {
    // Parse the JSON string and navigate to the specified path pointer
    serde_json::from_str::<Value>(value)
        .ok()
        .and_then(|json| json.pointer(path_pointer).cloned())
        .map(|v| match v {
            Value::String(s) => s,
            other => other.to_string(),
        })
        .unwrap_or_else(|| value.to_owned())
}

#[get("/topics/topic/<path..>")]
fn api_get_topic(path: PathBuf, _apikey: ApiKey, db_keyspace: &State<Keyspace>) -> Json<Vec<String>> {
    let topic = MqttValidator::trasform_path_to_topic(path);
    let topic = MqttValidator::normalize_topic(topic);
    let db_keyspace = db_keyspace.inner().clone();
    let result = Cache::get_kv(&*topic, db_keyspace);
    Json(result.unwrap().iter().map(|b| String::from_utf8_lossy(b).to_string()).collect())
}

#[get("/mapping")]
fn api_get_mappings(_apikey: ApiKey, project: &State<SharedProject>) -> Json<MappingNode> {

    //get structure from project
    let project = project.lock().unwrap();
    let mappings = project.mapping_node.clone();

    let json = serde_json::to_string(&mappings).unwrap();

    Json(mappings)
}

#[post("/topics/topic/<path..>", data = "<req>")]
async fn api_post_topic(req: Json<ApiBodyRecived>, path: PathBuf, _apikey: ApiKey, db_keyspace: &State<Keyspace>, publisher_tx: &State<Sender<MqttMsg>>) -> Json<Vec<String>> {

    let topic = MqttValidator::normalize_topic(MqttValidator::trasform_path_to_topic(path));
    Util::log("DEBUG".to_string(), format!("Post topic: {} - {}", topic, req.value));

    //Invia messaggio al broker MQTT
    let mqtt_msg = MqttMsg {
        topic: topic.clone(),
        msg: req.value.clone()
    };
    publisher_tx.send(mqtt_msg).unwrap();

    //Salva in database kv
    let db_keyspace = db_keyspace.inner().clone();
    Cache::insert_kv(&topic, &req.value.clone(), db_keyspace).unwrap();

    Json(vec![req.into_inner().value])
}

#[get("/project")]
fn api_get_project_informations(project: &State<SharedProject>, _apikey: ApiKey) -> Json<Project> {
    let project = project.lock().unwrap();
    Json(project.clone())
}

#[get("/telemetry")]
pub async fn get_telemetry(_api: ApiKey) -> Json<Vec<Telemetry>> {
    TelemetryController::get_all().await.unwrap_or_else(|err| {
        Util::log("ERROR".to_string(), format!("Failed to get telemetry: {}", err.1));
        Json(vec![])
    })
}

#[get("/latest_login")]
pub async fn get_latest_login(_api: ApiKey) -> Json<Vec<Login>> {
    LoginController::get_all_login().await.unwrap_or_else(|err| {
        Util::log("ERROR".to_string(), format!("Failed to get latest login: {}", err.1));
        Json(vec![])
    })
}

#[get("/latest_token")]
pub async fn get_latest_token(_api: ApiKey) -> Json<Vec<Token>> {
    LoginController::get_all_token().await.unwrap_or_else(|err| {
        Util::log("ERROR".to_string(), format!("Failed to get latest token: {}", err.1));
        Json(vec![])
    })
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for Credentials {
    type Error = ();

    async fn from_request(
        req: &'r Request<'_>,
    ) -> Outcome<Self, Self::Error> {
        let username = req.headers().get_one("username");
        let password = req.headers().get_one("password");

        match (username, password) {
            (Some(username), Some(password)) => {
                Outcome::Success(Credentials {
                    username: username.to_string(),
                    password: password.to_string(),
                })
            }

            _ => Outcome::Error((Status::BadRequest, ())),
        }
    }
}
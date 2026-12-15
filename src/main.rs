#[macro_use] extern crate rocket;

use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::sync::mpsc::{Receiver, Sender};
use rocket::figment::providers::Env;
use rocket::futures::SinkExt;
use rocket::request::{FromRequest, Outcome};
use rocket::serde::Deserialize;
use crate::api::webserver::WebServer;
use crate::db::repository::{LoginRepository, TelemetryRepository};
use crate::db::sqlite::SqliteRepository;
use crate::dto::mqtt_msg::MqttMsg;
use crate::model::project::Project;
use crate::mqtt::mqtt_connection::MqttConnection;
use bus::Bus;
use fjall::{Database, KeyspaceCreateOptions};
use crate::model::alarm_event::AlarmEvent;

mod model;
mod bootstrap;
mod util;
mod validate;
mod api;
mod mqtt;
mod db;
mod dto;

type SharedProject = Arc<Mutex<Project>>;
type SharedBus = Arc<Mutex<Bus<AlarmEvent>>>;

use crate::mqtt::mqtt_connector::Connector;
use crate::util::Util;

#[launch]
fn rocket() -> _ {

    //Bootstrap del progetto
    let (server, project) = bootstrap::Bootstrap::init();
    Util::init_logger(project.project_config.log_path.clone());

    // inizializzare database per serie temporali come influxdb
    SqliteRepository::new("telemetry.db").init_db().unwrap();
    let cache = Database::builder(Path::new(&project.project_config.db_kv_folder)).open().unwrap();
    let keyspace_cache = cache.keyspace(&*Env::var("MQTT_DB_KV_KEYSPACE").unwrap(), || KeyspaceCreateOptions::default()).unwrap();


    //Inizializzazione del client MQTT
    let mqtt_client_connector = Connector::new(
        project.broker_config.clone(),
        server.base_config.base_files.clone(),
        project.project_config.clone(),
    );

    // Canale per la comunicazione tra il thread del server Rocket e il thread del client MQTT per l'invio dei messaggi MQTT
    let (publisher_tx, publisher_rx): (Sender<MqttMsg>, Receiver<MqttMsg>) = mpsc::channel();

    //Inizializzazione del progetto condiviso tra il web server e il client MQTT
    let shared_project: SharedProject = Arc::new(Mutex::new(project));

    //Inizializzazione del bus per la comunicazione degli allarmi tra il web server e il client MQTT
    let shared_bus: SharedBus = Arc::new(Mutex::new(Bus::new(1024)));

    //Inizializzazione client MQTT con i topic da leggere e scrivere
    MqttConnection::init( shared_project.clone(), server, publisher_rx, keyspace_cache.clone(), shared_bus.clone());

    //Inizializzazione del web server per le API
    WebServer::init(shared_project.clone(), publisher_tx, keyspace_cache.clone(), shared_bus)
}

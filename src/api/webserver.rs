use std::sync::mpsc::Sender;
use fjall::Keyspace;
use rocket::{Build, Config, Rocket};
use rocket::figment::providers::Env;
use rocket::fs::FileServer;
use crate::api::route::ApiRoute;
use crate::dto::mqtt_msg::MqttMsg;
use crate::{SharedBus, SharedProject};

pub(crate) struct WebServer;

impl WebServer {
    pub fn init(project: SharedProject, publisher_tx: Sender<MqttMsg>, db_keyspace: Keyspace, shared_bus: SharedBus) -> Rocket<Build> {
        rocket_service(project,publisher_tx, db_keyspace,shared_bus)
    }
}

fn rocket_service(project: SharedProject,publisher_tx: Sender<MqttMsg>, db_keyspace: Keyspace, shared_bus: SharedBus) -> Rocket<Build> {
    let config = Config::figment()
        .merge(Env::prefixed("ROCKET_"))
        .merge(("port", 8000))
        .merge(("address", "127.0.0.1"));

    rocket::custom(config)
        .manage(project.clone())
        .manage(db_keyspace)
        .manage(publisher_tx)
        .manage(shared_bus)
        .mount(
            Env::var("API_MOUNT_PATH").unwrap(),
            ApiRoute::routes()
        )
}
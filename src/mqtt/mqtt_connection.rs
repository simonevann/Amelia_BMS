use std::sync::mpsc::Receiver;
use std::thread;
use fjall::Keyspace;
use rocket::figment::providers::Env;
use rumqttc::{ConnectionError, Event, Incoming, QoS};
use rusqlite::fallible_iterator::FallibleIterator;
use crate::mqtt::mqtt_connector::Connector;
use crate::{mqtt, SharedBus, SharedProject};
use crate::db::cache::Cache;
use crate::db::repository::{AlarmRepository, TelemetryRepository};
use crate::db::sqlite::SqliteRepository;
use crate::mqtt::mqtt_publisher::MqttPublisher;
use crate::mqtt::mqtt_subscriber::MqttSubscriber;
use crate::util::Util;
use crate::dto::mqtt_msg::MqttMsg;
use crate::model::alarm_event::AlarmEvent;
use crate::model::project::Project;
use crate::model::server::Server;

pub(crate) struct MqttConnection{}

impl MqttConnection{
    pub fn init(project: SharedProject, server: Server, publisher_rx: Receiver<MqttMsg>, db_keyspace: Keyspace, shared_bus: SharedBus) {
        let mut project = project.lock().unwrap();

        let sub_mqtt_client_connector = Connector::new(
            project.broker_config.clone(),
            server.base_config.base_files.clone(),
            project.project_config.clone(),
        );

        project.broker_config.client_name = (Env::var("MQTT_CLIENT_NAME_PREFIX_PUB").unwrap() + &project.broker_config.client_name);

        let pub_mqtt_client_connector = Connector::new(
            project.broker_config.clone(),
            server.base_config.base_files.clone(),
            project.project_config.clone(),
        );

        let mqtt_client_subscriber = MqttSubscriber::new(sub_mqtt_client_connector);
        let mqtt_client_publisher = MqttPublisher::new(pub_mqtt_client_connector);

        Util::log("DEBUG".to_string(), "MQTT connection initialized".to_string());

        //Thread che gestisce i messaggi in entrata
        Self::incoming_mqtt_message(mqtt_client_subscriber, project.topics_to_store.clone(), db_keyspace.clone(), project.clone(), shared_bus.clone());

        //Thread che gestisce i messaggi in uscita
        Self::outgoing_mqtt_message(mqtt_client_publisher, publisher_rx);
    }

    fn store_in_cache(topic: String, message: String, db_keyspace: Keyspace) {
        match Cache::insert_kv(&topic, &message, db_keyspace) {
            Ok(_) => {
                Util::log("DEBUG".to_string(), format!("MQTT message stored in cache: {}", topic));
            },
            Err(e) => {
                Util::log("ERROR".to_string(), format!("MQTT message store in cache error: {}", e));
            }
        }
    }

    fn store_alarm(topic: String, message: String, project: Project) {
        let (is_alarm, alarm) = AlarmEvent::is_alarm(MqttMsg { topic: topic.clone(), msg: message.clone() }, project.alarms_list.clone());
        if is_alarm {
            Util::log("DEBUG".to_string(), format!("Alarm triggered: {}", alarm.clone().unwrap().msg));
            let repo = SqliteRepository::new("telemetry.db");
            AlarmRepository::save(&repo, alarm.clone()).unwrap();
        }
    }

    fn store_data(topics_to_store: &Vec<String>, topic: String, message: String) -> Result<(), String> {
        if topics_to_store.contains(&topic) {
            let repo = SqliteRepository::new("telemetry.db");
            TelemetryRepository::save(&repo,&*topic, message.as_str()).unwrap();
            return Result::Ok(());
        }
        Result::Err("Topic not in topics_to_store".into())
    }
    fn incoming_mqtt_message(subscriber: MqttSubscriber, topics_to_store: Vec<String>, db_keyspace: Keyspace, project: Project, shared_bus: SharedBus) {
        thread::spawn( move || {
            match subscriber.subscribe() {
                Ok(mut connection) => {
                    Util::log("DEBUG".to_string(), "MQTT connection subscribed".to_string());

                    for event in connection.iter() {
                        match event {
                            Ok(Event::Incoming(Incoming::Publish(publish))) => {
                                let topic = publish.topic;
                                let message = String::from_utf8_lossy(&publish.payload).into_owned();

                                // TODO Validazione messaggio MQTT

                                Util::log("DEBUG".to_string(), format!("MQTT message received: {}", topic));
                                // Salva il messaggio nella cache Moka
                                Self::store_in_cache( topic.clone(), message.clone(), db_keyspace.clone());
                                // Salva il messaggio nel database se ö nella lista topics_to_store
                                match Self::store_data(&topics_to_store, topic.clone(), message.clone()) {
                                    Ok(_) => {
                                        Util::log("DEBUG".to_string(), format!("MQTT message stored in telemetry: {}", topic));
                                    },
                                    Err(e) => {}
                                }
                                let (is_alarm, alarm) = AlarmEvent::is_alarm(MqttMsg { topic: topic.clone(), msg: message.clone() }, project.alarms_list.clone());
                                if is_alarm {
                                    Util::log("DEBUG".to_string(), format!("Alarm triggered: {}", alarm.unwrap().msg));
                                    Self::store_alarm(topic, message, project.clone());
                                }
                            },
                            Ok(_) => {},
                            Err(e) => {
                                Util::log("ERROR".to_string(), format!("MQTT connection error: {}", e));
                            }
                        }
                    }

                },
                Err(e) => {
                    Util::log("ERROR".to_string(), format!("MQTT connection error: {}", e));
                }
            }
        });
    }

    pub fn outgoing_mqtt_message(mut publisher: MqttPublisher, publisher_rx: Receiver<MqttMsg>, ) {
        Util::log("DEBUG".to_string(), "MQTT connection started".to_string());

        let (mut client, mut connection) = MqttPublisher::publish(&mut publisher);

        // Thread che gestisce la connessione MQTT
        thread::spawn(move || {
            for notification in connection.iter() {
                match notification {
                    Ok(_event) => {
                        // Connessione attiva
                    }
                    Err(e) => {
                        Util::log("ERROR".to_string(),format!("MQTT connection error: {}", e));
                        //thread::sleep(Duration::from_secs(2));
                    }
                }
            }
        });

        // Thread che pubblica i messaggi
        thread::spawn(move || {
            println!("MQTT publisher channel started");

            while let Ok(mqtt_msg) = publisher_rx.recv() {
                Util::log("DEBUG".to_string(), format!("MQTT message received: {}", mqtt_msg.topic));
                  match client.publish(
                    mqtt_msg.topic,
                    QoS::AtLeastOnce,
                    false,
                    mqtt_msg.msg,
                ) {
                    Ok(_) => {
                        Util::log("DEBUG".to_string(), "MQTT message sended".to_string());
                    }

                    Err(e) => {
                        Util::log("ERROR".to_string(), format!("MQTT publish error: {}", e));
                    }
                }
            }

            println!("MQTT publisher channel closed");
        });
    }
}
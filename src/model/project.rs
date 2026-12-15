use std::fs;
use std::path::Path;
use rocket::serde::json::Json;
use rumqttc::tokio_rustls::rustls::internal::msgs::enums::AlertLevel;
use serde::{Serialize, Deserialize};
use crate::db::repository::AlarmRepository;
use crate::db::sqlite::SqliteRepository;
use crate::model::alarm_event::AlarmEvent;
use crate::model::server::Server;
use crate::model::entity::Entity;
pub(crate) use crate::model::mapping_node::MappingNode;
use crate::util::Util;

#[derive(Clone,Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub project_config: ProjectConfig,
    pub broker_config: BrokerConfig,
    pub domain_entities: Vec<DomainEntities>,
    pub mapping_node: MappingNode,
    pub users: Users,
    pub alarms_list: Option<Vec<Alarm>>, //Lista degli alarmi configurati nel progetto
    pub event_list: Option<Vec<AlarmEvent>>, //Lista degli eventi di allarme generati e il loro stato
    pub topics_to_store: Vec<String>,
}

impl Project {
    fn get_alarm_list_from_db() -> Option<Vec<AlarmEvent>> {
        let repo = SqliteRepository::new("telemetry.db");
        match repo.find_latest_alarms(100) {
            Ok(alarms) => Some(alarms),
            Err(err) => {
                Util::log("ERROR".to_string(), format!("Error loading alarm events from database: {}", err));
                None
            },
        }
    }
}

impl Project {
    pub fn new(server: Server) -> Result<Project, String> {
        let project_config = Project::load_project_config(server.get_project_config_file());
        let broker_config = Project::load_broker_config(server.get_broker_config_file());
        let domain_entities = Project::load_domain_entities(project_config.entities.clone(), server.get_config().base_files.base_project_folder.clone());
        let mapping_node = Project::load_mopping_nodes(&project_config.mapping_path.clone());
        let topics_to_store = Project::get_topics_to_store(domain_entities.clone());
        let users = Project::get_users(&server.get_config().base_files.user_config_path);
        let alarms_list = Project::load_alarm_list(domain_entities.clone());
        let event_list = Project::get_alarm_list_from_db();
        //Crea le path obbligatorie del progetto se non esistono, per evitare errori di runtime
        Self::create_path(server.get_config().base_files.base_project_folder.clone(), server.get_config().default_project.path.as_ref());

        Ok(Project {
            name: project_config.name.clone(),
            project_config,
            broker_config,
            domain_entities,
            mapping_node,
            users,
            alarms_list,
            event_list,
            topics_to_store,
        })

    }

    pub fn load_alarm_list(entities: Vec<DomainEntities>) -> Option<Vec<Alarm>> {
        let mut alarm_list: Vec<Alarm> = Vec::new();
        for domain in entities {
            for entity in domain.entity {
                if let Some(sub_topic) = entity.sub_topic {
                    for sub in sub_topic {
                        if let Some(topic_alarm) = sub.topic_alarm {
                            for alarm in topic_alarm {
                                alarm_list.push(Alarm {
                                    topic: sub.topic.clone(),
                                    entity_id: entity.id,
                                    domain:domain.domain_name.clone(),
                                    level: alarm.level,
                                    operator: alarm.operator.clone(),
                                    value: alarm.value.clone(),
                                    msg: alarm.msg.clone(),
                                });
                            }
                        }
                    }
                }
            }
        }
        if alarm_list.is_empty() {
            None
        } else {
            Some(alarm_list)
        }
    }

    // Recupera la lista degli utenti dal file users.toml
    pub fn get_users(path: &String) -> Users {
        match std::fs::read_to_string(path.clone()) {
            Ok(content) => {
                match toml::from_str(&content) {
                    Ok(users) => {
                        Util::log("INFO".to_string(), format!("Users file {} loaded", path));
                        users
                    },
                    Err(e) => {
                        Util::log("ERROR".to_string(), format!("Error parsing users file {}: {}", path, e));
                        panic!("Error parsing users file {}: {}", path, e);
                    }
                }
            },
            Err(e) => {
                Util::log("ERROR".to_string(), format!("Error loading users file {}: {}", path, e));
                panic!("Error loading users file {}: {}", path, e);
            }
        }
    }

    // Restituisci la lista dei topic da salvare nel database
    pub fn get_topics_to_store(domain_entities: Vec<DomainEntities>) -> Vec<String> {
        let mut topics: Vec<String> = Vec::new();

        for domain in domain_entities {
            for entity in &domain.entity {
                for sub_topics in &entity.sub_topic {
                    for sub_topic in sub_topics {
                        if sub_topic.store == "true" {
                            topics.push(sub_topic.topic.clone());
                            Util::log("INFO".to_string(), format!("Topic to store: {}", sub_topic.topic));
                        }
                    }
                }
                for pub_topics in &entity.pub_topic {
                    for pub_topic in pub_topics {
                        if pub_topic.store == "true" {
                            topics.push(pub_topic.topic.clone());
                        }
                    }
                }
            }
        }
        topics
    }

    //Crea le path da un array di stringhe
    pub fn create_path(base_project_path: String, path: &Vec<String>) {

        for item in path {
            //crea la path
            let path = format!("{}/{}", base_project_path, item);
            //crea la directory
            fs::create_dir_all(path.clone()).unwrap();
        }
    }

    fn load_mopping_nodes(path: &String) -> MappingNode {

        let path = Path::new(&path);
        let metadata = fs::symlink_metadata(path);
        let is_dir = metadata.is_ok() && metadata.as_ref().unwrap().is_dir();
        let mut node = MappingNode {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string()),
            path: path.to_path_buf(),
            is_dir,
            children: Vec::new(),
        };

        if is_dir {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    let child_node = Project::load_mopping_nodes(&entry.path().to_string_lossy().to_string());
                    if let child_node = child_node {
                        node.children.push(child_node);
                        Util::log("INFO".to_string(), format!("Mapping node loaded"));
                    }
                }
            }
        }

        node
    }

    pub fn load_domain_entities(folder: String, base_foder: String ) -> Vec<DomainEntities> {

        let mut domain_entities: Vec<DomainEntities> = Vec::new();
        let entity_folder = format!("{}/{}", base_foder, folder);

        //let entries = std::fs::read_dir(entity_folder).unwrap();
        match std::fs::read_dir(entity_folder) {
            Ok(entries) => {
                for entry in entries {
                    let path = entry.unwrap().path();
                    //let domain_content = std::fs::read_to_string(&path).unwrap();
                    match std::fs::read_to_string(&path) {
                        Ok(domain_content) => {
                            match toml::from_str(&domain_content) {
                                Ok(domain) => {
                                    domain_entities.push(domain);
                                    Util::log("INFO".to_string(), format!("Domain loaded"));
                                },
                                Err(e) => {
                                    Util::log("ERROR".to_string(), format!("Error parsing domain entities from file {}: {}", path.display(), e));
                                    panic!("Error parsing domain entities from file {}: {}", path.display(), e);
                                }
                            }
                        },
                        Err(e) => {
                            Util::log("ERROR".to_string(), format!("Error loading domain entities from file {}: {}", path.display(), e));
                            panic!("Error loading domain entities from file {}: {}", path.display(), e);
                        }
                    }
                }
                domain_entities
            },
            Err(e) => {
                Util::log("ERROR".to_string(), format!("Error loading domain entities from folder {}: {}", folder, e));
                panic!("Error loading domain entities from folder {}: {}", folder, e);
            }
        }

    }

    pub fn load_project_config(path: String) -> ProjectConfig {
        //get toml file from path
        match std::fs::read_to_string(path.clone()) {
            Ok(content) => {
                match toml::from_str(&content) {
                    Ok(config) => {
                        Util::log("INFO".to_string(), format!("Project config file {} loaded", path));
                        config
                    },
                    Err(e) => {
                        Util::log("ERROR".to_string(), format!("Error parsing project config file {}: {}", path, e));
                        panic!("Error parsing project config file {}: {}", path, e);
                    }
                }
            },
            Err(e) => {
                Util::log("ERROR".to_string(), format!("Error loading project config file {}: {}", path, e));
                panic!("Error loading project config file {}: {}", path, e);
            }
        }
    }

    pub fn load_broker_config(path: String) -> BrokerConfig {
        //get toml file from path
        //let broker_config_content = std::fs::read_to_string(path).unwrap();
        match std::fs::read_to_string(path.clone()) {
            Ok(content) => {
                match toml::from_str(&content) {
                    Ok(config) => {
                        Util::log("INFO".to_string(), format!("Broker config file {} loaded", path));
                        config
                    },
                    Err(e) => {
                        Util::log("ERROR".to_string(), format!("Error parsing broker config file {}: {}", path, e));
                        panic!("Error parsing broker config file {}: {}", path, e);
                    }
                }
            },
            Err(e) => {
                Util::log("ERROR".to_string(), format!("Error loading broker config file {}: {}", path, e));
                panic!("Error loading broker config file {}: {}", path, e);
            }
        }
    }
}

#[derive(Deserialize, Debug, Serialize)]
#[derive(Clone)]
pub struct Users{
    pub user: Vec<User>,
}

#[derive(Deserialize, Debug, Serialize)]
#[derive(Clone)]
pub struct User {
    pub id: u16,
    pub username: String,
    pub password: String,
    pub roles: Vec<String>,
    pub enabled: bool,
}


#[derive(Deserialize, Debug, Serialize)]
#[derive(Clone)]
pub struct ProjectConfig {
    pub name: String,
    pub subscription: String,
    pub publication: String,
    pub topic_logs: String,
    pub entities: String,
    pub api_key: String,
    pub db_kv_folder: String,
    pub mapping_path: String,
    pub cypher_algoritmus: String,
    pub log_path: String,
}

#[derive(Deserialize, Debug, Serialize)]
#[derive(Clone)]
pub struct BrokerConfig {
    pub client_name: String,
    pub address: String,
    pub port: u16,
}

#[derive(Clone)]
#[derive(Deserialize, Serialize, Debug)]
pub struct DomainEntities{
    pub domain_name: String,
    pub entity: Vec<Entity>,
}

#[derive(Deserialize, Debug, Serialize)]
#[derive(Clone)]
pub struct Alarm{
    pub topic: String,
    pub entity_id: u16,
    pub domain: String,
    pub level: u8,
    pub operator: String, // operatore di confronto
    pub value: String,
    pub msg: String,
}

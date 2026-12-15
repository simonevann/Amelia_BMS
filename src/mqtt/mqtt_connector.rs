use std::env;
use std::fs::{read_to_string, File};
use std::io::Write;
use dotenv::dotenv;
use crate::model::mqtt_broker_connection::MqttBrokerConnection;
use crate::model::project::*;
use crate::model::mqtt_broker;
use crate::model::mqtt_broker::MqttBroker;
use crate::model::mqtt_client::MqttClient;
use crate::model::server::{BaseFiles, Server};
use crate::model::topic_raw::TopicRaw;
use crate::validate::validate_csv::CsvValidator;

#[derive(Clone,Debug)]
pub struct Connector{
    pub connection: MqttBrokerConnection,
}

impl Connector {

    pub fn new(broker_config: BrokerConfig, server_config: BaseFiles, project_config: ProjectConfig) -> Connector{


        let mqtt_broker = MqttBroker::new(
            broker_config.address.clone(),
            broker_config.port.clone(),
        );
        
        let mqtt_client = MqttClient::new(
            broker_config.client_name.clone(),
        );

        let topic_folder = Connector::get_topic_folder(project_config.subscription.clone(), server_config.base_project_folder.clone());
        let publisher_folder = Connector::get_topic_folder(project_config.publication.clone(), server_config.base_project_folder.clone());
        let topic_sub = Connector::read_topics(&topic_folder);
        let topic_pub = Connector::read_topics(&publisher_folder);

        let connection = MqttBrokerConnection::new(mqtt_client, mqtt_broker, topic_sub, topic_pub);

        Connector{connection}

    }


    //Create a default topic file if it doesn't exist
    pub fn create_default_topic_file(folder_path: &str) {
        dotenv().ok();
        let file_name = env::var("DEFAULT_TOPIC_FILE_NAME").unwrap_or("default_topic.csv".to_string());
        let entries = std::fs::read_dir(&folder_path).unwrap();
        if entries.count() == 0 {
            let default_topic_file = format!("{}/{}", folder_path, file_name);
            let mut file = File::create(&default_topic_file).unwrap();
            file.write_all(env::var("DEFAULT_TOPIC").unwrap().as_ref()).unwrap();
        }
    }

    //Read the topics from the default topic file
    pub fn read_default_topic_file(folder_path: &str) -> String {
        let folder_path = folder_path.to_string();
        std::fs::create_dir_all(&folder_path).expect("Failed to create topic directory");

        Connector::create_default_topic_file(&folder_path);

        folder_path
    }

    pub fn get_topic_folder(topic_folder: String, base_folder: String) -> String {
        dotenv().ok();
        let topic_folder = format!("{}/{}", base_folder, topic_folder);
        let folder_path = Connector::read_default_topic_file(
            topic_folder.clone().as_str()
        );

        Connector::create_default_topic_file(&folder_path);

        folder_path.to_string()

    }

    //Read all the files in the topic folder and add every line of the files to the topic_sub vector
    pub fn read_topics(topic_folder: &str) -> Vec<TopicRaw> {
        let mut topic_sub: Vec<TopicRaw> = Vec::new();

        let entries = std::fs::read_dir(topic_folder).unwrap();
        for entry in entries {

            let path = entry.unwrap().path();

            //Valido il file csv
            if CsvValidator::validate(path.clone()) == false {
                println!("Invalid topic file: {}", path.display());
                log::error!("Invalid topic file: {}", path.display());
                continue;
            }

            let topic = read_to_string(&path).unwrap();

            log::info!("Topic files loaded: {}", path.display());

            for line in topic.lines() {
                if line.is_empty() {
                    continue;
                }
                topic_sub.push(
                    // TODO mmdificare l'importazione CSV prevedendo la linea
                    TopicRaw::new(
                        //Valido la linea csv
                        CsvValidator::validate_line(
                            line.to_string()
                        )
                    )
                );
            }
        }
        topic_sub
    }
}
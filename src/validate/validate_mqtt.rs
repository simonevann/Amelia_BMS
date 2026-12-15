use std::path::PathBuf;

pub struct MqttValidator;

impl MqttValidator {

    pub const MQTT_TOPIC_SEPARATOR: &str = "/";
    pub const MQTT_DOUBLE_SLASH: &str = "//";

    pub const BACKSLASH: &str = "\\";
    pub fn trasform_path_to_topic(path: PathBuf) -> String {
        String::from_utf8_lossy(path.to_str().unwrap().as_ref()).to_string().replace(MqttValidator::MQTT_DOUBLE_SLASH, MqttValidator::MQTT_TOPIC_SEPARATOR)
    }

    pub fn normalize_topic(topic: String) -> String {
        topic.replace(MqttValidator::BACKSLASH, MqttValidator::MQTT_TOPIC_SEPARATOR)
    }
}
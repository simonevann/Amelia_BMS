use crate::validate::validate_data::ValidateData;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct MqttBroker {
    pub mqtt_broker_address: String,
    pub mqtt_broker_port: u16,
}

impl MqttBroker {
    pub fn new(mqtt_broker_address: String, mqtt_broker_port: u16) -> Self {

        if ValidateData::validate_ip_address(&mqtt_broker_address).is_err() {
            log::error!("Invalid IP address: {}", mqtt_broker_address);
            panic!("Invalid IP address: {}", mqtt_broker_address);
        }

        if ValidateData::valdate_port(mqtt_broker_port).is_err() {
            log::error!("Invalid port number: {}", mqtt_broker_port);
            panic!("Invalid port number: {}", mqtt_broker_port);
        }

        MqttBroker {
            mqtt_broker_address,
            mqtt_broker_port
        }
    }
}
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_mqtt_broker_new() {
        let ip_cases = [
            ("127.0.0.1", 1882, true),
            ("192.168.1.1", 1882, true),
            ("localhost", 1882, false),
            ("127.0.0.256", 1882, false),
            ("127.0.0.1.1", 1882, false),
            ("127.0.0.1:1234", 1882, false),
            ("127.0.0.A", 1882, false),
            ("127.0.0.@", 1882, false),
            ("", 1882, false),
            ("true", 1882, false),
            ("127.0.0.1", 14, false),
            ("127.0.0.1", 1024, false),
            ("127.0.0.1", 0, false),
        ];

        for (ip, port, should_succeed) in ip_cases.iter() {
            let result = std::panic::catch_unwind(|| {
                MqttBroker::new(ip.to_string(), *port);
            });

            if *should_succeed {
                assert!(result.is_ok(), "Expected success for IP: {}, Port: {}", ip, port);
            } else {
                assert!(result.is_err(), "Expected failure for IP: {}, Port: {}", ip, port);
            }
        }
    }
}
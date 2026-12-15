// Definisce le pubblicazioni del client MQTT

use std::time::Duration;
use rocket::figment::providers::Env;
use rumqttc::{Client, MqttOptions};
use crate::mqtt::mqtt_connector::Connector;

#[derive(Clone)]
pub struct MqttPublisher {
    pub connector: Connector,
    pub mqqt_opts: MqttOptions,
}

impl MqttPublisher {
    pub fn new(connector: Connector) -> Self{
        let mut mqqt_opts = MqttOptions::new(&connector.connection.mqtt_client.name, &connector.connection.mqtt_broker.mqtt_broker_address, connector.connection.mqtt_broker.mqtt_broker_port);
        mqqt_opts.set_keep_alive(Duration::from_secs(Env::var("MQTT_OPT_KEEP_ALIVE_SECONDS").unwrap().parse::<u64>().unwrap()));
        MqttPublisher {connector, mqqt_opts}
    }

    pub fn publish(&mut self)  -> (rumqttc::Client, rumqttc::Connection) {
        let (client, connection) = Client::new(self.mqqt_opts.clone(), Env::var("MQTT_BOUNDED_CHANNEL_SIZE").unwrap().parse::<usize>().unwrap());
        (client, connection)
    }

}
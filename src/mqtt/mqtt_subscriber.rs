// Definisce le sottoscrizioni del client MQTT

use rocket::figment::providers::Env;
use rumqttc::{Client, MqttOptions, QoS, SubscribeFilter};
use crate::mqtt::mqtt_connector::Connector;

pub struct MqttSubscriber {
    pub connector: Connector,
    pub mqqt_opts: MqttOptions,
}

impl MqttSubscriber {
    pub fn new(connector: Connector) -> Self{
        let mqqt_opts = MqttOptions::new(&connector.connection.mqtt_client.name, &connector.connection.mqtt_broker.mqtt_broker_address, connector.connection.mqtt_broker.mqtt_broker_port);
        MqttSubscriber {connector, mqqt_opts}
    }

    pub fn subscribe(&self) -> Result<rumqttc::Connection, rumqttc::Error> {
        let (mut client, connection) = Client::new(self.mqqt_opts.clone(), Env::var("MQTT_BOUNDED_CHANNEL_SIZE").unwrap().parse::<usize>().unwrap());
        let mut subs = Vec::new();
        println!("MQTT server connection");
        log::info!("MQTT server connection");

        //for each topic in the topic_sub vector, subscribe to it.
        for topic in &self.connector.connection.topic_sub {
            subs.push(SubscribeFilter::new(topic.topic.clone(), QoS::AtMostOnce));
        }
        client.subscribe_many(subs).unwrap();

        Ok(connection)
    }

}
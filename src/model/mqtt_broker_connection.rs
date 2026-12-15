use crate::model::mqtt_broker::MqttBroker;
use crate::model::mqtt_client::MqttClient;
use crate::model::topic_raw::TopicRaw;

#[derive(Clone, Debug)]
pub struct MqttBrokerConnection {
    pub mqtt_client: MqttClient, //name of the device:connection
    pub mqtt_broker: MqttBroker, //ip address of the mqtt broker
    pub topic_sub: Vec<TopicRaw>,
    pub topic_pub: Vec<TopicRaw>,
}

impl MqttBrokerConnection {
    pub fn new(mqtt_client: MqttClient, mqtt_broker: MqttBroker, topic_sub: Vec<TopicRaw>, topic_pub: Vec<TopicRaw>) -> Self {
        MqttBrokerConnection{ mqtt_client, mqtt_broker, topic_sub, topic_pub }
    }

}
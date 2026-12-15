#[derive(Clone)]
#[derive(Debug)]
pub struct MqttClient {
    pub name: String,
}

impl MqttClient {
    pub fn new(name: String) -> Self {
        MqttClient { name }
    }
}
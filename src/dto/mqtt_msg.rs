use serde::Serialize;

#[derive(Clone, Debug,Serialize)]
pub struct MqttMsg {
    pub topic: String,
    pub msg: String,
}
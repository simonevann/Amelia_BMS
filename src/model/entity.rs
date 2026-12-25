use rocket::serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct Entity{
    pub id: u16,
    pub name: String,
    pub widget: String,
    pub sub_topic: Option<Vec<SubTopic>>,
    pub pub_topic: Option<Vec<SubTopic>>,
}

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct SubTopic{
    pub name: String,
    pub topic: String,
    pub mapping_field: Option<String>, // Mapping del valore da usare del JSON
    pub unit: String,
    pub value: String,
    pub store: String,
    pub topic_alarm: Option<Vec<TopicAlarm>>,
}

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct TopicAlarm{
    pub level: u8,
    pub operator: String,
    pub value: String,
    pub msg: String,
}
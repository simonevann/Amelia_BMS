// Modello deitopic provenienti dalla lista iniziale (CSV)
#[derive(Clone,Debug)]
pub struct TopicRaw {
    pub topic: String,
}

impl TopicRaw {
    pub fn new(topic_name: String) -> Self {
        TopicRaw { topic: topic_name }
    }
}
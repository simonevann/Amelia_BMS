use rocket::serde::{Deserialize, Serialize};
use rusqlite::Row;
use toml::value::Datetime;
use crate::dto::mqtt_msg::MqttMsg;
use crate::model::project::Alarm;
use crate::util::Util;

#[derive(Deserialize, Debug, Serialize)]
#[derive(Clone)]
pub(crate) struct AlarmEvent {
    pub(crate) id: i64,
    pub(crate) topic: String,
    pub(crate) level: u8,
    pub(crate) operator: String,
    pub(crate) value: String,
    pub(crate) msg: String,
    pub(crate) datetime: Datetime,
    pub(crate) acknowledged: Option<Datetime>,
    pub(crate) aknowledge_by: Option<String>,
    pub(crate) deleted: Option<Datetime>,
}

impl AlarmEvent {
    
    pub fn is_alarm(msg: MqttMsg, alarm_list: Option<Vec<Alarm>>) -> (bool, Option<Alarm>) {
        if let Some(alarms) = alarm_list {
            for alarm in alarms {
                if alarm.topic == msg.topic {
                    //check if the value of the incoming message satisfies the condition of the alarm
                    let value: f64 = msg.msg.parse().unwrap_or(0.0);
                    let alarm_value: f64 = alarm.value.parse().unwrap_or(0.0);
                    let condition_satisfied = match alarm.operator.as_str() {
                        ">" => value > alarm_value,
                        "<" => value < alarm_value,
                        ">=" => value >= alarm_value,
                        "<=" => value <= alarm_value,
                        "==" => value == alarm_value,
                        "!=" => value != alarm_value,
                        _ => false,
                    };

                    if condition_satisfied {
                        return (true, Some(alarm));
                    }
                }
            }
        }

        (false, None)

    }
}
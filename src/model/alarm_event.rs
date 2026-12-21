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

#[cfg(test)]
mod tests {
    use super::*;

    const TOPIC: &str = "building/temperature";

    // Helper functions

    fn create_msg(topic: &str, value: &str) -> MqttMsg {
        MqttMsg {
            topic: topic.to_string(),
            msg: value.to_string(),
        }
    }

    fn create_alarm(topic: &str, operator: &str, value: &str) -> Alarm {
        Alarm {
            topic: topic.to_string(),
            entity_id: 0,
            domain: "".to_string(),
            level: 0,
            operator: operator.to_string(),
            value: value.to_string(),
            msg: "".to_string(),
        }
    }

    // Comparison operators

    #[test]
    fn test_alarm_operators() {
        let cases = [
            // Operator, message value, alarm value, expected
            (">",  "30", "25", true),
            (">",  "25", "25", false),
            (">",  "20", "25", false),

            ("<",  "20", "25", true),
            ("<",  "25", "25", false),
            ("<",  "30", "25", false),

            (">=", "30", "25", true),
            (">=", "25", "25", true),
            (">=", "20", "25", false),

            ("<=", "20", "25", true),
            ("<=", "25", "25", true),
            ("<=", "30", "25", false),

            ("==", "25", "25", true),
            ("==", "30", "25", false),

            ("!=", "30", "25", true),
            ("!=", "25", "25", false),
        ];

        for (operator, value, threshold, expected) in cases {
            let msg = create_msg(TOPIC, value);
            let alarm = create_alarm(TOPIC, operator, threshold);

            let (is_alarm, event) =
                AlarmEvent::is_alarm(msg, Some(vec![alarm]));

            assert_eq!(
                is_alarm, expected,
                "Unexpected result for {} {} {}",
                value, operator, threshold
            );

            assert_eq!(event.is_some(), expected);
        }
    }

    // Topic matching

    #[test]
    fn test_different_topic() {
        let msg = create_msg(TOPIC, "30");
        let alarm = create_alarm("building/humidity", ">", "25");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![alarm]));

        assert!(!is_alarm);
        assert!(event.is_none());
    }

    // Alarm list

    #[test]
    fn test_no_alarm_list() {
        let msg = create_msg(TOPIC, "30");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, None);

        assert!(!is_alarm);
        assert!(event.is_none());
    }

    #[test]
    fn test_empty_alarm_list() {
        let msg = create_msg(TOPIC, "30");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![]));

        assert!(!is_alarm);
        assert!(event.is_none());
    }

    #[test]
    fn test_multiple_alarms() {
        let msg = create_msg(TOPIC, "30");

        let alarms = vec![
            create_alarm("building/humidity", ">", "20"),
            create_alarm(TOPIC, ">", "40"),
            create_alarm(TOPIC, ">", "25"),
        ];

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(alarms));

        assert!(is_alarm);

        let alarm = event.expect("Expected a matching alarm");

        assert_eq!(alarm.topic, TOPIC);
        assert_eq!(alarm.operator, ">");
        assert_eq!(alarm.value, "25");
    }

    #[test]
    fn test_multiple_alarms_without_match() {
        let msg = create_msg(TOPIC, "30");

        let alarms = vec![
            create_alarm(TOPIC, ">", "40"),
            create_alarm(TOPIC, "<", "20"),
        ];

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(alarms));

        assert!(!is_alarm);
        assert!(event.is_none());
    }

    #[test]
    fn test_returns_first_satisfied_alarm() {
        let msg = create_msg(TOPIC, "50");

        let alarms = vec![
            create_alarm(TOPIC, ">", "25"),
            create_alarm(TOPIC, ">", "40"),
        ];

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(alarms));

        assert!(is_alarm);

        let alarm = event.expect("Expected a matching alarm");

        assert_eq!(alarm.value, "25");
    }

    // Invalid inputs

    #[test]
    fn test_invalid_operator() {
        let msg = create_msg(TOPIC, "30");
        let alarm = create_alarm(TOPIC, "invalid", "25");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![alarm]));

        assert!(!is_alarm);
        assert!(event.is_none());
    }

    #[test]
    fn test_invalid_message_value_defaults_to_zero() {
        let msg = create_msg(TOPIC, "invalid");
        let alarm = create_alarm(TOPIC, "==", "0");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![alarm]));

        assert!(is_alarm);
        assert!(event.is_some());
    }

    #[test]
    fn test_invalid_alarm_value_defaults_to_zero() {
        let msg = create_msg(TOPIC, "30");
        let alarm = create_alarm(TOPIC, ">", "invalid");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![alarm]));

        assert!(is_alarm);
        assert!(event.is_some());
    }

    // Numeric edge cases

    #[test]
    fn test_decimal_values() {
        let msg = create_msg(TOPIC, "25.6");
        let alarm = create_alarm(TOPIC, ">", "25.5");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![alarm]));

        assert!(is_alarm);
        assert!(event.is_some());
    }

    #[test]
    fn test_negative_values() {
        let msg = create_msg(TOPIC, "-10.5");
        let alarm = create_alarm(TOPIC, "<", "-5");

        let (is_alarm, event) =
            AlarmEvent::is_alarm(msg, Some(vec![alarm]));

        assert!(is_alarm);
        assert!(event.is_some());
    }
}
pub struct ValidateData;

impl ValidateData {
    pub fn validate_ip_address(ip_address: &str) -> Result<bool, std::num::ParseIntError> {
        // TODO verifica anche URL e non solo l'IP
        if ip_address.parse::<std::net::IpAddr>().is_ok() {
            Ok(true)
        } else {
            Err("Error".parse::<u16>().err().unwrap())
        }
    }
    pub fn valdate_port(port: u16) -> Result<bool, std::num::ParseIntError> {
        //se port maggiore di 1024 restituisce OK() altrimenti Err()
        if port > 1024 {
            Ok(true)
        } else {
            Err("Error".parse::<u16>().err().unwrap())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_valivate_ip_address() {
        let ip_cases = [
            ("127.0.0.1", true),
            ("192.168.1.1", true),
            ("localhost", false),
            ("127.0.0.256", false),
            ("127.0.0.1.1", false),
            ("127.0.0.1:1234", false),
            ("127.0.0.1:65536", false),
            ("127.0.0.1:0", false),
            ("127.0.0.1:1234567890", false),
            ("127.0.0.1:12345678901234567890", false),
            ("10.1.2", false),
            ("10.1.2.3.4", false),
            ("10.1.0.A", false),
            ("10.1.0.@", false),
            ("", false),
            ("true", false)
        ];

        for (ip, expected) in ip_cases {
            let result = ValidateData::validate_ip_address(ip);
            assert_eq!(result.is_ok(), expected);
        }
    }

    #[test]
    fn test_validate_port() {
        let port_cases = [
            (1024, false),
            (1025, true),
            (65535, true),
            (8080, true),
            (1023, false),
            (80, false),
            (22, false),
            (0, false),
        ];

        for (port, expected) in port_cases {
            let result = ValidateData::valdate_port(port);
            assert_eq!(result.is_ok(), expected);
        }
    }
}
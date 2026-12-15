pub struct ValidateData;

impl ValidateData {
    pub fn validate_ip_address(ip_address: &str) -> Result<bool, std::num::ParseIntError> {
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
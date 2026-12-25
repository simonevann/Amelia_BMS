use rocket::figment::providers::Env;
use crate::model::project::{Project, Users};
use crate::model::project::ProjectConfig;
use crate::util::Util;

pub(crate) struct Auth{
}

impl Auth {
    pub fn login(username: &str, password: &str, users: Users) -> Result<bool, String> {
        // get the list of users from the toml file
        //let password = Util::hash_password(password);
        Util::log("INFO".to_string(), format!("Password hashed: {}", password));
        // check if the username exists
        if let Some(user) = users.user.iter().find(|u| u.username == username) && user.enabled{
            let is_password_valid = Util::is_password_valid(password.parse().unwrap(), user.password.clone());
            // check if the password matches
            match is_password_valid {
                Ok(valid) => {
                    if valid {
                        Util::log("INFO".to_string(), format!("User {} logged in successfully", username));
                        Ok(true)
                    } else {
                        Util::log("WARN".to_string(), format!("Invalid password for user {}", username));
                        Err("Invalid password".to_string())
                    }
                },
                Err(e) => {
                    Util::log("ERROR".to_string(), format!("Error validating password for user {}: {}", username, e));
                    Err(e)
                }
            }
        } else {
            return Err("User not found".to_string());
        }
    }

    pub(crate) fn release_token(project: ProjectConfig, username: String) -> String {
        let api = project.api_key.clone();
        let timestamp = Util::get_timestamp();
        Util::hash_token(&format!("{}{}{}", api, username, timestamp))
    }
}
pub(crate) mod auth;

use std::path::Path;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use fjall::Keyspace;
use ftail::Ftail;
use log::LevelFilter;
use rocket::figment::providers::Env;
use rocket::State;
use sha2::{Sha256, Digest};
use crate::model::entity::Entity;

pub(crate) struct Util {}

impl Util {

}

impl Util {

    pub(crate) fn get_timestamp() -> String {
        let now = chrono::Utc::now();
        now.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    pub(crate) fn init_logger(log_path: String) {
        Ftail::new()
            //.console(LevelFilter::Trace) // log to console
            .daily_file(Path::new(&log_path), LevelFilter::Warn) // log errors to daily files
            .init()
            .expect("Errore inizializzazione logger");
    }

    pub fn log(level: String, message: String){
        println!("{}: {}", level, message);
        let _level = level.to_uppercase();
        match _level.as_str() {
            "INFO" => log::info!("{}", message),
            "WARN" => log::warn!("{}", message),
            "ERROR" => log::error!("{}", message),
            "DEBUG" => log::debug!("{}", message),
            "TRACE" => log::trace!("{}", message),
            "FATAL" => log::error!("{}", message),
            _ => log::debug!("{}", message),
        }
    }

    pub fn hash_sha256(input: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        let result = hasher.finalize();
        hex::encode(result)
    }

    // Funzione per fare l'ashashing string con Argon2
    pub fn hash_argon(password: &str) -> String {
        let salt = b"randomsalt"; // TODO In un'applicazione reale, dovresti usare un sale unico per ogni password
        let argon2 = Argon2::default();
        let hash = argon2.hash_password_with_salt(password.as_bytes(), salt).unwrap().to_string();
        hash
    }

    pub(crate) fn is_password_valid(plain_password: String, hashed_password: String) -> Result<bool, String> {
        let parsed_hash = PasswordHash::new(&hashed_password).map_err(|e| format!("Errore nel parsing dell'hash della password: {}", e))?;
        let is_valid = Argon2::default()
            .verify_password(plain_password.as_ref(), &parsed_hash)
            .is_ok();
        Ok(is_valid)
    }

    pub(crate) fn hash_token(p0: &String) -> String {
        Util::hash_sha256(p0)
    }

    // Funzione per fare l'ashashing della password
    pub fn hash_password(password: &str) -> String {
        Util::hash_argon(password)
    }

    // Sostituisci \ con /
    fn normalize_slash(path: &str) -> String {
        let mut normalized_path = path.to_string();
        normalized_path = normalized_path.replace("\\", "/");
        normalized_path
    }

    fn populate_subtopic_values(entity: &mut Entity, db_keyspace: &State<Keyspace>) {
        if let Some(sub_topics) = &mut entity.sub_topic {
            for sub_topic in sub_topics.iter_mut() {
            }
        }
    }

}
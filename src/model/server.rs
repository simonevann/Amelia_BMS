use std::env;
use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use toml;

// Classe che definisce il server
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Server {
    app_name: String,
    version: String,
    env: String,
    pub(crate) base_config: BaseConfig
}


impl Server {

    // Inizializza il server, legge il file di configurazione e crea server. Se non esiste il file
    // di configurazione, restituisce un errore
    pub fn new() -> Result<Server, Box<dyn std::error::Error>> {
        dotenv().ok();

        let app_name = env::var("APP_NAME").unwrap_or_else(|_| "amelia-server".to_string());
        let version = env::var("VERSION")?;
        let env = env::var("RUST_ENV")?;
        let config_dir = env::var("CONFIG_DIR")?;
        let config_file = env::var("CONFIG_FILE")?;
        // Parse TOML config file in CONFIG_DIR and get the default project name and path
        let config_content = std::fs::read_to_string(format!("{}/{}", config_dir, config_file))?;
        let config: BaseConfig = toml::from_str(&config_content)?;

        Ok(Server {
            app_name,
            version,
            env,
            base_config: config
        })
    }

    pub fn get_app_name(&self) -> &String {
        &self.app_name
    }

    pub fn get_version(&self) -> &String {
        &self.version
    }

    pub fn get_env(&self) -> &String {
        &self.env
    }

    pub fn get_config(&self) -> &BaseConfig {
        &self.base_config
    }
    pub fn get_project_config_file(&self) -> String {
        self.base_config.base_files.project_config_file()
    }

    pub fn get_broker_config_file(&self) -> String {
        self.base_config.base_files.broker_config_file()
    }

    pub fn get_log_path(&self) -> String {
        format!("{}/{}", self.base_config.base_files.base_project_folder, self.base_config.log.path)
    }
}

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct BaseConfig {
    pub log: LogConfig,
    pub default_project: ProjectConfig,
    pub base_files: BaseFiles,
}

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct BaseFiles {
    pub base_project_folder: String,
    pub broker_config_file_path: String,
    pub broker_config_file_name: String,
    pub project_config_file_path: String,
    pub project_config_file_name: String,
    pub user_config_path: String,
}

impl BaseFiles {
    pub fn broker_config_file(&self) -> String {
        format!("{}/{}/{}", self.base_project_folder, self.broker_config_file_path, self.broker_config_file_name)
    }

    pub fn project_config_file(&self) -> String {
        format!("{}/{}/{}", self.base_project_folder, self.project_config_file_path, self.project_config_file_name)
    }

}

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct LogConfig {
    pub path: String,
    pub level: String,
}

#[derive(Deserialize, Serialize, Debug)]
#[derive(Clone)]
pub struct ProjectConfig {
    pub path: Vec<String>,
}
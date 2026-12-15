/*
 Bootstrap class for initializing the project.
 It checks if the project directories and config file exist, if not it creates them.
 It also checks if the project config file exists, if not it creates it.
 It also checks if the mqtt broker file exists, if not it creates it.
 */

use dotenv::dotenv;
use crate::model::project::Project;
use crate::model::server::Server;
use crate::util::Util;

pub (crate) struct Bootstrap;

impl Bootstrap {
    pub fn init() -> (Server, Project){
        dotenv().ok();
        Util::log("DEBUG".to_string(), "Starting server".to_string());

        let server = Bootstrap::init_server();
        let project = Bootstrap::init_project(server.clone());
        (server, project)
    }

    fn init_server() -> Server {
        match Server::new() {
            Ok(server) => {
                Util::log("DEBUG".to_string(), format!("Server initialized: {} {} Envoirment {}", server.get_app_name(), server.get_version(), server.get_env()));
                server
            }
            Err(e) => {
                Util::log("ERROR".to_string(), format!("Error initializing server: {}", e));
                panic!("Error initializing server: {}", e);
            }
        }
    }

    fn init_project(server: Server) -> Project {
        match Project::new(server) {
            Ok(project) => {
                Util::log("DEBUG".to_string(), format!("Project initialized: {}", project.name));
                project
            }
            Err(e) => {
                Util::log("ERROR".to_string(), format!("Error initializing project: {}", e));
                panic!("Error initializing project: {}", e);
            }
        }
    }


}
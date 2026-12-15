use rocket::serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Token {
    pub id: i32,
    pub token: String,
    pub user: String,
}


use serde::Serialize;

#[derive(Serialize)]
pub struct TokenData {
    pub token: String,
    pub token_type: String,
}
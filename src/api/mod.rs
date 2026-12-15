use serde::Deserialize;
mod route;
pub(crate) mod webserver;
mod controller;

/// Tipo personalizzato usato come gate
struct ApiKey(String);

// Struttura per deserializzare il body della richiesta POST
#[derive(Deserialize)]
struct ApiBodyRecived {
    value: String,
}
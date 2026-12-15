use std::path::Path;
use fjall::{Database, Keyspace, KeyspaceCreateOptions, UserValue};

pub struct Cache{}

impl Cache{
    pub fn connection_kv(path: &str) -> Database {
        Database::builder(Path::new(path))
            .open()
            .unwrap()
    }
    pub fn get_keyspace_kv (namespace: &str, db: Database) -> Result<(), fjall::Error> {
        db.keyspace( namespace , KeyspaceCreateOptions::default).map(|_| ())
    }
    pub fn get_kv(key: &str, keyspace: Keyspace) -> Result<Option<UserValue>, fjall::Error> {
        keyspace.get(key)
    }
    pub fn insert_kv(key: &String, value: &str, keyspace: Keyspace) -> Result<(), fjall::Error> {
        keyspace.insert(key, value)
    }
}
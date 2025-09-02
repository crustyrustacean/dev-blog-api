// src/lib/state.rs

// dependencies
use libsql::Database;
use opendal::Operator;
use std::sync::Arc;

// struct type to represent the application state
#[derive(Clone)]
pub struct AppState {
    pub database: Arc<Database>,
    pub storage: Operator,
}

// methods to build the configuration
impl AppState {
    // Create a new application state instance
    pub fn new(database: Arc<Database>, storage: Operator) -> Self {
        Self { database, storage }
    }
}

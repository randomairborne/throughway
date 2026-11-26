use std::sync::Arc;

use axum::{Json, Router, routing::get};
use rusqlite::OpenFlags;
use serde::Deserialize;

use crate::db::{MessageDatabase, MessageDbHandle};

mod auth_extractor;
mod db;
mod error;
mod migrate;
mod model;

pub use error::Error;

struct InternalAppState {
    connection: MessageDbHandle,
}

type AppState = Arc<InternalAppState>;

#[tokio::main]
async fn main() {
    let connection = rusqlite::Connection::open_with_flags(
        "chat.db",
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_CREATE,
    )
    .expect("Failed to open database");
    migrate::prepare_database("migrations/", &connection)
        .expect("Failed to run migrations");

    let (db_tx, db_rx) = tokio::sync::mpsc::channel(1);

    let state = Arc::new(InternalAppState {
        connection: MessageDbHandle::new(db_tx),
    });

    let actor = MessageDatabase::new(db_rx, connection);
    let actor = std::thread::spawn(|| db::database_actor(actor));

    let app = Router::new()
        .route(
            "/user/self",
            get(get_user_self).post(create_user).put(modify_user),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("listening on http://0.0.0.0:8080");
    axum::serve(listener, app)
        .with_graceful_shutdown(vss::shutdown_signal())
        .await
        .unwrap();
    actor.join().unwrap();
}

async fn get_user_self() {}

#[derive(Deserialize)]
struct UserCreate {
    email: String,
    password: String,
    handle: String,
}

async fn create_user(Json(details): Json<UserCreate>) -> Result<(), Error> {}

async fn modify_user() {}

use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use rusqlite::OpenFlags;
use serde::Deserialize;

mod migrate;

#[tokio::main]
async fn main() {
    let connection = rusqlite::Connection::open_with_flags(
        "chat.db",
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_CREATE,
    )
    .expect("Failed to open database");
    migrate::prepare_database("migrations/", &connection).expect("Failed to run migrations");
    let app = Router::new().route(
        "/user/self",
        get(get_user_self).post(create_user).put(modify_user),
    );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("listening on http://0.0.0.0:8080");
    axum::serve(listener, app).await.unwrap();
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

#[derive(Debug, thiserror::Error)]
pub enum Error {}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, "An error occured.").into_response()
    }
}

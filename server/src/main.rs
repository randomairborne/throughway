use std::sync::Arc;

use argon2::{Argon2, PasswordHasher as _, PasswordVerifier as _};
use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use rand::distr::{Alphanumeric, SampleString as _};
use rusqlite::OpenFlags;

use crate::{
    db::{MessageDatabase, MessageDbHandle},
    error::constraint_violation_to_error,
    model::{
        LoginCredentials, LoginResponse, User, UserCreate, UserId, UserUpdate,
    },
};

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
        .route("/login", post(login))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("listening on http://0.0.0.0:8080");
    axum::serve(listener, app)
        .with_graceful_shutdown(vss::shutdown_signal())
        .await
        .unwrap();
    println!("shutting down");
    actor.join().unwrap();
}

async fn get_user_self(user: User) -> Json<User> {
    Json(user)
}

async fn create_token(
    connection: &MessageDbHandle,
    id: UserId,
) -> Result<Box<str>, Error> {
    let token: Box<str> =
        Alphanumeric.sample_string(&mut rand::rng(), 128).into();
    connection
        .create_user_token(id, token.as_bytes().into())
        .await?;
    Ok(token)
}

fn validate_user_handle(handle: &str) -> Result<(), Error> {
    const MINIMUM_HANDLE_LENGTH: usize = 4;
    if handle.len() >= MINIMUM_HANDLE_LENGTH
        && handle
            .chars()
            .all(|c| ('a'..='z').contains(&c) || c.is_ascii_digit())
    {
        Ok(())
    } else {
        Err(Error::InvalidUserHandle)
    }
}

async fn create_user(
    State(state): State<AppState>,
    Json(details): Json<UserCreate>,
) -> Result<Json<LoginResponse>, Error> {
    let hasher = Argon2::default();
    let hashed_password = hasher
        .hash_password(details.password.as_bytes())?
        .to_string();
    let user = state
        .connection
        .create_user(
            details.handle.into(),
            details.email.into(),
            hashed_password.into(),
        )
        .await
        .map_err(|e| {
            constraint_violation_to_error(e, Error::UserHandleTaken)
        })?;
    let token = create_token(&state.connection, user.id).await?;
    Ok(Json(LoginResponse {
        token,
        profile: user,
    }))
}

async fn modify_user(
    State(state): State<AppState>,
    user: User,
    Json(details): Json<UserUpdate>,
) -> Result<Json<User>, Error> {
    validate_user_handle(&details.handle)?;
    state
        .connection
        .update_user(user.id, details.handle, details.display_name, details.pfp)
        .await
        .map(Json)
        .map_err(|e| constraint_violation_to_error(e, Error::UserHandleTaken))
}

async fn login(
    State(state): State<AppState>,
    Json(credentials): Json<LoginCredentials>,
) -> Result<Json<LoginResponse>, Error> {
    let (user_id, password_hash) = state
        .connection
        .get_user_auth(credentials.email)
        .await?
        .ok_or(Error::UserNotFound)?;
    // this is the password verification step!
    Argon2::default()
        .verify_password(&credentials.password.as_bytes(), &*password_hash)?;

    let user = state
        .connection
        .get_user(user_id)
        .await?
        .ok_or(Error::UserNotFound)?;

    let token = create_token(&state.connection, user.id).await?;

    Ok(Json(LoginResponse {
        token,
        profile: user,
    }))
}

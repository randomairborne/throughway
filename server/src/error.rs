use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Database error")]
    Sql(#[from] rusqlite::Error),
    #[error("Channel hung up")]
    OneShot(#[from] tokio::sync::oneshot::error::RecvError),
    #[error("Password error")]
    Password(argon2::password_hash::Error),
    #[error("Database Hung Up")]
    DatabaseHungUp,
    #[error("Incorrect username or password")]
    IncorrectPassword,
    #[error("Resource does not exist")]
    NotFound,
    #[error("Invalid authorization")]
    Unauthorized,
    #[error("Authorized user not found")]
    AuthedUserNotFound,
    #[error("user not found")]
    UserNotFound,
}

impl From<argon2::password_hash::Error> for Error {
    fn from(value: argon2::password_hash::Error) -> Self {
        match value {
            argon2::password_hash::Error::PasswordInvalid => {
                Self::IncorrectPassword
            }
            e => Self::Password(e),
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        eprintln!("{self:?}");
        (StatusCode::INTERNAL_SERVER_ERROR, "An error occurred.")
            .into_response()
    }
}

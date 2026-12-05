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
    #[error("Invalid User Handle")]
    InvalidUserHandle,
    #[error("User Handle Taken")]
    UserHandleTaken,
    #[error("Resource does not exist")]
    NotFound,
    #[error("Invalid authorization")]
    Unauthorized,
    #[error("Authorized user not found")]
    AuthedUserNotFound,
    #[error("user not found")]
    UserNotFound,
}

pub fn constraint_violation_to_error(e: Error, new_error: Error) -> Error {
    if let Error::Sql(rusqlite::Error::SqliteFailure(
        libsqlite3_sys::Error {
            code: libsqlite3_sys::ErrorCode::ConstraintViolation,
            extended_code: _,
        },
        _,
    )) = e
    {
        new_error
    } else {
        e
    }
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
        (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()).into_response()
    }
}

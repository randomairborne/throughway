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
    #[error("Resource does not exist")]
    NotFound,
    #[error("Invalid authorization")]
    Unauthorized,
    #[error("Authorized user not found")]
    AuthedUserNotFound,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, "An error occurred.")
            .into_response()
    }
}

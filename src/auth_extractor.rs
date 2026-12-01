use axum::extract::FromRequestParts;

use crate::{AppState, Error, model::User};

impl FromRequestParts<AppState> for User {
    type Rejection = crate::Error;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("Authorization")
            .ok_or(Error::Unauthorized)?;
        if let Some(uid) = state
            .connection
            .get_user_token(token.as_bytes().into())
            .await?
        {
            state
                .connection
                .get_user(uid)
                .await?
                .ok_or(Error::AuthedUserNotFound)
        } else {
            Err(Error::Unauthorized)
        }
    }
}

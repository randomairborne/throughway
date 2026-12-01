use super::core::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct LoginCredentials {
    pub email: Box<str>,
    pub password: Box<str>,
}

#[derive(Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: Box<str>,
    pub profile: User,
}

#[derive(Serialize, Deserialize)]
pub struct UserCreate {
    pub email: Box<str>,
    pub password: Box<str>,
    pub handle: Box<str>,
}

#[derive(Serialize, Deserialize)]
pub struct UserUpdate {
    pub pfp: Option<ImageHash>,
    pub handle: Box<str>,
    pub display_name: Box<str>,
}

#[derive(Serialize, Deserialize)]
pub struct UserAuth {
    pub id: UserId,
    pub email: Box<str>,
    pub password: Box<str>,
}

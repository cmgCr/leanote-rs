use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateUserReq {
    pub email: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserReq {
    pub username: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserRes {
    pub id: String,
    pub username: String,
    pub email: String,
    pub logo: String,
    pub role: String,
    pub created_at: String,
}
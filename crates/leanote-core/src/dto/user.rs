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

#[derive(Debug, Serialize)]
pub struct AdminUserRes {
    pub id: String,
    pub username: String,
    pub email: String,
    pub logo: String,
    pub role: String,
    pub status: String,
    pub last_usn: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct AdminUpdateUserReq {
    pub role: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListUsersReq {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}
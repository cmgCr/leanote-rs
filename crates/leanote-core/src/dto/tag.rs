use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateTagReq {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct TagRes {
    pub id: String,
    pub name: String,
    pub count: i32,
    pub usn: i64,
    pub created_at: String,
}
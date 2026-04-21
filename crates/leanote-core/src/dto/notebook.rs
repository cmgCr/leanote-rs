use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateNotebookReq {
    pub title: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateNotebookReq {
    pub title: Option<String>,
    pub parent_id: Option<String>,
    pub seq: Option<i32>,
    #[serde(default)]
    pub usn: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct NotebookRes {
    pub id: String,
    pub title: String,
    pub parent_id: Option<String>,
    pub seq: i32,
    pub note_count: i32,
    pub usn: i64,
    pub created_at: String,
    pub updated_at: String,
}
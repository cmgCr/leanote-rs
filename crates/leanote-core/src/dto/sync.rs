use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SyncReq {
    pub after_usn: Option<i64>,
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct SyncRes {
    pub notebooks: Vec<SyncNotebookRes>,
    pub notes: Vec<SyncNoteRes>,
    pub tags: Vec<SyncTagRes>,
    pub last_usn: i64,
}

#[derive(Debug, Serialize)]
pub struct SyncNotebookRes {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub seq: i32,
    pub usn: i64,
    pub is_deleted: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct SyncNoteRes {
    pub id: String,
    pub notebook_id: String,
    pub title: String,
    pub is_blog: bool,
    pub is_top: bool,
    pub tags: Vec<String>,
    pub usn: i64,
    pub is_deleted: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct SyncTagRes {
    pub id: String,
    pub name: String,
    pub count: i32,
    pub usn: i64,
    pub is_deleted: bool,
    pub created_at: String,
}
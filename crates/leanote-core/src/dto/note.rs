use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateNoteReq {
    pub notebook_id: String,
    pub title: String,
    pub content: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateNoteReq {
    pub title: Option<String>,
    pub content: Option<String>,
    pub notebook_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_blog: Option<bool>,
    pub is_top: Option<bool>,
    #[serde(default)]
    pub usn: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct NoteRes {
    pub id: String,
    pub notebook_id: String,
    pub title: String,
    pub is_blog: bool,
    pub is_top: bool,
    pub tags: Vec<String>,
    pub usn: i64,
    pub content: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ListNotesReq {
    pub notebook_id: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct CopySharedNoteReq {
    pub note_id: String,
    pub notebook_id: String,
    pub from_user_id: String,
}

#[derive(Debug, Serialize)]
pub struct ContentHistoryEntryRes {
    pub updated_user_id: String,
    pub updated_time: String,
    pub content: String,
}
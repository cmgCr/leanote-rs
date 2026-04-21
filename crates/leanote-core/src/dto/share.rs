use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ShareNoteReq {
    pub note_id: String,
    pub to_email: String,
    #[serde(default)]
    pub perm: i32,
}

#[derive(Debug, Deserialize)]
pub struct ShareNotebookReq {
    pub notebook_id: String,
    pub to_email: String,
    #[serde(default)]
    pub perm: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSharePermReq {
    pub perm: i32,
}

#[derive(Debug, Serialize)]
pub struct ShareInfoRes {
    pub id: String,
    pub note_id: Option<String>,
    pub notebook_id: Option<String>,
    pub from_user_id: String,
    pub from_username: String,
    pub perm: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct SharedNoteRes {
    pub id: String,
    pub title: String,
    pub notebook_id: String,
    pub from_user_id: String,
    pub from_username: String,
    pub perm: i32,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct SharedNotebookRes {
    pub id: String,
    pub title: String,
    pub parent_id: Option<String>,
    pub from_user_id: String,
    pub from_username: String,
    pub perm: i32,
    pub created_at: String,
}
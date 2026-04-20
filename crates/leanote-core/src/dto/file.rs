use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct FileInfoRes {
    pub id: String,
    pub title: String,
    pub size: i64,
    pub mime_type: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct AttachInfoRes {
    pub id: String,
    pub note_id: String,
    pub title: String,
    pub size: i64,
    pub mime_type: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ListImagesReq {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ListAttachsReq {
    pub note_id: String,
}
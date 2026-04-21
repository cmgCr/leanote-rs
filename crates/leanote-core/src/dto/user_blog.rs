use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct UpdateBlogSettingsReq {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub logo: Option<String>,
    pub can_comment: Option<bool>,
    pub per_page_size: Option<i32>,
    pub sort_field: Option<String>,
    pub is_asc: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct BlogSettingsRes {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub logo: String,
    pub can_comment: bool,
    pub per_page_size: i32,
    pub sort_field: String,
    pub is_asc: bool,
}
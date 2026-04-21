use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserBlog {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub logo: String,
    #[serde(default = "default_true")]
    pub can_comment: bool,
    #[serde(default)]
    pub per_page_size: i32,
    #[serde(default = "default_sort_field")]
    pub sort_field: String,
    #[serde(default)]
    pub is_asc: bool,
    #[serde(default)]
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
}

fn default_true() -> bool { true }
fn default_sort_field() -> String { "PublicTime".to_string() }
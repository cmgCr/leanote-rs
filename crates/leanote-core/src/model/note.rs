use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    pub notebook_id: ObjectId,
    pub title: String,
    pub is_blog: bool,
    pub is_top: bool,
    pub is_deleted: bool,
    #[serde(default)]
    pub url_title: Option<String>,
    #[serde(default)]
    pub desc: Option<String>,
    pub tags: Vec<String>,
    #[serde(default)]
    pub read_num: i32,
    #[serde(default)]
    pub like_num: i32,
    #[serde(default)]
    pub comment_num: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_time: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub usn: i64,
}
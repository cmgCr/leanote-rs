use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogComment {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub note_id: ObjectId,
    pub user_id: ObjectId,
    pub content: String,
    #[serde(default)]
    pub to_comment_id: Option<ObjectId>,
    #[serde(default)]
    pub like_num: i32,
    #[serde(default)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogLike {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub note_id: ObjectId,
    pub user_id: ObjectId,
    pub created_at: DateTime<Utc>,
}
use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    pub name: String,
    pub count: i32,
    #[serde(default)]
    pub usn: i64,
    #[serde(default)]
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
}
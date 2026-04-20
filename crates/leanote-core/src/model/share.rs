use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareNote {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub note_id: ObjectId,
    pub user_id: ObjectId,
    pub to_user_id: ObjectId,
    #[serde(default)]
    pub perm: i32,
    #[serde(default)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareNotebook {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub notebook_id: ObjectId,
    pub user_id: ObjectId,
    pub to_user_id: ObjectId,
    #[serde(default)]
    pub perm: i32,
    #[serde(default)]
    pub created_at: DateTime<Utc>,
}
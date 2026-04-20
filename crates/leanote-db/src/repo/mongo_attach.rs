use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::file::AttachInfo;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::AttachRepo;

pub struct MongoAttachRepo {
    col: Collection<AttachInfo>,
}

impl MongoAttachRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("attachs"),
        }
    }
}

#[async_trait]
impl AttachRepo for MongoAttachRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<AttachInfo>, AppError> {
        self.col
            .find_one(doc! { "_id": id, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_note(&self, note_id: &ObjectId) -> Result<Vec<AttachInfo>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "note_id": note_id, "is_deleted": false })
            .sort(doc! { "created_at": 1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let attach = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(attach);
        }
        Ok(result)
    }

    async fn insert(&self, mut attach: AttachInfo) -> Result<AttachInfo, AppError> {
        attach.id = Some(ObjectId::new());
        self.col
            .insert_one(&attach)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(attach)
    }

    async fn soft_delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$set": { "is_deleted": true } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn soft_delete_by_note(&self, note_id: &ObjectId) -> Result<(), AppError> {
        self.col
            .update_many(doc! { "note_id": note_id, "is_deleted": false }, doc! { "$set": { "is_deleted": true } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
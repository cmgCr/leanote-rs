use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::tag::Tag;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::TagRepo;

pub struct MongoTagRepo {
    col: Collection<Tag>,
}

impl MongoTagRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("tags"),
        }
    }
}

#[async_trait]
impl TagRepo for MongoTagRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<Tag>, AppError> {
        self.col
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_user(&self, user_id: &ObjectId) -> Result<Vec<Tag>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id })
            .sort(doc! { "count": -1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let tag = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(tag);
        }
        Ok(result)
    }

    async fn find_by_name(&self, user_id: &ObjectId, name: &str) -> Result<Option<Tag>, AppError> {
        self.col
            .find_one(doc! { "user_id": user_id, "name": name })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_sync_by_user(&self, user_id: &ObjectId, after_usn: i64, limit: u32) -> Result<Vec<Tag>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "usn": { "$gt": after_usn } })
            .sort(doc! { "usn": 1 })
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let tag = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(tag);
        }
        Ok(result)
    }

    async fn insert(&self, mut tag: Tag) -> Result<Tag, AppError> {
        tag.id = Some(ObjectId::new());
        self.col
            .insert_one(&tag)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(tag)
    }

    async fn inc_count(&self, id: &ObjectId, delta: i32) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$inc": { "count": delta } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
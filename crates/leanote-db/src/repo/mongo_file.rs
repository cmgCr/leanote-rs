use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::file::FileInfo;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::FileRepo;

pub struct MongoFileRepo {
    col: Collection<FileInfo>,
}

impl MongoFileRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("files"),
        }
    }
}

#[async_trait]
impl FileRepo for MongoFileRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<FileInfo>, AppError> {
        self.col
            .find_one(doc! { "_id": id, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_user(&self, user_id: &ObjectId, page: u32, limit: u32) -> Result<Vec<FileInfo>, AppError> {
        let skip = page.saturating_sub(1) * limit;
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "is_deleted": false })
            .sort(doc! { "created_at": -1 })
            .skip(skip as u64)
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let file = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(file);
        }
        Ok(result)
    }

    async fn count_by_user(&self, user_id: &ObjectId) -> Result<u64, AppError> {
        self.col
            .count_documents(doc! { "user_id": user_id, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut file: FileInfo) -> Result<FileInfo, AppError> {
        file.id = Some(ObjectId::new());
        self.col
            .insert_one(&file)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(file)
    }

    async fn update_title(&self, id: &ObjectId, title: &str) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$set": { "title": title } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn soft_delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$set": { "is_deleted": true } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
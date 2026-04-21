use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::notebook::Notebook;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::NotebookRepo;

pub struct MongoNotebookRepo {
    col: Collection<Notebook>,
}

impl MongoNotebookRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("notebooks"),
        }
    }
}

#[async_trait]
impl NotebookRepo for MongoNotebookRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<Notebook>, AppError> {
        self.col
            .find_one(doc! { "_id": id, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_user(&self, user_id: &ObjectId) -> Result<Vec<Notebook>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "is_deleted": false })
            .sort(doc! { "seq": 1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let nb = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(nb);
        }
        Ok(result)
    }

    async fn find_children(&self, parent_id: &ObjectId) -> Result<Vec<Notebook>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "parent_id": parent_id, "is_deleted": false })
            .sort(doc! { "seq": 1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let nb = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(nb);
        }
        Ok(result)
    }

    async fn insert(&self, mut notebook: Notebook) -> Result<Notebook, AppError> {
        notebook.id = Some(ObjectId::new());
        self.col
            .insert_one(&notebook)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(notebook)
    }

    async fn update(&self, notebook: Notebook) -> Result<Notebook, AppError> {
        let id = notebook.id.ok_or(AppError::BadRequest("Notebook has no id".into()))?;
        self.col
            .replace_one(doc! { "_id": id }, &notebook)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(notebook)
    }

    async fn delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .update_one(
                doc! { "_id": id },
                doc! { "$set": { "is_deleted": true, "updated_at": chrono::Utc::now() } },
            )
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn find_sync_by_user(&self, user_id: &ObjectId, after_usn: i64, limit: u32) -> Result<Vec<Notebook>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "usn": { "$gt": after_usn } })
            .sort(doc! { "usn": 1 })
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let nb = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(nb);
        }
        Ok(result)
    }
}
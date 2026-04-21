use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::share::ShareNotebook;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::share_notebook::ShareNotebookRepo;

pub struct MongoShareNotebookRepo {
    col: Collection<ShareNotebook>,
}

impl MongoShareNotebookRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("share_notebooks"),
        }
    }
}

#[async_trait]
impl ShareNotebookRepo for MongoShareNotebookRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<ShareNotebook>, AppError> {
        self.col
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_to_user(&self, to_user_id: &ObjectId) -> Result<Vec<ShareNotebook>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "to_user_id": to_user_id })
            .sort(doc! { "created_at": -1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let s = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(s);
        }
        Ok(result)
    }

    async fn find_by_notebook_and_to_user(&self, notebook_id: &ObjectId, to_user_id: &ObjectId) -> Result<Option<ShareNotebook>, AppError> {
        self.col
            .find_one(doc! { "notebook_id": notebook_id, "to_user_id": to_user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_notebook(&self, notebook_id: &ObjectId) -> Result<Vec<ShareNotebook>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "notebook_id": notebook_id })
            .sort(doc! { "created_at": -1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let s = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(s);
        }
        Ok(result)
    }

    async fn insert(&self, mut share: ShareNotebook) -> Result<ShareNotebook, AppError> {
        share.id = Some(ObjectId::new());
        self.col
            .insert_one(&share)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(share)
    }

    async fn delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn update_perm(&self, id: &ObjectId, perm: i32) -> Result<(), AppError> {
        self.col
            .update_one(
                doc! { "_id": id },
                doc! { "$set": { "perm": perm } },
            )
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn delete_by_notebook_and_to_user(&self, notebook_id: &ObjectId, to_user_id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "notebook_id": notebook_id, "to_user_id": to_user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
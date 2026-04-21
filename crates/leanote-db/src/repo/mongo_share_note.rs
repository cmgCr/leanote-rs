use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::share::ShareNote;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::share_note::ShareNoteRepo;

pub struct MongoShareNoteRepo {
    col: Collection<ShareNote>,
}

impl MongoShareNoteRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("share_notes"),
        }
    }
}

#[async_trait]
impl ShareNoteRepo for MongoShareNoteRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<ShareNote>, AppError> {
        self.col
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_to_user(&self, to_user_id: &ObjectId) -> Result<Vec<ShareNote>, AppError> {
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

    async fn find_by_note_and_to_user(&self, note_id: &ObjectId, to_user_id: &ObjectId) -> Result<Option<ShareNote>, AppError> {
        self.col
            .find_one(doc! { "note_id": note_id, "to_user_id": to_user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut share: ShareNote) -> Result<ShareNote, AppError> {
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

    async fn delete_by_note_and_to_user(&self, note_id: &ObjectId, to_user_id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "note_id": note_id, "to_user_id": to_user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::note::Note;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::NoteRepo;

pub struct MongoNoteRepo {
    col: Collection<Note>,
}

impl MongoNoteRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("notes"),
        }
    }
}

#[async_trait]
impl NoteRepo for MongoNoteRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<Note>, AppError> {
        self.col
            .find_one(doc! { "_id": id, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_notebook(&self, notebook_id: &ObjectId, skip: u32, limit: u32) -> Result<Vec<Note>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "notebook_id": notebook_id, "is_deleted": false })
            .sort(doc! { "updated_at": -1 })
            .skip(skip as u64)
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let n = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(n);
        }
        Ok(result)
    }

    async fn find_by_user(&self, user_id: &ObjectId, skip: u32, limit: u32) -> Result<Vec<Note>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "is_deleted": false })
            .sort(doc! { "updated_at": -1 })
            .skip(skip as u64)
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let n = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(n);
        }
        Ok(result)
    }

    async fn count_by_notebook(&self, notebook_id: &ObjectId) -> Result<u64, AppError> {
        self.col
            .count_documents(doc! { "notebook_id": notebook_id, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_blogs_by_user(&self, user_id: &ObjectId, skip: u32, limit: u32) -> Result<Vec<Note>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "is_blog": true, "is_deleted": false })
            .sort(doc! { "is_top": -1, "public_time": -1 })
            .skip(skip as u64)
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let n = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(n);
        }
        Ok(result)
    }

    async fn find_blog_by_id(&self, id: &ObjectId) -> Result<Option<Note>, AppError> {
        self.col
            .find_one(doc! { "_id": id, "is_blog": true, "is_deleted": false })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_sync_by_user(&self, user_id: &ObjectId, after_usn: i64, limit: u32) -> Result<Vec<Note>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "user_id": user_id, "usn": { "$gt": after_usn } })
            .sort(doc! { "usn": 1 })
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let n = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(n);
        }
        Ok(result)
    }

    async fn inc_read_num(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$inc": { "read_num": 1 } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn inc_like_num(&self, id: &ObjectId, delta: i32) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$inc": { "like_num": delta } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn inc_comment_num(&self, id: &ObjectId, delta: i32) -> Result<(), AppError> {
        self.col
            .update_one(doc! { "_id": id }, doc! { "$inc": { "comment_num": delta } })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn insert(&self, mut note: Note) -> Result<Note, AppError> {
        note.id = Some(ObjectId::new());
        self.col
            .insert_one(&note)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(note)
    }

    async fn update(&self, note: Note) -> Result<Note, AppError> {
        let id = note.id.ok_or(AppError::BadRequest("Note has no id".into()))?;
        self.col
            .replace_one(doc! { "_id": id }, &note)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(note)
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
}
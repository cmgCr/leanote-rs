use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::blog::BlogComment;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::blog_comment::BlogCommentRepo;

pub struct MongoBlogCommentRepo {
    col: Collection<BlogComment>,
}

impl MongoBlogCommentRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("blog_comments"),
        }
    }
}

#[async_trait]
impl BlogCommentRepo for MongoBlogCommentRepo {
    async fn find_by_note(&self, note_id: &ObjectId, skip: u32, limit: u32) -> Result<Vec<BlogComment>, AppError> {
        let mut cursor = self
            .col
            .find(doc! { "note_id": note_id })
            .sort(doc! { "created_at": 1 })
            .skip(skip as u64)
            .limit(limit as i64)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let c = cursor
                .deserialize_current()
                .map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(c);
        }
        Ok(result)
    }

    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<BlogComment>, AppError> {
        self.col
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut comment: BlogComment) -> Result<BlogComment, AppError> {
        comment.id = Some(ObjectId::new());
        self.col
            .insert_one(&comment)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(comment)
    }

    async fn delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
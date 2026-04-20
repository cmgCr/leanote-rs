use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::blog::BlogLike;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::blog_like::BlogLikeRepo;

pub struct MongoBlogLikeRepo {
    col: Collection<BlogLike>,
}

impl MongoBlogLikeRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("blog_likes"),
        }
    }
}

#[async_trait]
impl BlogLikeRepo for MongoBlogLikeRepo {
    async fn find_by_note_and_user(&self, note_id: &ObjectId, user_id: &ObjectId) -> Result<Option<BlogLike>, AppError> {
        self.col
            .find_one(doc! { "note_id": note_id, "user_id": user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut like: BlogLike) -> Result<BlogLike, AppError> {
        like.id = Some(ObjectId::new());
        self.col
            .insert_one(&like)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(like)
    }

    async fn delete(&self, note_id: &ObjectId, user_id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "note_id": note_id, "user_id": user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
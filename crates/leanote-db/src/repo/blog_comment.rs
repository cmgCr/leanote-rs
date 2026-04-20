use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::blog::BlogComment;
use leanote_core::AppResult;

#[async_trait]
pub trait BlogCommentRepo: Send + Sync {
    async fn find_by_note(&self, note_id: &ObjectId, skip: u32, limit: u32) -> AppResult<Vec<BlogComment>>;
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<BlogComment>>;
    async fn insert(&self, comment: BlogComment) -> AppResult<BlogComment>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
}
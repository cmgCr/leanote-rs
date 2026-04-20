use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::blog::BlogLike;
use leanote_core::AppResult;

#[async_trait]
pub trait BlogLikeRepo: Send + Sync {
    async fn find_by_note_and_user(&self, note_id: &ObjectId, user_id: &ObjectId) -> AppResult<Option<BlogLike>>;
    async fn insert(&self, like: BlogLike) -> AppResult<BlogLike>;
    async fn delete(&self, note_id: &ObjectId, user_id: &ObjectId) -> AppResult<()>;
}
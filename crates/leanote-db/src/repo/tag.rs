use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::tag::Tag;
use leanote_core::AppResult;

#[async_trait]
pub trait TagRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<Tag>>;
    async fn find_by_user(&self, user_id: &ObjectId) -> AppResult<Vec<Tag>>;
    async fn find_by_name(&self, user_id: &ObjectId, name: &str) -> AppResult<Option<Tag>>;
    async fn find_sync_by_user(&self, user_id: &ObjectId, after_usn: i64, limit: u32) -> AppResult<Vec<Tag>>;
    async fn insert(&self, tag: Tag) -> AppResult<Tag>;
    async fn inc_count(&self, id: &ObjectId, delta: i32) -> AppResult<()>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
}
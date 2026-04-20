use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::file::AttachInfo;
use leanote_core::AppResult;

#[async_trait]
pub trait AttachRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<AttachInfo>>;
    async fn find_by_note(&self, note_id: &ObjectId) -> AppResult<Vec<AttachInfo>>;
    async fn insert(&self, attach: AttachInfo) -> AppResult<AttachInfo>;
    async fn soft_delete(&self, id: &ObjectId) -> AppResult<()>;
    async fn soft_delete_by_note(&self, note_id: &ObjectId) -> AppResult<()>;
}
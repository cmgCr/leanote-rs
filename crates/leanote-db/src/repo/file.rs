use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::file::FileInfo;
use leanote_core::AppResult;

#[async_trait]
pub trait FileRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<FileInfo>>;
    async fn find_by_user(&self, user_id: &ObjectId, page: u32, limit: u32) -> AppResult<Vec<FileInfo>>;
    async fn count_by_user(&self, user_id: &ObjectId) -> AppResult<u64>;
    async fn insert(&self, file: FileInfo) -> AppResult<FileInfo>;
    async fn update_title(&self, id: &ObjectId, title: &str) -> AppResult<()>;
    async fn soft_delete(&self, id: &ObjectId) -> AppResult<()>;
}
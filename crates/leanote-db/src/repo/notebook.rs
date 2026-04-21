use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::notebook::Notebook;
use leanote_core::AppResult;

#[async_trait]
pub trait NotebookRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<Notebook>>;
    async fn find_by_user(&self, user_id: &ObjectId) -> AppResult<Vec<Notebook>>;
    async fn find_children(&self, parent_id: &ObjectId) -> AppResult<Vec<Notebook>>;
    async fn find_sync_by_user(&self, user_id: &ObjectId, after_usn: i64, limit: u32) -> AppResult<Vec<Notebook>>;
    async fn insert(&self, notebook: Notebook) -> AppResult<Notebook>;
    async fn update(&self, notebook: Notebook) -> AppResult<Notebook>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
}
use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::share::ShareNotebook;
use leanote_core::AppResult;

#[async_trait]
pub trait ShareNotebookRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<ShareNotebook>>;
    async fn find_by_to_user(&self, to_user_id: &ObjectId) -> AppResult<Vec<ShareNotebook>>;
    async fn find_by_notebook_and_to_user(&self, notebook_id: &ObjectId, to_user_id: &ObjectId) -> AppResult<Option<ShareNotebook>>;
    async fn find_by_notebook(&self, notebook_id: &ObjectId) -> AppResult<Vec<ShareNotebook>>;
    async fn insert(&self, share: ShareNotebook) -> AppResult<ShareNotebook>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
    async fn update_perm(&self, id: &ObjectId, perm: i32) -> AppResult<()>;
    async fn delete_by_notebook_and_to_user(&self, notebook_id: &ObjectId, to_user_id: &ObjectId) -> AppResult<()>;
}
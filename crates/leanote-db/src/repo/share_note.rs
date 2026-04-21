use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::share::ShareNote;
use leanote_core::AppResult;

#[async_trait]
pub trait ShareNoteRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<ShareNote>>;
    async fn find_by_to_user(&self, to_user_id: &ObjectId) -> AppResult<Vec<ShareNote>>;
    async fn find_by_note_and_to_user(&self, note_id: &ObjectId, to_user_id: &ObjectId) -> AppResult<Option<ShareNote>>;
    async fn insert(&self, share: ShareNote) -> AppResult<ShareNote>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
    async fn delete_by_note_and_to_user(&self, note_id: &ObjectId, to_user_id: &ObjectId) -> AppResult<()>;
}
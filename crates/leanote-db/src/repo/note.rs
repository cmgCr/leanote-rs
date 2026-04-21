use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::note::Note;
use leanote_core::AppResult;

#[async_trait]
pub trait NoteRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<Note>>;
    async fn find_by_notebook(&self, notebook_id: &ObjectId, skip: u32, limit: u32) -> AppResult<Vec<Note>>;
    async fn find_by_user(&self, user_id: &ObjectId, skip: u32, limit: u32) -> AppResult<Vec<Note>>;
    async fn count_by_notebook(&self, notebook_id: &ObjectId) -> AppResult<u64>;
    async fn find_blogs_by_user(&self, user_id: &ObjectId, skip: u32, limit: u32) -> AppResult<Vec<Note>>;
    async fn find_blog_by_id(&self, id: &ObjectId) -> AppResult<Option<Note>>;
    async fn find_sync_by_user(&self, user_id: &ObjectId, after_usn: i64, limit: u32) -> AppResult<Vec<Note>>;
    async fn inc_read_num(&self, id: &ObjectId) -> AppResult<()>;
    async fn inc_like_num(&self, id: &ObjectId, delta: i32) -> AppResult<()>;
    async fn inc_comment_num(&self, id: &ObjectId, delta: i32) -> AppResult<()>;
    async fn insert(&self, note: Note) -> AppResult<Note>;
    async fn update(&self, note: Note) -> AppResult<Note>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
}
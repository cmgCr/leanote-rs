use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::note_content::NoteContent;
use leanote_core::AppResult;

#[async_trait]
pub trait NoteContentRepo: Send + Sync {
    async fn find_by_note_id(&self, note_id: &ObjectId) -> AppResult<Option<NoteContent>>;
    async fn insert(&self, content: NoteContent) -> AppResult<NoteContent>;
    async fn update(&self, content: NoteContent) -> AppResult<NoteContent>;
}
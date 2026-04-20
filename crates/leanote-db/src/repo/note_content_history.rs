use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::note_content_history::NoteContentHistory;
use leanote_core::AppResult;

#[async_trait]
pub trait NoteContentHistoryRepo: Send + Sync {
    async fn find_by_note_id(&self, note_id: &ObjectId) -> AppResult<Option<NoteContentHistory>>;
    async fn upsert_history(&self, history: NoteContentHistory) -> AppResult<()>;
}
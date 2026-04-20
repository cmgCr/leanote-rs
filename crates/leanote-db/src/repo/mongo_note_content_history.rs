use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::note_content_history::NoteContentHistory;
use leanote_core::{AppError, AppResult};
use mongodb::{Collection, Database};

use super::note_content_history::NoteContentHistoryRepo;

pub struct MongoNoteContentHistoryRepo {
    col: Collection<NoteContentHistory>,
}

impl MongoNoteContentHistoryRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("note_content_histories"),
        }
    }
}

#[async_trait]
impl NoteContentHistoryRepo for MongoNoteContentHistoryRepo {
    async fn find_by_note_id(&self, note_id: &ObjectId) -> AppResult<Option<NoteContentHistory>> {
        self.col
            .find_one(doc! { "_id": note_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn upsert_history(&self, history: NoteContentHistory) -> AppResult<()> {
        let note_id = history.id.ok_or(AppError::BadRequest("NoteContentHistory has no id".into()))?;

        let existing = self.col
            .find_one(doc! { "_id": note_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        if existing.is_some() {
            let new_entry = history.histories.first().ok_or(AppError::Internal("No history entry".into()))?;
            self.col
                .update_one(
                    doc! { "_id": note_id },
                    doc! {
                        "$push": {
                            "histories": {
                                "$each": [bson::to_bson(new_entry).map_err(|e| AppError::Internal(e.to_string()))?],
                                "$position": 0,
                                "$slice": 10
                            }
                        }
                    },
                )
                .await
                .map_err(|e| AppError::Internal(e.to_string()))?;
        } else {
            self.col
                .insert_one(&history)
                .await
                .map_err(|e| AppError::Internal(e.to_string()))?;
        }

        Ok(())
    }
}
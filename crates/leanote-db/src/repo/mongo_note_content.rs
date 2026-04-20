use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::note_content::NoteContent;
use leanote_core::{AppError, AppResult};
use mongodb::{Collection, Database};

use super::note_content::NoteContentRepo;

pub struct MongoNoteContentRepo {
    col: Collection<NoteContent>,
}

impl MongoNoteContentRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("note_contents"),
        }
    }
}

#[async_trait]
impl NoteContentRepo for MongoNoteContentRepo {
    async fn find_by_note_id(&self, note_id: &ObjectId) -> AppResult<Option<NoteContent>> {
        self.col
            .find_one(doc! { "note_id": note_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut content: NoteContent) -> AppResult<NoteContent> {
        content.id = Some(ObjectId::new());
        self.col
            .insert_one(&content)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(content)
    }

    async fn update(&self, content: NoteContent) -> AppResult<NoteContent> {
        let id = content.id.ok_or(AppError::BadRequest("NoteContent has no id".into()))?;
        self.col
            .replace_one(doc! { "_id": id }, &content)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(content)
    }
}
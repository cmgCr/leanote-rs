use bson::oid::ObjectId;
use leanote_core::dto::note::{ContentHistoryEntryRes, CreateNoteReq, ListNotesReq, NoteRes, UpdateNoteReq};
use leanote_core::model::note::Note;
use leanote_core::model::note_content::NoteContent;
use leanote_core::model::note_content_history::{EachHistory, NoteContentHistory};
use leanote_core::AppError;
use leanote_db::repo::{NoteContentHistoryRepo, NoteContentRepo, NoteRepo, NotebookRepo, UserRepo};
use chrono::Utc;

pub struct NoteService<N: NoteRepo, NB: NotebookRepo, NC: NoteContentRepo, NCH: NoteContentHistoryRepo, U: UserRepo> {
    note_repo: N,
    notebook_repo: NB,
    note_content_repo: NC,
    note_content_history_repo: NCH,
    user_repo: U,
}

impl<N: NoteRepo, NB: NotebookRepo, NC: NoteContentRepo, NCH: NoteContentHistoryRepo, U: UserRepo> NoteService<N, NB, NC, NCH, U> {
    pub fn new(note_repo: N, notebook_repo: NB, note_content_repo: NC, note_content_history_repo: NCH, user_repo: U) -> Self {
        Self { note_repo, notebook_repo, note_content_repo, note_content_history_repo, user_repo }
    }

    pub async fn list(&self, user_id: &str, req: ListNotesReq) -> Result<Vec<NoteRes>, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let skip = req.page.unwrap_or(0) * req.limit.unwrap_or(20);
        let limit = req.limit.unwrap_or(20);

        let notes = if let Some(nb_id) = req.notebook_id {
            let nb_oid = ObjectId::parse_str(&nb_id)
                .map_err(|_| AppError::BadRequest("Invalid notebook_id".into()))?;
            self.note_repo.find_by_notebook(&nb_oid, skip, limit).await?
        } else {
            self.note_repo.find_by_user(&uid, skip, limit).await?
        };

        let mut result = Vec::new();
        for n in &notes {
            let content = self.note_content_repo
                .find_by_note_id(n.id.as_ref().unwrap())
                .await
                .ok()
                .flatten()
                .map(|c| c.content);
            result.push(NoteRes {
                id: n.id.unwrap().to_hex(),
                notebook_id: n.notebook_id.to_hex(),
                title: n.title.clone(),
                is_blog: n.is_blog,
                is_top: n.is_top,
                tags: n.tags.clone(),
                usn: n.usn,
                content,
                created_at: n.created_at.to_rfc3339(),
                updated_at: n.updated_at.to_rfc3339(),
            });
        }
        Ok(result)
    }

    pub async fn create(&self, user_id: &str, req: CreateNoteReq) -> Result<NoteRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nb_id = ObjectId::parse_str(&req.notebook_id)
            .map_err(|_| AppError::BadRequest("Invalid notebook_id".into()))?;

        self.notebook_repo
            .find_by_id(&nb_id)
            .await?
            .ok_or(AppError::BadRequest("Notebook not found".into()))?;

        let usn = self.user_repo.inc_usn(&uid).await?;
        let now = Utc::now();
        let content_text = req.content.clone().unwrap_or_default();
        let note = Note {
            id: None,
            user_id: uid,
            notebook_id: nb_id,
            title: req.title.clone(),
            is_blog: false,
            is_top: false,
            is_deleted: false,
            url_title: None,
            desc: None,
            tags: req.tags.clone().unwrap_or_default(),
            read_num: 0,
            like_num: 0,
            comment_num: 0,
            public_time: Some(now),
            created_at: now,
            updated_at: now,
            usn,
        };

        let n = self.note_repo.insert(note).await?;
        let note_id = n.id.unwrap();

        let nc = NoteContent {
            id: None,
            note_id: note_id,
            content: content_text.clone(),
            created_at: now,
            updated_at: now,
        };
        self.note_content_repo.insert(nc).await?;

        Ok(NoteRes {
            id: note_id.to_hex(),
            notebook_id: n.notebook_id.to_hex(),
            title: n.title,
            is_blog: n.is_blog,
            is_top: n.is_top,
            tags: n.tags,
            usn: n.usn,
            content: Some(content_text),
            created_at: n.created_at.to_rfc3339(),
            updated_at: n.updated_at.to_rfc3339(),
        })
    }

    pub async fn get(&self, note_id: &str) -> Result<NoteRes, AppError> {
        let oid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let n = self
            .note_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        let content = self.note_content_repo
            .find_by_note_id(&oid)
            .await
            .ok()
            .flatten()
            .map(|c| c.content);

        Ok(NoteRes {
            id: n.id.unwrap().to_hex(),
            notebook_id: n.notebook_id.to_hex(),
            title: n.title,
            is_blog: n.is_blog,
            is_top: n.is_top,
            tags: n.tags,
            usn: n.usn,
            content,
            created_at: n.created_at.to_rfc3339(),
            updated_at: n.updated_at.to_rfc3339(),
        })
    }

    pub async fn update(&self, note_id: &str, user_id: &str, req: UpdateNoteReq) -> Result<NoteRes, AppError> {
        let oid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let mut n = self
            .note_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if n.user_id != uid {
            return Err(AppError::Forbidden("Not your note".into()));
        }

        if let Some(usn) = req.usn {
            if n.usn != usn {
                return Err(AppError::Conflict(format!("Conflict: note usn is {}, you sent {}", n.usn, usn)));
            }
        }

        if let Some(title) = req.title {
            n.title = title;
        }
        if let Some(notebook_id_str) = req.notebook_id {
            n.notebook_id = ObjectId::parse_str(&notebook_id_str)
                .map_err(|_| AppError::BadRequest("Invalid notebook_id".into()))?;
        }
        if let Some(tags) = req.tags {
            n.tags = tags;
        }
        if let Some(is_blog) = req.is_blog {
            n.is_blog = is_blog;
            if is_blog && n.public_time.is_none() {
                n.public_time = Some(Utc::now());
            }
        }
        if let Some(is_top) = req.is_top {
            n.is_top = is_top;
        }

        let usn = self.user_repo.inc_usn(&uid).await?;
        n.usn = usn;
        n.updated_at = Utc::now();

        let n = self.note_repo.update(n).await?;
        let note_id = n.id.unwrap();

        if let Some(content_text) = req.content {
            match self.note_content_repo.find_by_note_id(&note_id).await? {
                Some(mut nc) => {
                    self.save_history(&note_id, &uid, &nc.content).await?;
                    nc.content = content_text.clone();
                    nc.updated_at = Utc::now();
                    self.note_content_repo.update(nc).await?;
                }
                None => {
                    let nc = NoteContent {
                        id: None,
                        note_id: note_id,
                        content: content_text.clone(),
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                    };
                    self.note_content_repo.insert(nc).await?;
                }
            }
        }

        let content = self.note_content_repo
            .find_by_note_id(&note_id)
            .await
            .ok()
            .flatten()
            .map(|c| c.content);

        Ok(NoteRes {
            id: n.id.unwrap().to_hex(),
            notebook_id: n.notebook_id.to_hex(),
            title: n.title,
            is_blog: n.is_blog,
            is_top: n.is_top,
            tags: n.tags,
            usn: n.usn,
            content,
            created_at: n.created_at.to_rfc3339(),
            updated_at: n.updated_at.to_rfc3339(),
        })
    }

    pub async fn delete(&self, note_id: &str, user_id: &str) -> Result<(), AppError> {
        let oid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let n = self
            .note_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if n.user_id != uid {
            return Err(AppError::Forbidden("Not your note".into()));
        }

        self.note_repo.delete(&oid).await
    }

    pub async fn list_history(&self, note_id: &str, user_id: &str) -> Result<Vec<ContentHistoryEntryRes>, AppError> {
        let oid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let note = self
            .note_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if note.user_id != uid {
            return Err(AppError::Forbidden("Not your note".into()));
        }

        let history = self.note_content_history_repo.find_by_note_id(&oid).await?;
        let entries = history
            .map(|h| h.histories)
            .unwrap_or_default()
            .into_iter()
            .map(|e| ContentHistoryEntryRes {
                updated_user_id: e.updated_user_id.to_hex(),
                updated_time: e.updated_time.to_rfc3339(),
                content: e.content,
            })
            .collect();
        Ok(entries)
    }

    async fn save_history(&self, note_id: &ObjectId, user_id: &ObjectId, old_content: &str) -> Result<(), AppError> {
        if old_content.is_empty() {
            return Ok(());
        }

        let entry = EachHistory {
            updated_user_id: *user_id,
            updated_time: Utc::now(),
            content: old_content.to_string(),
        };

        let existing = self.note_content_history_repo.find_by_note_id(note_id).await?;

        if let Some(mut h) = existing {
            h.histories.insert(0, entry);
            h.histories.truncate(10);
            self.note_content_history_repo.upsert_history(h).await?;
        } else {
            let history = NoteContentHistory {
                id: Some(*note_id),
                user_id: *user_id,
                histories: vec![entry],
            };
            self.note_content_history_repo.upsert_history(history).await?;
        }

        Ok(())
    }
}
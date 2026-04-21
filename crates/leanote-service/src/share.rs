use bson::oid::ObjectId;
use chrono::Utc;
use leanote_core::dto::note::NoteRes;
use leanote_core::dto::share::{SharedNoteRes, SharedNotebookRes, ShareInfoRes, ShareNoteReq, ShareNotebookReq};
use leanote_core::model::note::Note;
use leanote_core::model::note_content::NoteContent;
use leanote_core::model::share::{ShareNote, ShareNotebook};
use leanote_core::AppError;
use leanote_db::repo::{NoteContentRepo, NoteRepo, NotebookRepo, ShareNoteRepo, ShareNotebookRepo, UserRepo};

pub struct ShareService<N: NoteRepo, NB: NotebookRepo, NC: NoteContentRepo, SN: ShareNoteRepo, SNB: ShareNotebookRepo, U: UserRepo> {
    note_repo: N,
    notebook_repo: NB,
    note_content_repo: NC,
    share_note_repo: SN,
    share_notebook_repo: SNB,
    user_repo: U,
}

impl<N: NoteRepo, NB: NotebookRepo, NC: NoteContentRepo, SN: ShareNoteRepo, SNB: ShareNotebookRepo, U: UserRepo> ShareService<N, NB, NC, SN, SNB, U> {
    pub fn new(note_repo: N, notebook_repo: NB, note_content_repo: NC, share_note_repo: SN, share_notebook_repo: SNB, user_repo: U) -> Self {
        Self { note_repo, notebook_repo, note_content_repo, share_note_repo, share_notebook_repo, user_repo }
    }

    // --- Note sharing ---

    pub async fn share_note(&self, user_id: &str, req: ShareNoteReq) -> Result<ShareInfoRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nid = ObjectId::parse_str(&req.note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;

        let note = self.note_repo.find_by_id(&nid).await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if note.user_id != uid {
            return Err(AppError::Forbidden("Not your note".into()));
        }

        let to_user = self.user_repo.find_by_email(&req.to_email).await?
            .ok_or(AppError::NotFound("Target user not found".into()))?;

        if to_user.id.unwrap() == uid {
            return Err(AppError::BadRequest("Cannot share with yourself".into()));
        }

        let existing = self.share_note_repo.find_by_note_and_to_user(&nid, to_user.id.as_ref().unwrap()).await?;
        if existing.is_some() {
            return Err(AppError::Conflict("Note already shared with this user".into()));
        }

        let perm = if req.perm == 1 { 1 } else { 0 };

        let share = ShareNote {
            id: None,
            note_id: nid,
            user_id: uid,
            to_user_id: to_user.id.unwrap(),
            perm,
            created_at: Utc::now(),
        };

        let saved = self.share_note_repo.insert(share).await?;

        Ok(ShareInfoRes {
            id: saved.id.unwrap().to_hex(),
            note_id: Some(saved.note_id.to_hex()),
            notebook_id: None,
            from_user_id: saved.user_id.to_hex(),
            from_username: String::new(),
            perm: saved.perm,
            created_at: saved.created_at.to_rfc3339(),
        })
    }

    pub async fn list_shared_notes(&self, user_id: &str) -> Result<Vec<SharedNoteRes>, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let shares = self.share_note_repo.find_by_to_user(&uid).await?;

        let mut result = Vec::new();
        for share in &shares {
            let note = match self.note_repo.find_by_id(&share.note_id).await? {
                Some(n) => n,
                None => continue,
            };

            let from_username = self.user_repo.find_by_id(&share.user_id).await
                .ok()
                .flatten()
                .map(|u| u.username.clone())
                .unwrap_or_default();

            result.push(SharedNoteRes {
                id: share.id.unwrap().to_hex(),
                title: note.title,
                notebook_id: note.notebook_id.to_hex(),
                from_user_id: share.user_id.to_hex(),
                from_username,
                perm: share.perm,
                updated_at: note.updated_at.to_rfc3339(),
            });
        }
        Ok(result)
    }

    pub async fn delete_share(&self, share_id: &str, user_id: &str) -> Result<(), AppError> {
        let sid = ObjectId::parse_str(share_id).map_err(|_| AppError::BadRequest("Invalid share id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let share = self.share_note_repo.find_by_id(&sid).await?
            .ok_or(AppError::NotFound("Share not found".into()))?;
        if share.user_id != uid && share.to_user_id != uid {
            return Err(AppError::Forbidden("Not authorized to delete this share".into()));
        }
        self.share_note_repo.delete(&sid).await
    }

    pub async fn get_shared_note(&self, note_id: &str, user_id: &str) -> Result<leanote_core::dto::note::NoteRes, AppError> {
        let nid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let note = self.note_repo.find_by_id(&nid).await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if note.user_id != uid {
            self.share_note_repo.find_by_note_and_to_user(&nid, &uid).await?
                .ok_or(AppError::Forbidden("You don't have access to this note".into()))?;
        }

        let content = self.note_content_repo
            .find_by_note_id(&nid)
            .await
            .ok()
            .flatten()
            .map(|c| c.content);

        Ok(leanote_core::dto::note::NoteRes {
            id: note.id.unwrap().to_hex(),
            notebook_id: note.notebook_id.to_hex(),
            title: note.title,
            is_blog: note.is_blog,
            is_top: note.is_top,
            usn: note.usn,
            tags: note.tags,
            content,
            created_at: note.created_at.to_rfc3339(),
            updated_at: note.updated_at.to_rfc3339(),
        })
    }

    // --- Notebook sharing ---

    pub async fn share_notebook(&self, user_id: &str, req: ShareNotebookReq) -> Result<ShareInfoRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nb_id = ObjectId::parse_str(&req.notebook_id).map_err(|_| AppError::BadRequest("Invalid notebook id".into()))?;

        let notebook = self.notebook_repo.find_by_id(&nb_id).await?
            .ok_or(AppError::NotFound("Notebook not found".into()))?;

        if notebook.user_id != uid {
            return Err(AppError::Forbidden("Not your notebook".into()));
        }

        let to_user = self.user_repo.find_by_email(&req.to_email).await?
            .ok_or(AppError::NotFound("Target user not found".into()))?;

        if to_user.id.unwrap() == uid {
            return Err(AppError::BadRequest("Cannot share with yourself".into()));
        }

        let existing = self.share_notebook_repo.find_by_notebook_and_to_user(&nb_id, to_user.id.as_ref().unwrap()).await?;
        if existing.is_some() {
            return Err(AppError::Conflict("Notebook already shared with this user".into()));
        }

        let perm = if req.perm == 1 { 1 } else { 0 };

        let share = ShareNotebook {
            id: None,
            notebook_id: nb_id,
            user_id: uid,
            to_user_id: to_user.id.unwrap(),
            perm,
            created_at: Utc::now(),
        };

        let saved = self.share_notebook_repo.insert(share).await?;

        Ok(ShareInfoRes {
            id: saved.id.unwrap().to_hex(),
            note_id: None,
            notebook_id: Some(saved.notebook_id.to_hex()),
            from_user_id: saved.user_id.to_hex(),
            from_username: String::new(),
            perm: saved.perm,
            created_at: saved.created_at.to_rfc3339(),
        })
    }

    pub async fn list_shared_notebooks(&self, user_id: &str) -> Result<Vec<SharedNotebookRes>, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let shares = self.share_notebook_repo.find_by_to_user(&uid).await?;

        let mut result = Vec::new();
        for share in &shares {
            let notebook = match self.notebook_repo.find_by_id(&share.notebook_id).await? {
                Some(nb) => nb,
                None => continue,
            };

            let from_username = self.user_repo.find_by_id(&share.user_id).await
                .ok()
                .flatten()
                .map(|u| u.username.clone())
                .unwrap_or_default();

            result.push(SharedNotebookRes {
                id: share.id.unwrap().to_hex(),
                title: notebook.title,
                parent_id: notebook.parent_id.map(|id| id.to_hex()),
                from_user_id: share.user_id.to_hex(),
                from_username,
                perm: share.perm,
                created_at: share.created_at.to_rfc3339(),
            });
        }
        Ok(result)
    }

    pub async fn list_notebook_share_users(&self, user_id: &str, notebook_id: &str) -> Result<Vec<ShareInfoRes>, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nb_id = ObjectId::parse_str(notebook_id).map_err(|_| AppError::BadRequest("Invalid notebook id".into()))?;

        let notebook = self.notebook_repo.find_by_id(&nb_id).await?
            .ok_or(AppError::NotFound("Notebook not found".into()))?;

        if notebook.user_id != uid {
            return Err(AppError::Forbidden("Not your notebook".into()));
        }

        let shares = self.share_notebook_repo.find_by_notebook(&nb_id).await?;
        let mut result = Vec::new();
        for share in &shares {
            let to_username = self.user_repo.find_by_id(&share.to_user_id).await
                .ok()
                .flatten()
                .map(|u| u.username.clone())
                .unwrap_or_default();

            result.push(ShareInfoRes {
                id: share.id.unwrap().to_hex(),
                note_id: None,
                notebook_id: Some(share.notebook_id.to_hex()),
                from_user_id: share.user_id.to_hex(),
                from_username: to_username,
                perm: share.perm,
                created_at: share.created_at.to_rfc3339(),
            });
        }
        Ok(result)
    }

    pub async fn update_notebook_share_perm(&self, share_id: &str, perm: i32) -> Result<(), AppError> {
        let sid = ObjectId::parse_str(share_id).map_err(|_| AppError::BadRequest("Invalid share id".into()))?;
        let perm = if perm == 1 { 1 } else { 0 };
        self.share_notebook_repo.update_perm(&sid, perm).await
    }

    pub async fn delete_notebook_share(&self, share_id: &str, user_id: &str) -> Result<(), AppError> {
        let sid = ObjectId::parse_str(share_id).map_err(|_| AppError::BadRequest("Invalid share id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let share = self.share_notebook_repo.find_by_id(&sid).await?
            .ok_or(AppError::NotFound("Share not found".into()))?;
        if share.user_id != uid && share.to_user_id != uid {
            return Err(AppError::Forbidden("Not authorized to delete this share".into()));
        }
        self.share_notebook_repo.delete(&sid).await
    }

    pub async fn copy_shared_note(&self, user_id: &str, note_id: &str, notebook_id: &str, from_user_id: &str) -> Result<NoteRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let target_nb = ObjectId::parse_str(notebook_id).map_err(|_| AppError::BadRequest("Invalid notebook id".into()))?;
        let _from_uid = ObjectId::parse_str(from_user_id).map_err(|_| AppError::BadRequest("Invalid from user id".into()))?;

        let notebook = self.notebook_repo.find_by_id(&target_nb).await?
            .ok_or(AppError::NotFound("Target notebook not found".into()))?;
        if notebook.user_id != uid {
            return Err(AppError::Forbidden("Not your notebook".into()));
        }

        let note = self.note_repo.find_by_id(&nid).await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if note.user_id != uid {
            self.share_note_repo.find_by_note_and_to_user(&nid, &uid).await?
                .ok_or(AppError::Forbidden("You don't have access to this note".into()))?;
        }

        let content = self.note_content_repo
            .find_by_note_id(&nid)
            .await
            .ok()
            .flatten()
            .map(|c| c.content)
            .unwrap_or_default();

        let usn = self.user_repo.inc_usn(&uid).await?;
        let now = Utc::now();

        let new_note = Note {
            id: None,
            user_id: uid,
            notebook_id: target_nb,
            title: note.title,
            is_blog: false,
            is_top: false,
            is_deleted: false,
            url_title: None,
            desc: None,
            tags: note.tags,
            read_num: 0,
            like_num: 0,
            comment_num: 0,
            public_time: Some(now),
            created_at: now,
            updated_at: now,
            usn,
        };

        let saved_note = self.note_repo.insert(new_note).await?;
        let note_id = saved_note.id.unwrap();

        let nc = NoteContent {
            id: None,
            note_id,
            content,
            created_at: now,
            updated_at: now,
        };
        self.note_content_repo.insert(nc).await?;

        let response_content = self.note_content_repo
            .find_by_note_id(&note_id)
            .await
            .ok()
            .flatten()
            .map(|c| c.content);

        Ok(NoteRes {
            id: note_id.to_hex(),
            notebook_id: saved_note.notebook_id.to_hex(),
            title: saved_note.title,
            is_blog: saved_note.is_blog,
            is_top: saved_note.is_top,
            usn: saved_note.usn,
            tags: saved_note.tags,
            content: response_content,
            created_at: saved_note.created_at.to_rfc3339(),
            updated_at: saved_note.updated_at.to_rfc3339(),
        })
    }
}
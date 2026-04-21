use bson::oid::ObjectId;
use chrono::Utc;
use leanote_core::dto::share::{SharedNoteRes, ShareInfoRes, ShareNoteReq};
use leanote_core::model::share::ShareNote;
use leanote_core::AppError;
use leanote_db::repo::{NoteContentRepo, NoteRepo, ShareNoteRepo, UserRepo};

pub struct ShareService<N: NoteRepo, NC: NoteContentRepo, SN: ShareNoteRepo, U: UserRepo> {
    note_repo: N,
    note_content_repo: NC,
    share_note_repo: SN,
    user_repo: U,
}

impl<N: NoteRepo, NC: NoteContentRepo, SN: ShareNoteRepo, U: UserRepo> ShareService<N, NC, SN, U> {
    pub fn new(note_repo: N, note_content_repo: NC, share_note_repo: SN, user_repo: U) -> Self {
        Self { note_repo, note_content_repo, share_note_repo, user_repo }
    }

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

    pub async fn delete_share(&self, share_id: &str, _user_id: &str) -> Result<(), AppError> {
        let sid = ObjectId::parse_str(share_id).map_err(|_| AppError::BadRequest("Invalid share id".into()))?;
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
}
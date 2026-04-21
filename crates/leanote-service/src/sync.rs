use bson::oid::ObjectId;
use leanote_core::dto::sync::{SyncNoteRes, SyncNotebookRes, SyncRes, SyncTagRes};
use leanote_core::AppError;
use leanote_db::repo::{NoteContentRepo, NoteRepo, NotebookRepo, TagRepo, UserRepo};

const DEFAULT_SYNC_LIMIT: u32 = 100;

pub struct SyncService<U: UserRepo, NB: NotebookRepo, N: NoteRepo, NC: NoteContentRepo, T: TagRepo> {
    user_repo: U,
    notebook_repo: NB,
    note_repo: N,
    note_content_repo: NC,
    tag_repo: T,
}

impl<U: UserRepo, NB: NotebookRepo, N: NoteRepo, NC: NoteContentRepo, T: TagRepo> SyncService<U, NB, N, NC, T> {
    pub fn new(user_repo: U, notebook_repo: NB, note_repo: N, note_content_repo: NC, tag_repo: T) -> Self {
        Self { user_repo, notebook_repo, note_repo, note_content_repo, tag_repo }
    }

    pub async fn sync(&self, user_id: &str, after_usn: i64, limit: Option<u32>) -> Result<SyncRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let limit = limit.unwrap_or(DEFAULT_SYNC_LIMIT).min(500);

        let notebooks = self.notebook_repo.find_sync_by_user(&uid, after_usn, limit).await?;
        let notes = self.note_repo.find_sync_by_user(&uid, after_usn, limit).await?;
        let tags = self.tag_repo.find_sync_by_user(&uid, after_usn, limit).await?;

        let user = self.user_repo.find_by_id(&uid).await?
            .ok_or(AppError::NotFound("User not found".into()))?;

        let notebook_res: Vec<SyncNotebookRes> = notebooks.into_iter().map(|nb| SyncNotebookRes {
            id: nb.id.unwrap().to_hex(),
            parent_id: nb.parent_id.map(|id| id.to_hex()),
            title: nb.title,
            seq: nb.seq,
            usn: nb.usn,
            is_deleted: nb.is_deleted,
            created_at: nb.created_at.to_rfc3339(),
            updated_at: nb.updated_at.to_rfc3339(),
        }).collect();

        let mut note_res = Vec::new();
        for n in &notes {
            note_res.push(SyncNoteRes {
                id: n.id.unwrap().to_hex(),
                notebook_id: n.notebook_id.to_hex(),
                title: n.title.clone(),
                is_blog: n.is_blog,
                is_top: n.is_top,
                tags: n.tags.clone(),
                usn: n.usn,
                is_deleted: n.is_deleted,
                created_at: n.created_at.to_rfc3339(),
                updated_at: n.updated_at.to_rfc3339(),
            });
        }

        let tag_res: Vec<SyncTagRes> = tags.into_iter().map(|t| SyncTagRes {
            id: t.id.unwrap().to_hex(),
            name: t.name,
            count: t.count,
            usn: t.usn,
            is_deleted: t.is_deleted,
            created_at: t.created_at.to_rfc3339(),
        }).collect();

        Ok(SyncRes {
            notebooks: notebook_res,
            notes: note_res,
            tags: tag_res,
            last_usn: user.last_usn,
        })
    }

    pub async fn get_usn(&self, user_id: &str) -> Result<i64, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let user = self.user_repo.find_by_id(&uid).await?
            .ok_or(AppError::NotFound("User not found".into()))?;
        Ok(user.last_usn)
    }

    pub async fn next_usn(&self, user_id: &str) -> Result<i64, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        self.user_repo.inc_usn(&uid).await
    }
}
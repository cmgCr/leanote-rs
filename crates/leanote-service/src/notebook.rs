use bson::oid::ObjectId;
use leanote_core::dto::notebook::{CreateNotebookReq, NotebookRes, UpdateNotebookReq};
use leanote_core::model::notebook::Notebook;
use leanote_core::AppError;
use leanote_db::repo::{NotebookRepo, NoteRepo};
use chrono::Utc;

pub struct NotebookService<NB: NotebookRepo, N: NoteRepo> {
    notebook_repo: NB,
    note_repo: N,
}

impl<NB: NotebookRepo, N: NoteRepo> NotebookService<NB, N> {
    pub fn new(notebook_repo: NB, note_repo: N) -> Self {
        Self { notebook_repo, note_repo }
    }

    pub async fn list(&self, user_id: &str) -> Result<Vec<NotebookRes>, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let notebooks = self.notebook_repo.find_by_user(&uid).await?;
        let mut result = Vec::new();
        for nb in notebooks {
            let note_count = self.note_repo.count_by_notebook(nb.id.as_ref().unwrap()).await.unwrap_or(0) as i32;
            result.push(NotebookRes {
                id: nb.id.unwrap().to_hex(),
                title: nb.title,
                parent_id: nb.parent_id.map(|id| id.to_hex()),
                seq: nb.seq,
                note_count,
                created_at: nb.created_at.to_rfc3339(),
                updated_at: nb.updated_at.to_rfc3339(),
            });
        }
        Ok(result)
    }

    pub async fn create(&self, user_id: &str, req: CreateNotebookReq) -> Result<NotebookRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let parent_id = req
            .parent_id
            .map(|p| ObjectId::parse_str(&p))
            .transpose()
            .map_err(|_| AppError::BadRequest("Invalid parent_id".into()))?;

        let now = Utc::now();
        let notebook = Notebook {
            id: None,
            user_id: uid,
            parent_id,
            title: req.title,
            seq: 0,
            is_deleted: false,
            created_at: now,
            updated_at: now,
            usn: 0,
        };

        let nb = self.notebook_repo.insert(notebook).await?;
        Ok(NotebookRes {
            id: nb.id.unwrap().to_hex(),
            title: nb.title,
            parent_id: nb.parent_id.map(|id| id.to_hex()),
            seq: nb.seq,
            note_count: 0,
            created_at: nb.created_at.to_rfc3339(),
            updated_at: nb.updated_at.to_rfc3339(),
        })
    }

    pub async fn update(&self, notebook_id: &str, req: UpdateNotebookReq) -> Result<NotebookRes, AppError> {
        let oid = ObjectId::parse_str(notebook_id).map_err(|_| AppError::BadRequest("Invalid notebook id".into()))?;
        let mut nb = self
            .notebook_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Notebook not found".into()))?;

        if let Some(title) = req.title {
            nb.title = title;
        }
        if let Some(parent_id_str) = req.parent_id {
            nb.parent_id = Some(
                ObjectId::parse_str(&parent_id_str)
                    .map_err(|_| AppError::BadRequest("Invalid parent_id".into()))?,
            );
        }
        if let Some(seq) = req.seq {
            nb.seq = seq;
        }
        nb.updated_at = Utc::now();

        let note_count = self.note_repo.count_by_notebook(&oid).await.unwrap_or(0) as i32;
        let nb = self.notebook_repo.update(nb).await?;
        Ok(NotebookRes {
            id: nb.id.unwrap().to_hex(),
            title: nb.title,
            parent_id: nb.parent_id.map(|id| id.to_hex()),
            seq: nb.seq,
            note_count,
            created_at: nb.created_at.to_rfc3339(),
            updated_at: nb.updated_at.to_rfc3339(),
        })
    }

    pub async fn delete(&self, notebook_id: &str) -> Result<(), AppError> {
        let oid = ObjectId::parse_str(notebook_id).map_err(|_| AppError::BadRequest("Invalid notebook id".into()))?;
        self.notebook_repo.delete(&oid).await
    }
}
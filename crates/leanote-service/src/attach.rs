use std::path::PathBuf;

use bson::oid::ObjectId;
use chrono::Utc;
use leanote_core::dto::file::AttachInfoRes;
use leanote_core::model::file::AttachInfo;
use leanote_core::AppError;
use leanote_db::repo::{AttachRepo, NoteRepo};

pub struct AttachService<A: AttachRepo, N: NoteRepo> {
    attach_repo: A,
    note_repo: N,
    upload_dir: PathBuf,
    max_attach_size_bytes: u64,
}

impl<A: AttachRepo, N: NoteRepo> AttachService<A, N> {
    pub fn new(attach_repo: A, note_repo: N, upload_dir: PathBuf, max_attach_size_bytes: u64) -> Self {
        Self {
            attach_repo,
            note_repo,
            upload_dir,
            max_attach_size_bytes,
        }
    }

    pub async fn upload_attach(
        &self,
        user_id: &str,
        note_id: &str,
        original_name: &str,
        mime_type: &str,
        data: &[u8],
    ) -> Result<AttachInfoRes, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nid = ObjectId::parse_str(note_id)
            .map_err(|_| AppError::BadRequest("Invalid note id".into()))?;

        let note = self
            .note_repo
            .find_by_id(&nid)
            .await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if note.user_id != uid {
            return Err(AppError::Forbidden("Not your note".into()));
        }

        let size = data.len() as u64;
        if size > self.max_attach_size_bytes {
            return Err(AppError::PayloadTooLarge(format!(
                "Attachment exceeds maximum size of {} bytes",
                self.max_attach_size_bytes
            )));
        }

        let extension = Self::get_extension(original_name);

        let attach_id = ObjectId::new();
        let attach_id_hex = attach_id.to_hex();
        let user_id_hex = uid.to_hex();

        let relative_path = format!("{}/attachs/{}.{}", user_id_hex, attach_id_hex, if extension.is_empty() { "bin".to_string() } else { extension.clone() });
        let full_path = self.upload_dir.join(&relative_path);

        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to create upload directory: {}", e)))?;
        }

        tokio::fs::write(&full_path, data)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to write file: {}", e)))?;

        let now = Utc::now();
        let attach = AttachInfo {
            id: Some(attach_id),
            user_id: uid,
            note_id: nid,
            name: format!("{}.{}", attach_id_hex, if extension.is_empty() { "bin".to_string() } else { extension.clone() }),
            title: original_name.to_string(),
            size: size as i64,
            mime_type: mime_type.to_string(),
            path: relative_path,
            is_deleted: false,
            created_at: now,
        };

        let saved = self.attach_repo.insert(attach).await?;
        Ok(Self::to_res(&saved))
    }

    pub async fn list_attachs(&self, user_id: &str, note_id: &str) -> Result<Vec<AttachInfoRes>, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let nid = ObjectId::parse_str(note_id)
            .map_err(|_| AppError::BadRequest("Invalid note id".into()))?;

        let note = self
            .note_repo
            .find_by_id(&nid)
            .await?
            .ok_or(AppError::NotFound("Note not found".into()))?;

        if note.user_id != uid {
            return Err(AppError::Forbidden("Not your note".into()));
        }

        let attachs = self.attach_repo.find_by_note(&nid).await?;
        Ok(attachs.iter().map(Self::to_res).collect())
    }

    pub async fn download_attach(
        &self,
        user_id: &str,
        attach_id: &str,
    ) -> Result<(Vec<u8>, String, String), AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let oid = ObjectId::parse_str(attach_id)
            .map_err(|_| AppError::BadRequest("Invalid attach id".into()))?;

        let attach = self
            .attach_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Attachment not found".into()))?;

        if attach.user_id != uid {
            return Err(AppError::Forbidden("Not your attachment".into()));
        }

        let full_path = self.upload_dir.join(&attach.path);
        let data = tokio::fs::read(&full_path)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to read file: {}", e)))?;

        Ok((data, attach.mime_type, attach.title))
    }

    pub async fn delete_attach(&self, user_id: &str, attach_id: &str) -> Result<(), AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let oid = ObjectId::parse_str(attach_id)
            .map_err(|_| AppError::BadRequest("Invalid attach id".into()))?;

        let attach = self
            .attach_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Attachment not found".into()))?;

        if attach.user_id != uid {
            return Err(AppError::Forbidden("Not your attachment".into()));
        }

        self.attach_repo.soft_delete(&oid).await?;

        let full_path = self.upload_dir.join(&attach.path);
        let _ = tokio::fs::remove_file(&full_path).await;

        Ok(())
    }

    fn get_extension(filename: &str) -> String {
        std::path::Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
    }

    fn to_res(a: &AttachInfo) -> AttachInfoRes {
        AttachInfoRes {
            id: a.id.unwrap().to_hex(),
            note_id: a.note_id.to_hex(),
            title: a.title.clone(),
            size: a.size,
            mime_type: a.mime_type.clone(),
            created_at: a.created_at.to_rfc3339(),
        }
    }
}
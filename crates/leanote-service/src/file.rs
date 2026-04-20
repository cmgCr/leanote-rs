use std::path::{Path, PathBuf};

use bson::oid::ObjectId;
use chrono::Utc;
use leanote_core::dto::file::{FileInfoRes, ListImagesReq};
use leanote_core::model::file::FileInfo;
use leanote_core::AppError;
use leanote_db::repo::FileRepo;

const ALLOWED_IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "webp"];
const DEFAULT_PAGE_SIZE: u32 = 12;

pub struct FileService<R: FileRepo> {
    file_repo: R,
    upload_dir: PathBuf,
    max_image_size_bytes: u64,
}

impl<R: FileRepo> FileService<R> {
    pub fn new(file_repo: R, upload_dir: PathBuf, max_image_size_bytes: u64) -> Self {
        Self {
            file_repo,
            upload_dir,
            max_image_size_bytes,
        }
    }

    pub async fn upload_image(
        &self,
        user_id: &str,
        original_name: &str,
        mime_type: &str,
        data: &[u8],
    ) -> Result<FileInfoRes, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let size = data.len() as u64;
        if size > self.max_image_size_bytes {
            return Err(AppError::PayloadTooLarge(format!(
                "Image exceeds maximum size of {} bytes",
                self.max_image_size_bytes
            )));
        }

        let extension = Self::get_extension(original_name);
        if !Self::is_allowed_image_ext(&extension) {
            return Err(AppError::UnsupportedMediaType(format!(
                "Image type '{}' is not allowed",
                extension
            )));
        }

        let file_id = ObjectId::new();
        let file_id_hex = file_id.to_hex();
        let user_id_hex = uid.to_hex();

        let relative_path = format!("{}/images/{}.{}", user_id_hex, file_id_hex, extension);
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
        let file_info = FileInfo {
            id: Some(file_id),
            user_id: uid,
            name: format!("{}.{}", file_id_hex, extension),
            title: original_name.to_string(),
            size: size as i64,
            mime_type: mime_type.to_string(),
            path: relative_path,
            is_deleted: false,
            created_at: now,
        };

        let saved = self.file_repo.insert(file_info).await?;
        Ok(Self::to_res(&saved))
    }

    pub async fn get_image(&self, user_id: &str, file_id: &str) -> Result<(Vec<u8>, String, String), AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let oid = ObjectId::parse_str(file_id)
            .map_err(|_| AppError::BadRequest("Invalid file id".into()))?;

        let file_info = self
            .file_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("File not found".into()))?;

        if file_info.user_id != uid {
            return Err(AppError::Forbidden("Not your file".into()));
        }

        let full_path = self.upload_dir.join(&file_info.path);
        let data = tokio::fs::read(&full_path)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to read file: {}", e)))?;

        Ok((data, file_info.mime_type, file_info.title))
    }

    pub async fn list_images(
        &self,
        user_id: &str,
        req: ListImagesReq,
    ) -> Result<Vec<FileInfoRes>, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let page = req.page.unwrap_or(1).max(1);
        let limit = req.limit.unwrap_or(DEFAULT_PAGE_SIZE).min(100);

        let files = self.file_repo.find_by_user(&uid, page, limit).await?;
        Ok(files.iter().map(Self::to_res).collect())
    }

    pub async fn delete_image(&self, user_id: &str, file_id: &str) -> Result<(), AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let oid = ObjectId::parse_str(file_id)
            .map_err(|_| AppError::BadRequest("Invalid file id".into()))?;

        let file_info = self
            .file_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("File not found".into()))?;

        if file_info.user_id != uid {
            return Err(AppError::Forbidden("Not your file".into()));
        }

        self.file_repo.soft_delete(&oid).await?;

        let full_path = self.upload_dir.join(&file_info.path);
        let _ = tokio::fs::remove_file(&full_path).await;

        Ok(())
    }

    fn get_extension(filename: &str) -> String {
        Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
    }

    fn is_allowed_image_ext(ext: &str) -> bool {
        ALLOWED_IMAGE_EXTENSIONS.contains(&ext)
    }

    fn to_res(f: &FileInfo) -> FileInfoRes {
        FileInfoRes {
            id: f.id.unwrap().to_hex(),
            title: f.title.clone(),
            size: f.size,
            mime_type: f.mime_type.clone(),
            created_at: f.created_at.to_rfc3339(),
        }
    }
}
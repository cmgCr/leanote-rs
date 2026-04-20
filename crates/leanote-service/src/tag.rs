use bson::oid::ObjectId;
use leanote_core::AppError;
use leanote_core::model::tag::Tag;
use leanote_db::repo::TagRepo;
use chrono::Utc;

pub struct TagService<R: TagRepo> {
    tag_repo: R,
}

impl<R: TagRepo> TagService<R> {
    pub fn new(tag_repo: R) -> Self {
        Self { tag_repo }
    }

    pub async fn list(&self, user_id: &str) -> Result<Vec<Tag>, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        self.tag_repo.find_by_user(&uid).await
    }

    pub async fn create(&self, user_id: &str, name: String) -> Result<Tag, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        if let Some(existing) = self.tag_repo.find_by_name(&uid, &name).await? {
            self.tag_repo.inc_count(existing.id.as_ref().unwrap(), 1).await?;
            let mut updated = existing;
            updated.count += 1;
            return Ok(updated);
        }

        let now = Utc::now();
        let tag = Tag {
            id: None,
            user_id: uid,
            name,
            count: 1,
            created_at: now,
        };

        self.tag_repo.insert(tag).await
    }

    pub async fn delete(&self, user_id: &str, tag_id: &str) -> Result<(), AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let oid = ObjectId::parse_str(tag_id)
            .map_err(|_| AppError::BadRequest("Invalid tag id".into()))?;

        let tag = self
            .tag_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("Tag not found".into()))?;

        if tag.user_id != uid {
            return Err(AppError::Forbidden("Not your tag".into()));
        }

        self.tag_repo.delete(&oid).await
    }
}
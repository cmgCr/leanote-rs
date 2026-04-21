use bson::oid::ObjectId;
use leanote_core::dto::tag::TagRes;
use leanote_core::AppError;
use leanote_core::model::tag::Tag;
use leanote_db::repo::{TagRepo, UserRepo};
use chrono::Utc;

pub struct TagService<T: TagRepo, U: UserRepo> {
    tag_repo: T,
    user_repo: U,
}

impl<T: TagRepo, U: UserRepo> TagService<T, U> {
    pub fn new(tag_repo: T, user_repo: U) -> Self {
        Self { tag_repo, user_repo }
    }

    pub async fn list(&self, user_id: &str) -> Result<Vec<TagRes>, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let tags = self.tag_repo.find_by_user(&uid).await?;
        Ok(tags.iter().map(tag_to_res).collect())
    }

    pub async fn create(&self, user_id: &str, name: String) -> Result<TagRes, AppError> {
        let uid = ObjectId::parse_str(user_id)
            .map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        if let Some(existing) = self.tag_repo.find_by_name(&uid, &name).await? {
            self.tag_repo.inc_count(existing.id.as_ref().unwrap(), 1).await?;
            let usn = self.user_repo.inc_usn(&uid).await?;
            let mut updated = existing;
            updated.count += 1;
            updated.usn = usn;
            return Ok(tag_to_res(&updated));
        }

        let usn = self.user_repo.inc_usn(&uid).await?;
        let now = Utc::now();
        let tag = Tag {
            id: None,
            user_id: uid,
            name,
            count: 1,
            usn,
            is_deleted: false,
            created_at: now,
        };

        let tag = self.tag_repo.insert(tag).await?;
        Ok(tag_to_res(&tag))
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

fn tag_to_res(tag: &Tag) -> TagRes {
    TagRes {
        id: tag.id.unwrap().to_hex(),
        name: tag.name.clone(),
        count: tag.count,
        usn: tag.usn,
        created_at: tag.created_at.to_rfc3339(),
    }
}
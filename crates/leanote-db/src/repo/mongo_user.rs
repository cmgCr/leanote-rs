use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::user::User;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::UserRepo;

pub struct MongoUserRepo {
    col: Collection<User>,
}

impl MongoUserRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("users"),
        }
    }
}

#[async_trait]
impl UserRepo for MongoUserRepo {
    async fn find_by_id(&self, id: &ObjectId) -> Result<Option<User>, AppError> {
        self.col
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        self.col
            .find_one(doc! { "email": email })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
        self.col
            .find_one(doc! { "username": username })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut user: User) -> Result<User, AppError> {
        user.id = Some(ObjectId::new());
        self.col
            .insert_one(&user)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(user)
    }

    async fn update(&self, user: User) -> Result<User, AppError> {
        let id = user.id.ok_or(AppError::BadRequest("User has no id".into()))?;
        self.col
            .replace_one(doc! { "_id": id }, &user)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(user)
    }

    async fn delete(&self, id: &ObjectId) -> Result<(), AppError> {
        self.col
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn inc_usn(&self, user_id: &ObjectId) -> Result<i64, AppError> {
        let mut options = mongodb::options::FindOneAndUpdateOptions::default();
        options.return_document = Some(mongodb::options::ReturnDocument::After);
        let result = self.col
            .find_one_and_update(
                doc! { "_id": user_id },
                doc! { "$inc": { "last_usn": 1 } },
            )
            .with_options(options)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let user = result.ok_or(AppError::NotFound("User not found".into()))?;
        Ok(user.last_usn)
    }

    async fn update_logo(&self, user_id: &ObjectId, logo: &str) -> Result<(), AppError> {
        self.col
            .update_one(
                doc! { "_id": user_id },
                doc! { "$set": { "logo": logo } },
            )
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn list(&self, skip: u32, limit: u32) -> Result<Vec<User>, AppError> {
        let mut cursor = self.col
            .find(doc! {})
            .skip(skip as u64)
            .limit(limit as i64)
            .sort(doc! { "created_at": -1 })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut result = Vec::new();
        while cursor.advance().await.map_err(|e| AppError::Internal(e.to_string()))? {
            let user = cursor.deserialize_current().map_err(|e| AppError::Internal(e.to_string()))?;
            result.push(user);
        }
        Ok(result)
    }

    async fn count(&self) -> Result<u64, AppError> {
        self.col
            .count_documents(doc! {})
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn update_status(&self, user_id: &ObjectId, status: &str) -> Result<(), AppError> {
        self.col
            .update_one(
                doc! { "_id": user_id },
                doc! { "$set": { "status": status } },
            )
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn update_role(&self, user_id: &ObjectId, role: &str) -> Result<(), AppError> {
        self.col
            .update_one(
                doc! { "_id": user_id },
                doc! { "$set": { "role": role } },
            )
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }
}
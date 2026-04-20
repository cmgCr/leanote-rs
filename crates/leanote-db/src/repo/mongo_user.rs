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
}
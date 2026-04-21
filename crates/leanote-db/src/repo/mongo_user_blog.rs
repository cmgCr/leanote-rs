use async_trait::async_trait;
use bson::{doc, oid::ObjectId};
use leanote_core::model::user_blog::UserBlog;
use leanote_core::AppError;
use mongodb::{Collection, Database};

use super::user_blog::UserBlogRepo;

pub struct MongoUserBlogRepo {
    col: Collection<UserBlog>,
}

impl MongoUserBlogRepo {
    pub fn new(db: &Database) -> Self {
        Self {
            col: db.collection("user_blogs"),
        }
    }
}

#[async_trait]
impl UserBlogRepo for MongoUserBlogRepo {
    async fn find_by_user_id(&self, user_id: &ObjectId) -> Result<Option<UserBlog>, AppError> {
        self.col
            .find_one(doc! { "user_id": user_id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn insert(&self, mut blog: UserBlog) -> Result<UserBlog, AppError> {
        blog.id = Some(ObjectId::new());
        self.col
            .insert_one(&blog)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(blog)
    }

    async fn update(&self, blog: UserBlog) -> Result<UserBlog, AppError> {
        let id = blog.id.ok_or(AppError::BadRequest("UserBlog has no id".into()))?;
        self.col
            .replace_one(doc! { "_id": id }, &blog)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(blog)
    }
}
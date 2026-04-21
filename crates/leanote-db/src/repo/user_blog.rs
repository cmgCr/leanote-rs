use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::user_blog::UserBlog;
use leanote_core::AppResult;

#[async_trait]
pub trait UserBlogRepo: Send + Sync {
    async fn find_by_user_id(&self, user_id: &ObjectId) -> AppResult<Option<UserBlog>>;
    async fn insert(&self, blog: UserBlog) -> AppResult<UserBlog>;
    async fn update(&self, blog: UserBlog) -> AppResult<UserBlog>;
}
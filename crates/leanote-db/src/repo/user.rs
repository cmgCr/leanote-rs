use async_trait::async_trait;
use bson::oid::ObjectId;
use leanote_core::model::user::User;
use leanote_core::AppResult;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<User>>;
    async fn find_by_email(&self, email: &str) -> AppResult<Option<User>>;
    async fn find_by_username(&self, username: &str) -> AppResult<Option<User>>;
    async fn list(&self, skip: u32, limit: u32) -> AppResult<Vec<User>>;
    async fn count(&self) -> AppResult<u64>;
    async fn insert(&self, user: User) -> AppResult<User>;
    async fn update(&self, user: User) -> AppResult<User>;
    async fn delete(&self, id: &ObjectId) -> AppResult<()>;
    async fn inc_usn(&self, user_id: &ObjectId) -> AppResult<i64>;
    async fn update_logo(&self, user_id: &ObjectId, logo: &str) -> AppResult<()>;
    async fn update_status(&self, user_id: &ObjectId, status: &str) -> AppResult<()>;
    async fn update_role(&self, user_id: &ObjectId, role: &str) -> AppResult<()>;
}
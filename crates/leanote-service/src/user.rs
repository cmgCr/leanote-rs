use bson::oid::ObjectId;
use leanote_core::dto::user::{UpdateUserReq, UserRes};
use leanote_core::model::user::User;
use leanote_core::AppError;
use leanote_db::repo::UserRepo;

pub struct UserService<R: UserRepo> {
    user_repo: R,
}

impl<R: UserRepo> UserService<R> {
    pub fn new(user_repo: R) -> Self {
        Self { user_repo }
    }

    fn to_res(user: &User) -> UserRes {
        UserRes {
            id: user.id.unwrap().to_hex(),
            username: user.username.clone(),
            email: user.email.clone(),
            logo: user.logo.clone(),
            role: format!("{:?}", user.role).to_lowercase(),
            created_at: user.created_at.to_rfc3339(),
        }
    }

    pub async fn get_user(&self, user_id: &str) -> Result<UserRes, AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let user = self
            .user_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("User not found".into()))?;

        Ok(Self::to_res(&user))
    }

    pub async fn update_user(&self, user_id: &str, req: UpdateUserReq) -> Result<UserRes, AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let mut user = self
            .user_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("User not found".into()))?;

        if let Some(username) = req.username {
            user.username = username;
        }
        if let Some(email) = req.email {
            user.email = email;
        }
        user.updated_at = chrono::Utc::now();

        let user = self.user_repo.update(user).await?;
        Ok(Self::to_res(&user))
    }

    pub async fn delete_user(&self, user_id: &str) -> Result<(), AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        self.user_repo.delete(&oid).await
    }

    pub async fn find_by_id(&self, user_id: &ObjectId) -> Result<Option<User>, AppError> {
        self.user_repo.find_by_id(user_id).await
    }

    pub async fn update_avatar(&self, user_id: &str, logo_path: &str) -> Result<UserRes, AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        self.user_repo.update_logo(&oid, logo_path).await?;
        let user = self
            .user_repo
            .find_by_id(&oid)
            .await?
            .ok_or(AppError::NotFound("User not found".into()))?;
        Ok(Self::to_res(&user))
    }
}
use bson::oid::ObjectId;
use leanote_core::dto::user::{AdminUpdateUserReq, AdminUserRes};
use leanote_core::AppError;
use leanote_db::repo::UserRepo;

const DEFAULT_PAGE_SIZE: u32 = 20;

pub struct AdminService<R: UserRepo> {
    user_repo: R,
}

impl<R: UserRepo> AdminService<R> {
    pub fn new(user_repo: R) -> Self {
        Self { user_repo }
    }

    pub async fn list_users(&self, page: u32, limit: u32) -> Result<(Vec<AdminUserRes>, u64), AppError> {
        let limit = limit.min(100).max(1);
        let skip = page.saturating_sub(1) * limit;
        let total = self.user_repo.count().await?;
        let users = self.user_repo.list(skip, limit).await?;
        let list = users.iter().map(Self::to_admin_res).collect();
        Ok((list, total))
    }

    pub async fn get_user(&self, user_id: &str) -> Result<AdminUserRes, AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let user = self.user_repo.find_by_id(&oid).await?
            .ok_or(AppError::NotFound("User not found".into()))?;
        Ok(Self::to_admin_res(&user))
    }

    pub async fn update_user(&self, user_id: &str, req: AdminUpdateUserReq) -> Result<AdminUserRes, AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        if let Some(status) = &req.status {
            self.user_repo.update_status(&oid, status).await?;
        }
        if let Some(role) = &req.role {
            self.user_repo.update_role(&oid, role).await?;
        }

        let user = self.user_repo.find_by_id(&oid).await?
            .ok_or(AppError::NotFound("User not found".into()))?;
        Ok(Self::to_admin_res(&user))
    }

    pub async fn delete_user(&self, user_id: &str) -> Result<(), AppError> {
        let oid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        self.user_repo.delete(&oid).await
    }

    fn to_admin_res(user: &leanote_core::model::user::User) -> AdminUserRes {
        AdminUserRes {
            id: user.id.unwrap().to_hex(),
            username: user.username.clone(),
            email: user.email.clone(),
            logo: user.logo.clone(),
            role: format!("{:?}", user.role).to_lowercase(),
            status: format!("{:?}", user.status).to_lowercase(),
            last_usn: user.last_usn,
            created_at: user.created_at.to_rfc3339(),
        }
    }

    pub fn default_page_size() -> u32 {
        DEFAULT_PAGE_SIZE
    }
}
use bson::oid::ObjectId;
use chrono::Utc;
use leanote_core::dto::user_blog::{BlogSettingsRes, UpdateBlogSettingsReq};
use leanote_core::model::user_blog::UserBlog;
use leanote_core::AppError;
use leanote_db::repo::UserBlogRepo;

pub struct BlogSettingsService<R: UserBlogRepo> {
    user_blog_repo: R,
}

impl<R: UserBlogRepo> BlogSettingsService<R> {
    pub fn new(user_blog_repo: R) -> Self {
        Self { user_blog_repo }
    }

    pub async fn get_settings(&self, user_id: &str) -> Result<BlogSettingsRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let blog = self.user_blog_repo.find_by_user_id(&uid).await?;

        let blog = blog.unwrap_or_else(|| UserBlog {
            id: None,
            user_id: uid,
            title: "My Blog".to_string(),
            subtitle: String::new(),
            logo: String::new(),
            can_comment: true,
            per_page_size: 10,
            sort_field: "PublicTime".to_string(),
            is_asc: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        });

        Ok(BlogSettingsRes {
            id: blog.id.unwrap_or_default().to_hex(),
            title: blog.title,
            subtitle: blog.subtitle,
            logo: blog.logo,
            can_comment: blog.can_comment,
            per_page_size: blog.per_page_size,
            sort_field: blog.sort_field,
            is_asc: blog.is_asc,
        })
    }

    pub async fn update_settings(&self, user_id: &str, req: UpdateBlogSettingsReq) -> Result<BlogSettingsRes, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let mut blog = self.user_blog_repo.find_by_user_id(&uid).await?.unwrap_or_else(|| UserBlog {
            id: None,
            user_id: uid,
            title: "My Blog".to_string(),
            subtitle: String::new(),
            logo: String::new(),
            can_comment: true,
            per_page_size: 10,
            sort_field: "PublicTime".to_string(),
            is_asc: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        });

        if let Some(title) = req.title {
            blog.title = title;
        }
        if let Some(subtitle) = req.subtitle {
            blog.subtitle = subtitle;
        }
        if let Some(logo) = req.logo {
            blog.logo = logo;
        }
        if let Some(can_comment) = req.can_comment {
            blog.can_comment = can_comment;
        }
        if let Some(per_page_size) = req.per_page_size {
            blog.per_page_size = per_page_size;
        }
        if let Some(sort_field) = req.sort_field {
            blog.sort_field = sort_field;
        }
        if let Some(is_asc) = req.is_asc {
            blog.is_asc = is_asc;
        }
        blog.updated_at = Utc::now();

        let blog = if blog.id.is_some() {
            self.user_blog_repo.update(blog).await?
        } else {
            self.user_blog_repo.insert(blog).await?
        };

        Ok(BlogSettingsRes {
            id: blog.id.unwrap().to_hex(),
            title: blog.title,
            subtitle: blog.subtitle,
            logo: blog.logo,
            can_comment: blog.can_comment,
            per_page_size: blog.per_page_size,
            sort_field: blog.sort_field,
            is_asc: blog.is_asc,
        })
    }
}
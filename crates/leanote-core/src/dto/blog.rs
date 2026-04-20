use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct BlogPostRes {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub url_title: Option<String>,
    pub desc: Option<String>,
    pub content: Option<String>,
    pub tags: Vec<String>,
    pub read_num: i32,
    pub like_num: i32,
    pub comment_num: i32,
    pub is_top: bool,
    pub public_time: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct BlogUserRes {
    pub user_id: String,
    pub username: String,
    pub blog_title: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentReq {
    pub content: String,
    #[serde(default)]
    pub to_comment_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CommentRes {
    pub id: String,
    pub note_id: String,
    pub user_id: String,
    pub username: String,
    pub content: String,
    pub to_comment_id: Option<String>,
    pub like_num: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct LikeRes {
    pub liked: bool,
    pub like_num: i32,
}

#[derive(Debug, Deserialize)]
pub struct ListBlogReq {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}
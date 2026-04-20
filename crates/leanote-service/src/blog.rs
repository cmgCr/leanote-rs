use bson::oid::ObjectId;
use chrono::Utc;
use leanote_core::dto::blog::{BlogPostRes, CommentRes, CreateCommentReq, LikeRes, ListBlogReq};
use leanote_core::model::blog::{BlogComment, BlogLike};
use leanote_core::AppError;
use leanote_db::repo::{BlogCommentRepo, BlogLikeRepo, NoteContentRepo, NoteRepo, UserRepo};

pub struct BlogService<N: NoteRepo, NC: NoteContentRepo, BC: BlogCommentRepo, BL: BlogLikeRepo, U: UserRepo> {
    note_repo: N,
    note_content_repo: NC,
    blog_comment_repo: BC,
    blog_like_repo: BL,
    user_repo: U,
}

impl<N: NoteRepo, NC: NoteContentRepo, BC: BlogCommentRepo, BL: BlogLikeRepo, U: UserRepo> BlogService<N, NC, BC, BL, U> {
    pub fn new(note_repo: N, note_content_repo: NC, blog_comment_repo: BC, blog_like_repo: BL, user_repo: U) -> Self {
        Self { note_repo, note_content_repo, blog_comment_repo, blog_like_repo, user_repo }
    }

    pub async fn list_blog_posts(&self, user_id: &str, req: ListBlogReq) -> Result<Vec<BlogPostRes>, AppError> {
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;
        let page = req.page.unwrap_or(0);
        let limit = req.limit.unwrap_or(20).min(100);
        let skip = page * limit;

        let notes = self.note_repo.find_blogs_by_user(&uid, skip, limit).await?;

        let mut result = Vec::new();
        for note in &notes {
            let content = self.note_content_repo
                .find_by_note_id(note.id.as_ref().unwrap())
                .await
                .ok()
                .flatten()
                .map(|c| c.content);

            result.push(self.note_to_blog_post(note, content));
        }
        Ok(result)
    }

    pub async fn get_blog_post(&self, note_id: &str) -> Result<BlogPostRes, AppError> {
        let oid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let note = self.note_repo.find_blog_by_id(&oid).await?
            .ok_or(AppError::NotFound("Blog post not found".into()))?;

        self.note_repo.inc_read_num(&oid).await?;

        let content = self.note_content_repo
            .find_by_note_id(&oid)
            .await
            .ok()
            .flatten()
            .map(|c| c.content);

        Ok(self.note_to_blog_post(&note, content))
    }

    pub async fn toggle_like(&self, note_id: &str, user_id: &str) -> Result<LikeRes, AppError> {
        let nid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let note = self.note_repo.find_blog_by_id(&nid).await?
            .ok_or(AppError::NotFound("Blog post not found".into()))?;

        let existing = self.blog_like_repo.find_by_note_and_user(&nid, &uid).await?;

        if existing.is_some() {
            self.blog_like_repo.delete(&nid, &uid).await?;
            self.note_repo.inc_like_num(&nid, -1).await?;
            Ok(LikeRes { liked: false, like_num: note.like_num.saturating_sub(1) })
        } else {
            let like = BlogLike {
                id: None,
                note_id: nid,
                user_id: uid,
                created_at: Utc::now(),
            };
            self.blog_like_repo.insert(like).await?;
            self.note_repo.inc_like_num(&nid, 1).await?;
            Ok(LikeRes { liked: true, like_num: note.like_num + 1 })
        }
    }

    pub async fn add_comment(&self, note_id: &str, user_id: &str, req: CreateCommentReq) -> Result<CommentRes, AppError> {
        let nid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let _note = self.note_repo.find_blog_by_id(&nid).await?
            .ok_or(AppError::NotFound("Blog post not found".into()))?;

        let user = self.user_repo.find_by_id(&uid).await?
            .ok_or(AppError::NotFound("User not found".into()))?;

        let to_comment_id = req.to_comment_id
            .map(|s| ObjectId::parse_str(&s))
            .transpose()
            .map_err(|_| AppError::BadRequest("Invalid to_comment_id".into()))?;

        let comment = BlogComment {
            id: None,
            note_id: nid,
            user_id: uid,
            content: req.content,
            to_comment_id,
            like_num: 0,
            created_at: Utc::now(),
        };

        let saved = self.blog_comment_repo.insert(comment).await?;
        self.note_repo.inc_comment_num(&nid, 1).await?;

        Ok(CommentRes {
            id: saved.id.unwrap().to_hex(),
            note_id: saved.note_id.to_hex(),
            user_id: saved.user_id.to_hex(),
            username: user.username,
            content: saved.content,
            to_comment_id: saved.to_comment_id.map(|id| id.to_hex()),
            like_num: saved.like_num,
            created_at: saved.created_at.to_rfc3339(),
        })
    }

    pub async fn list_comments(&self, note_id: &str, page: Option<u32>, limit: Option<u32>) -> Result<Vec<CommentRes>, AppError> {
        let nid = ObjectId::parse_str(note_id).map_err(|_| AppError::BadRequest("Invalid note id".into()))?;
        let p = page.unwrap_or(0);
        let l = limit.unwrap_or(50).min(100);
        let skip = p * l;

        let comments = self.blog_comment_repo.find_by_note(&nid, skip, l).await?;

        let mut result = Vec::new();
        for c in &comments {
            let username = self.user_repo.find_by_id(&c.user_id).await
                .ok()
                .flatten()
                .map(|u| u.username.clone())
                .unwrap_or_default();
            result.push(CommentRes {
                id: c.id.unwrap().to_hex(),
                note_id: c.note_id.to_hex(),
                user_id: c.user_id.to_hex(),
                username,
                content: c.content.clone(),
                to_comment_id: c.to_comment_id.map(|id| id.to_hex()),
                like_num: c.like_num,
                created_at: c.created_at.to_rfc3339(),
            });
        }
        Ok(result)
    }

    pub async fn delete_comment(&self, comment_id: &str, user_id: &str) -> Result<(), AppError> {
        let cid = ObjectId::parse_str(comment_id).map_err(|_| AppError::BadRequest("Invalid comment id".into()))?;
        let uid = ObjectId::parse_str(user_id).map_err(|_| AppError::BadRequest("Invalid user id".into()))?;

        let comment = self.blog_comment_repo.find_by_id(&cid).await?
            .ok_or(AppError::NotFound("Comment not found".into()))?;

        if comment.user_id != uid {
            let note = self.note_repo.find_by_id(&comment.note_id).await?
                .ok_or(AppError::NotFound("Note not found".into()))?;
            if note.user_id != uid {
                return Err(AppError::Forbidden("Not your comment".into()));
            }
        }

        self.blog_comment_repo.delete(&cid).await?;
        self.note_repo.inc_comment_num(&comment.note_id, -1).await?;
        Ok(())
    }

    fn note_to_blog_post(&self, note: &leanote_core::model::note::Note, content: Option<String>) -> BlogPostRes {
        BlogPostRes {
            id: note.id.unwrap().to_hex(),
            user_id: note.user_id.to_hex(),
            title: note.title.clone(),
            url_title: note.url_title.clone(),
            desc: note.desc.clone(),
            content,
            tags: note.tags.clone(),
            read_num: note.read_num,
            like_num: note.like_num,
            comment_num: note.comment_num,
            is_top: note.is_top,
            public_time: note.public_time.map(|t| t.to_rfc3339()),
            created_at: note.created_at.to_rfc3339(),
            updated_at: note.updated_at.to_rfc3339(),
        }
    }
}
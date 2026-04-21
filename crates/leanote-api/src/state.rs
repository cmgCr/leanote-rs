use std::path::PathBuf;
use std::sync::Arc;

use leanote_db::MongoPool;
use leanote_db::repo::{
    MongoAttachRepo, MongoBlogCommentRepo, MongoBlogLikeRepo, MongoFileRepo,
    MongoNoteContentHistoryRepo, MongoNoteContentRepo, MongoNoteRepo, MongoNotebookRepo,
    MongoShareNoteRepo, MongoShareNotebookRepo, MongoTagRepo, MongoUserBlogRepo, MongoUserRepo,
};
use leanote_service::{AttachService, AuthService, AdminService, BlogService, BlogSettingsService, FileService, NotebookService, NoteService, ShareService, SyncService, TagService, UserService};

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthService<MongoUserRepo>>,
    pub user: Arc<UserService<MongoUserRepo>>,
    pub notebook: Arc<NotebookService<MongoNotebookRepo, MongoNoteRepo, MongoUserRepo>>,
    pub note: Arc<NoteService<MongoNoteRepo, MongoNotebookRepo, MongoNoteContentRepo, MongoNoteContentHistoryRepo, MongoUserRepo>>,
    pub tag: Arc<TagService<MongoTagRepo, MongoUserRepo>>,
    pub file: Arc<FileService<MongoFileRepo>>,
    pub attach: Arc<AttachService<MongoAttachRepo, MongoNoteRepo>>,
    pub blog: Arc<BlogService<MongoNoteRepo, MongoNoteContentRepo, MongoBlogCommentRepo, MongoBlogLikeRepo, MongoUserRepo>>,
    pub share: Arc<ShareService<MongoNoteRepo, MongoNotebookRepo, MongoNoteContentRepo, MongoShareNoteRepo, MongoShareNotebookRepo, MongoUserRepo>>,
    pub sync: Arc<SyncService<MongoUserRepo, MongoNotebookRepo, MongoNoteRepo, MongoTagRepo>>,
    pub blog_settings: Arc<BlogSettingsService<MongoUserBlogRepo>>,
    pub admin: Arc<AdminService<MongoUserRepo>>,
}

impl AppState {
    pub fn new(pool: &MongoPool, config: &AppConfig) -> Self {
        let db = pool.db().clone();
        let upload_dir = PathBuf::from(&config.upload.dir);

        let user_repo = MongoUserRepo::new(&db);

        let auth = Arc::new(AuthService::new(
            user_repo,
            config.auth.jwt_secret.clone(),
            config.auth.access_token_ttl_secs,
            config.auth.refresh_token_ttl_secs,
        ));

        let user = Arc::new(UserService::new(MongoUserRepo::new(&db)));

        let notebook = Arc::new(NotebookService::new(
            MongoNotebookRepo::new(&db),
            MongoNoteRepo::new(&db),
            MongoUserRepo::new(&db),
        ));

        let note = Arc::new(NoteService::new(
            MongoNoteRepo::new(&db),
            MongoNotebookRepo::new(&db),
            MongoNoteContentRepo::new(&db),
            MongoNoteContentHistoryRepo::new(&db),
            MongoUserRepo::new(&db),
        ));

        let tag = Arc::new(TagService::new(
            MongoTagRepo::new(&db),
            MongoUserRepo::new(&db),
        ));

        let max_image_size_bytes = config.upload.max_image_size_mb * 1024 * 1024;
        let max_attach_size_bytes = config.upload.max_attach_size_mb * 1024 * 1024;

        let file = Arc::new(FileService::new(
            MongoFileRepo::new(&db),
            upload_dir.clone(),
            max_image_size_bytes,
        ));

        let attach = Arc::new(AttachService::new(
            MongoAttachRepo::new(&db),
            MongoNoteRepo::new(&db),
            upload_dir,
            max_attach_size_bytes,
        ));

        let blog = Arc::new(BlogService::new(
            MongoNoteRepo::new(&db),
            MongoNoteContentRepo::new(&db),
            MongoBlogCommentRepo::new(&db),
            MongoBlogLikeRepo::new(&db),
            MongoUserRepo::new(&db),
        ));

        let share = Arc::new(ShareService::new(
            MongoNoteRepo::new(&db),
            MongoNotebookRepo::new(&db),
            MongoNoteContentRepo::new(&db),
            MongoShareNoteRepo::new(&db),
            MongoShareNotebookRepo::new(&db),
            MongoUserRepo::new(&db),
        ));

        let sync = Arc::new(SyncService::new(
            MongoUserRepo::new(&db),
            MongoNotebookRepo::new(&db),
            MongoNoteRepo::new(&db),
            MongoTagRepo::new(&db),
        ));

        let blog_settings = Arc::new(BlogSettingsService::new(
            MongoUserBlogRepo::new(&db),
        ));

        let admin = Arc::new(AdminService::new(MongoUserRepo::new(&db)));

        Self { auth, user, notebook, note, tag, file, attach, blog, share, sync, blog_settings, admin }
    }
}
use mongodb::IndexModel;
use bson::doc;
use tracing::info;

use crate::MongoPool;

pub struct Migration;

impl Migration {
    pub async fn run(pool: &MongoPool) -> Result<(), Box<dyn std::error::Error>> {
        let db = pool.db();
        info!("Running database migrations...");

        let users = db.collection::<bson::Document>("users");
        users.create_index(IndexModel::builder().keys(doc! { "email": 1 }).build()).await?;
        users.create_index(IndexModel::builder().keys(doc! { "username": 1 }).build()).await?;

        let notes = db.collection::<bson::Document>("notes");
        notes.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "notebook_id": 1 }).build()).await?;
        notes.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "updated_at": -1 }).build()).await?;

        let notebooks = db.collection::<bson::Document>("notebooks");
        notebooks.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "parent_id": 1 }).build()).await?;

        let tags = db.collection::<bson::Document>("tags");
        tags.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "name": 1 }).build()).await?;

        let files = db.collection::<bson::Document>("files");
        files.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "created_at": -1 }).build()).await?;

        let attachs = db.collection::<bson::Document>("attachs");
        attachs.create_index(IndexModel::builder().keys(doc! { "note_id": 1, "created_at": 1 }).build()).await?;

        let note_content_histories = db.collection::<bson::Document>("note_content_histories");
        note_content_histories.create_index(IndexModel::builder().keys(doc! { "user_id": 1 }).build()).await?;

        let blog_comments = db.collection::<bson::Document>("blog_comments");
        blog_comments.create_index(IndexModel::builder().keys(doc! { "note_id": 1, "created_at": 1 }).build()).await?;

        let blog_likes = db.collection::<bson::Document>("blog_likes");
        blog_likes.create_index(IndexModel::builder().keys(doc! { "note_id": 1, "user_id": 1 }).build()).await?;

        let share_notes = db.collection::<bson::Document>("share_notes");
        share_notes.create_index(IndexModel::builder().keys(doc! { "note_id": 1, "to_user_id": 1 }).build()).await?;

        let notes_blog = db.collection::<bson::Document>("notes");
        notes_blog.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "is_blog": 1, "is_deleted": 1 }).build()).await?;
        notes_blog.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "usn": 1 }).build()).await?;

        let notebooks_usn = db.collection::<bson::Document>("notebooks");
        notebooks_usn.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "usn": 1 }).build()).await?;

        let tags_usn = db.collection::<bson::Document>("tags");
        tags_usn.create_index(IndexModel::builder().keys(doc! { "user_id": 1, "usn": 1 }).build()).await?;

        let share_notebooks = db.collection::<bson::Document>("share_notebooks");
        share_notebooks.create_index(IndexModel::builder().keys(doc! { "notebook_id": 1, "to_user_id": 1 }).build()).await?;
        share_notebooks.create_index(IndexModel::builder().keys(doc! { "to_user_id": 1 }).build()).await?;

        let user_blogs = db.collection::<bson::Document>("user_blogs");
        user_blogs.create_index(IndexModel::builder().keys(doc! { "user_id": 1 }).build()).await?;

        info!("Database migrations completed.");
        Ok(())
    }
}
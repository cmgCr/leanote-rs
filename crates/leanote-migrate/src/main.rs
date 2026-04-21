#![allow(non_snake_case)]

use anyhow::Result;
use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use chrono::Utc;
use clap::Parser;
use leanote_core::model::user::{User, UserRole, UserStatus};
use leanote_core::model::notebook::Notebook;
use leanote_core::model::note::Note;
use leanote_core::model::note_content::NoteContent;
use leanote_core::model::tag::Tag;
use leanote_core::model::share::{ShareNote, ShareNotebook};
use leanote_core::model::blog::{BlogComment, BlogLike};
use leanote_core::model::user_blog::UserBlog;
use mongodb::Client;
use serde::Deserialize;

#[derive(Parser)]
#[command(name = "leanote-migrate", about = "Migrate data from old leanote to leanote-rs")]
struct Args {
    #[arg(long, default_value = "mongodb://127.0.0.1:27017")]
    source_url: String,
    #[arg(long, default_value = "leanote")]
    source_db: String,
    #[arg(long, default_value = "mongodb://127.0.0.1:27017")]
    target_url: String,
    #[arg(long, default_value = "leanote_rs")]
    target_db: String,
    #[arg(long)]
    skip_users: bool,
    #[arg(long)]
    skip_notebooks: bool,
    #[arg(long)]
    skip_notes: bool,
    #[arg(long)]
    skip_tags: bool,
    #[arg(long)]
    skip_blogs: bool,
    #[arg(long)]
    skip_shares: bool,
}

#[derive(Debug, Deserialize)]
struct OldUser {
    #[serde(rename = "_id")]
    id: ObjectId,
    Email: String,
    Username: String,
    Pwd: Option<String>,
    Logo: Option<String>,
    #[serde(default)]
    Usn: i64,
    CreatedTime: Option<BsonDateTime>,
    UpdatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldNotebook {
    #[serde(rename = "_id")]
    id: ObjectId,
    UserId: ObjectId,
    ParentNotebookId: Option<ObjectId>,
    Seq: Option<i32>,
    Title: Option<String>,
    UrlTitle: Option<String>,
    NumberNotes: Option<i32>,
    IsTrash: Option<bool>,
    IsBlog: Option<bool>,
    IsDeleted: Option<bool>,
    Usn: Option<i64>,
    CreatedTime: Option<BsonDateTime>,
    UpdatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldNote {
    #[serde(rename = "_id")]
    id: ObjectId,
    UserId: ObjectId,
    NotebookId: ObjectId,
    Title: Option<String>,
    Desc: Option<String>,
    Tags: Option<Vec<String>>,
    IsTrash: Option<bool>,
    IsBlog: Option<bool>,
    IsTop: Option<bool>,
    UrlTitle: Option<String>,
    ReadNum: Option<i32>,
    LikeNum: Option<i32>,
    CommentNum: Option<i32>,
    IsDeleted: Option<bool>,
    Usn: Option<i64>,
    PublicTime: Option<BsonDateTime>,
    CreatedTime: Option<BsonDateTime>,
    UpdatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldNoteContent {
    #[serde(rename = "_id")]
    id: Option<ObjectId>,
    NoteId: Option<ObjectId>,
    UserId: Option<ObjectId>,
    Content: Option<String>,
    IsBlog: Option<bool>,
    CreatedTime: Option<BsonDateTime>,
    UpdatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldNoteTag {
    #[serde(rename = "_id")]
    id: ObjectId,
    UserId: ObjectId,
    Tag: Option<String>,
    Usn: Option<i64>,
    Count: Option<i32>,
    IsDeleted: Option<bool>,
    CreatedTime: Option<BsonDateTime>,
    UpdatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldShareNote {
    #[serde(rename = "_id")]
    id: Option<ObjectId>,
    UserId: ObjectId,
    ToUserId: Option<ObjectId>,
    NoteId: ObjectId,
    Perm: Option<i32>,
    CreatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldShareNotebook {
    #[serde(rename = "_id")]
    id: Option<ObjectId>,
    UserId: ObjectId,
    ToUserId: Option<ObjectId>,
    NotebookId: ObjectId,
    Perm: Option<i32>,
    Seq: Option<i32>,
    CreatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldBlogComment {
    #[serde(rename = "_id")]
    id: Option<ObjectId>,
    NoteId: ObjectId,
    UserId: Option<ObjectId>,
    Content: Option<String>,
    #[serde(rename = "ToCommendId")]
    ToCommentId: Option<ObjectId>,
    CreatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldBlogLike {
    #[serde(rename = "_id")]
    id: Option<ObjectId>,
    NoteId: ObjectId,
    UserId: ObjectId,
    CreatedTime: Option<BsonDateTime>,
}

#[derive(Debug, Deserialize)]
struct OldBlog {
    #[serde(rename = "_id")]
    id: ObjectId,
    Title: Option<String>,
    SubTitle: Option<String>,
    Logo: Option<String>,
    CanComment: Option<bool>,
    PerPageSize: Option<i32>,
    SortField: Option<String>,
    IsAsc: Option<bool>,
}

fn bson_dt_to_chrono(dt: Option<BsonDateTime>) -> chrono::DateTime<Utc> {
    dt.map(|d| chrono::DateTime::from(d))
        .unwrap_or_else(Utc::now)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!("leanote-migrate: Migrating from old leanote to leanote-rs");
    println!("Source: {}/{}", args.source_url, args.source_db);
    println!("Target: {}/{}", args.target_url, args.target_db);

    let source_client = Client::with_uri_str(&args.source_url).await?;
    let target_client = Client::with_uri_str(&args.target_url).await?;
    let source_db = source_client.database(&args.source_db);
    let target_db = target_client.database(&args.target_db);

    if !args.skip_users {
        migrate_users(&source_db, &target_db).await?;
    }
    if !args.skip_notebooks {
        migrate_notebooks(&source_db, &target_db).await?;
    }
    if !args.skip_notes {
        migrate_notes(&source_db, &target_db).await?;
    }
    if !args.skip_tags {
        migrate_tags(&source_db, &target_db).await?;
    }
    if !args.skip_blogs {
        migrate_blogs(&source_db, &target_db).await?;
    }
    if !args.skip_shares {
        migrate_shares(&source_db, &target_db).await?;
    }

    println!("Migration completed!");
    Ok(())
}

async fn migrate_users(source: &mongodb::Database, target: &mongodb::Database) -> Result<()> {
    println!("Migrating users...");
    let col = source.collection::<OldUser>("users");
    let mut cursor = col.find(doc! {}).await?;
    let target_col = target.collection::<User>("users");
    let mut count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let password = old.Pwd.unwrap_or_default();
        let (password_hash, password_salt) = if password.contains(":") && password.len() > 32 {
            (password.clone(), Some("legacy".to_string()))
        } else {
            (password, None)
        };

        let user = User {
            id: Some(old.id),
            username: old.Username,
            email: old.Email,
            password: Some(password_hash),
            password_salt,
            logo: old.Logo.unwrap_or_default(),
            role: UserRole::Normal,
            status: UserStatus::Active,
            last_usn: old.Usn,
            created_at: bson_dt_to_chrono(old.CreatedTime),
            updated_at: bson_dt_to_chrono(old.UpdatedTime),
        };

        target_col.insert_one(&user).await?;
        count += 1;
    }

    println!("  Migrated {} users", count);
    Ok(())
}

async fn migrate_notebooks(source: &mongodb::Database, target: &mongodb::Database) -> Result<()> {
    println!("Migrating notebooks...");
    let col = source.collection::<OldNotebook>("notebooks");
    let mut cursor = col.find(doc! {}).await?;
    let target_col = target.collection::<Notebook>("notebooks");
    let mut count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let notebook = Notebook {
            id: Some(old.id),
            user_id: old.UserId,
            parent_id: old.ParentNotebookId,
            title: old.Title.unwrap_or_default(),
            seq: old.Seq.unwrap_or(0),
            is_deleted: old.IsDeleted.unwrap_or(false) || old.IsTrash.unwrap_or(false),
            usn: old.Usn.unwrap_or(0),
            created_at: bson_dt_to_chrono(old.CreatedTime),
            updated_at: bson_dt_to_chrono(old.UpdatedTime),
        };

        target_col.insert_one(&notebook).await?;
        count += 1;
    }

    println!("  Migrated {} notebooks", count);
    Ok(())
}

async fn migrate_notes(source: &mongodb::Database, target: &mongodb::Database) -> Result<()> {
    println!("Migrating notes and note_contents...");
    let note_col = source.collection::<OldNote>("notes");
    let content_col = source.collection::<OldNoteContent>("note_contents");
    let mut cursor = note_col.find(doc! {}).await?;
    let target_note_col = target.collection::<Note>("notes");
    let target_content_col = target.collection::<NoteContent>("note_contents");
    let mut count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;

        let note = Note {
            id: Some(old.id),
            user_id: old.UserId,
            notebook_id: old.NotebookId,
            title: old.Title.unwrap_or_default(),
            is_blog: old.IsBlog.unwrap_or(false),
            is_top: old.IsTop.unwrap_or(false),
            is_deleted: old.IsDeleted.unwrap_or(false) || old.IsTrash.unwrap_or(false),
            url_title: old.UrlTitle,
            desc: old.Desc,
            tags: old.Tags.unwrap_or_default(),
            read_num: old.ReadNum.unwrap_or(0),
            like_num: old.LikeNum.unwrap_or(0),
            comment_num: old.CommentNum.unwrap_or(0),
            public_time: old.PublicTime.map(chrono::DateTime::from),
            usn: old.Usn.unwrap_or(0),
            created_at: bson_dt_to_chrono(old.CreatedTime),
            updated_at: bson_dt_to_chrono(old.UpdatedTime),
        };

        let note_id = old.id;
        target_note_col.insert_one(&note).await?;

        let content_filter = doc! { "_id": note_id };
        if let Some(old_content) = content_col.find_one(content_filter).await? {
            let nc = NoteContent {
                id: Some(old_content.id.unwrap_or_else(ObjectId::new)),
                note_id: old_content.NoteId.unwrap_or(note_id),
                content: old_content.Content.unwrap_or_default(),
                created_at: bson_dt_to_chrono(old_content.CreatedTime),
                updated_at: bson_dt_to_chrono(old_content.UpdatedTime),
            };
            target_content_col.insert_one(&nc).await?;
        }

        count += 1;
        if count % 100 == 0 {
            println!("  ... migrated {} notes", count);
        }
    }

    println!("  Migrated {} notes", count);
    Ok(())
}

async fn migrate_tags(source: &mongodb::Database, target: &mongodb::Database) -> Result<()> {
    println!("Migrating tags...");
    let col = source.collection::<OldNoteTag>("note_tags");
    let mut cursor = col.find(doc! {}).await?;
    let target_col = target.collection::<Tag>("tags");
    let mut count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;

        let tag = Tag {
            id: Some(old.id),
            user_id: old.UserId,
            name: old.Tag.unwrap_or_default(),
            count: old.Count.unwrap_or(0),
            usn: old.Usn.unwrap_or(0),
            is_deleted: old.IsDeleted.unwrap_or(false),
            created_at: bson_dt_to_chrono(old.CreatedTime),
        };

        target_col.insert_one(&tag).await?;
        count += 1;
    }

    println!("  Migrated {} tags", count);
    Ok(())
}

async fn migrate_blogs(source: &mongodb::Database, target: &mongodb::Database) -> Result<()> {
    println!("Migrating blog settings, comments, and likes...");

    let blog_col = source.collection::<OldBlog>("blogs");
    let mut cursor = blog_col.find(doc! {}).await?;
    let target_blog_col = target.collection::<UserBlog>("user_blogs");
    let mut blog_count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let blog = UserBlog {
            id: None,
            user_id: old.id,
            title: old.Title.unwrap_or_else(|| "My Blog".to_string()),
            subtitle: old.SubTitle.unwrap_or_default(),
            logo: old.Logo.unwrap_or_default(),
            can_comment: old.CanComment.unwrap_or(true),
            per_page_size: old.PerPageSize.unwrap_or(10),
            sort_field: old.SortField.unwrap_or_else(|| "PublicTime".to_string()),
            is_asc: old.IsAsc.unwrap_or(false),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        target_blog_col.insert_one(&blog).await?;
        blog_count += 1;
    }
    println!("  Migrated {} blog settings", blog_count);

    let comment_col = source.collection::<OldBlogComment>("blog_comments");
    let mut cursor = comment_col.find(doc! {}).await?;
    let target_comment_col = target.collection::<BlogComment>("blog_comments");
    let mut comment_count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let comment = BlogComment {
            id: old.id,
            note_id: old.NoteId,
            user_id: old.UserId.unwrap_or_else(ObjectId::new),
            content: old.Content.unwrap_or_default(),
            to_comment_id: old.ToCommentId,
            like_num: 0,
            created_at: bson_dt_to_chrono(old.CreatedTime),
        };

        target_comment_col.insert_one(&comment).await?;
        comment_count += 1;
    }
    println!("  Migrated {} comments", comment_count);

    let like_col = source.collection::<OldBlogLike>("blog_likes");
    let mut cursor = like_col.find(doc! {}).await?;
    let target_like_col = target.collection::<BlogLike>("blog_likes");
    let mut like_count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let like = BlogLike {
            id: old.id,
            note_id: old.NoteId,
            user_id: old.UserId,
            created_at: bson_dt_to_chrono(old.CreatedTime),
        };

        target_like_col.insert_one(&like).await?;
        like_count += 1;
    }
    println!("  Migrated {} likes", like_count);

    Ok(())
}

async fn migrate_shares(source: &mongodb::Database, target: &mongodb::Database) -> Result<()> {
    println!("Migrating share_notes and share_notebooks...");

    let sn_col = source.collection::<OldShareNote>("share_notes");
    let mut cursor = sn_col.find(doc! {}).await?;
    let target_sn_col = target.collection::<ShareNote>("share_notes");
    let mut sn_count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let share = ShareNote {
            id: old.id,
            note_id: old.NoteId,
            user_id: old.UserId,
            to_user_id: old.ToUserId.unwrap_or_else(ObjectId::new),
            perm: old.Perm.unwrap_or(0),
            created_at: bson_dt_to_chrono(old.CreatedTime),
        };

        target_sn_col.insert_one(&share).await?;
        sn_count += 1;
    }
    println!("  Migrated {} share_notes", sn_count);

    let snb_col = source.collection::<OldShareNotebook>("share_notebooks");
    let mut cursor = snb_col.find(doc! {}).await?;
    let target_snb_col = target.collection::<ShareNotebook>("share_notebooks");
    let mut snb_count = 0u32;

    while cursor.advance().await? {
        let old = cursor.deserialize_current()?;
        let share = ShareNotebook {
            id: old.id,
            notebook_id: old.NotebookId,
            user_id: old.UserId,
            to_user_id: old.ToUserId.unwrap_or_else(ObjectId::new),
            perm: old.Perm.unwrap_or(0),
            created_at: bson_dt_to_chrono(old.CreatedTime),
        };

        target_snb_col.insert_one(&share).await?;
        snb_count += 1;
    }
    println!("  Migrated {} share_notebooks", snb_count);

    Ok(())
}
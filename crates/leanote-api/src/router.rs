use axum::Router;
use axum::routing::{get, post, delete, put};
use axum::http::Method;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::config::AppConfig;
use crate::handler;
use crate::state::AppState;

pub fn create_router(state: AppState, config: &AppConfig) -> Router {
    let origins: Vec<_> = config
        .server
        .cors_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers(tower_http::cors::Any);

    let public_routes = Router::new()
        .route("/auth/register", post(handler::auth::register))
        .route("/auth/login", post(handler::auth::login))
        .route("/auth/refresh", post(handler::auth::refresh))
        .route("/health", get(handler::health::health))
        .route("/metrics", get(handler::health::metrics));

    let public_blog_routes = Router::new()
        .route("/blog/{user_id}", get(handler::blog::list_blog_posts))
        .route("/blog/posts/{id}", get(handler::blog::get_blog_post))
        .route("/blog/posts/{id}/comments", get(handler::blog::list_comments));

    let protected_routes = Router::new()
        .route("/auth/logout", post(handler::auth::logout))
        .route("/users/me", get(handler::user::get_me).put(handler::user::update_me))
        .route("/users/avatar", post(handler::user::upload_avatar))
        .route("/notebooks", get(handler::notebook::list).post(handler::notebook::create))
        .route("/notebooks/{id}", put(handler::notebook::update).delete(handler::notebook::delete))
        .route("/notes", get(handler::note::list).post(handler::note::create))
        .route("/notes/{id}", get(handler::note::get).put(handler::note::update).delete(handler::note::delete))
        .route("/notes/{id}/history", get(handler::note::list_history))
        .route("/tags", get(handler::tag::list).post(handler::tag::create))
        .route("/tags/{id}", delete(handler::tag::delete))
        .route("/files/image", post(handler::file::upload_image))
        .route("/files/image/{id}", get(handler::file::get_image).delete(handler::file::delete_image))
        .route("/files/images", get(handler::file::list_images))
        .route("/files/attach", post(handler::file::upload_attach))
        .route("/files/attach/{id}", get(handler::file::download_attach).delete(handler::file::delete_attach))
        .route("/files/attachs/{note_id}", get(handler::file::list_attachs))
        .route("/blog/posts/{id}/like", post(handler::blog::toggle_like))
        .route("/blog/posts/{id}/comments", post(handler::blog::add_comment).delete(handler::blog::delete_comment))
        .route("/blog/settings", get(handler::blog_settings::get_settings).put(handler::blog_settings::update_settings))
        .route("/share/notes", post(handler::blog::share_note).get(handler::blog::list_shared_notes))
        .route("/share/notes/{id}", get(handler::blog::get_shared_note).delete(handler::blog::delete_share))
        .route("/share/notebooks", post(handler::blog::share_notebook).get(handler::blog::list_shared_notebooks))
        .route("/share/notebooks/{notebook_id}/users", get(handler::blog::list_notebook_share_users))
        .route("/share/notebooks/{share_id}/perm", put(handler::blog::update_notebook_share_perm))
        .route("/share/notebooks/{share_id}", delete(handler::blog::delete_notebook_share))
        .route("/share/notes/copy", post(handler::blog::copy_shared_note))
        .route("/sync", get(handler::sync::sync))
        .route("/sync/usn", get(handler::sync::get_usn))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::auth::auth_middleware,
        ));

    let admin_routes = Router::new()
        .route("/admin/users", get(handler::admin::list_users))
        .route("/admin/users/{id}", get(handler::admin::get_user).put(handler::admin::update_user).delete(handler::admin::delete_user))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::auth::auth_middleware,
        ))
        .layer(axum::middleware::from_fn(crate::middleware::admin::admin_middleware));

    let api_v1 = Router::new()
        .merge(public_routes)
        .merge(public_blog_routes)
        .merge(protected_routes)
        .merge(admin_routes);

    Router::new()
        .nest("/api/v1", api_v1)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
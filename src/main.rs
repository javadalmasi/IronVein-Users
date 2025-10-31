use axum::{
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde_json::json;
use std::net::SocketAddr;
use tokio;
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;

mod handlers;
mod models;
mod services;
mod utils;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({"status": "ok"}))
}

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Database connection
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db_pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&database_url)
        .await
        .expect("Failed to create database pool");

    let shared_state = AppState { db_pool };

    let app = Router::new()
        .route("/health", get(health))
        // Auth routes
        .route("/api/auth/register", post(handlers::register_user))
        .route("/api/auth/login", post(handlers::login_user))
        .route("/api/auth/request-password-reset", post(handlers::request_password_reset))
        .route("/api/auth/reset-password", post(handlers::reset_password))
        .route("/api/auth/verify-password-reset-token", post(handlers::verify_password_reset_token))
        // User profile routes
        .route("/api/user/profile", get(handlers::get_user_profile))
        .route("/api/user/profile", post(handlers::update_user_profile))
        // Playlist routes
        .route("/api/user/playlists", get(handlers::get_playlists))
        .route("/api/user/playlists", post(handlers::create_playlist))
        .route("/api/user/playlists/:id", get(handlers::get_playlist))
        .route("/api/user/playlists/:id", post(handlers::update_playlist))
        .route("/api/user/playlists/:id/add", post(handlers::add_video_to_playlist))
        .route("/api/user/playlists/:id/remove", post(handlers::remove_video_from_playlist))
        .route("/api/user/playlists/:id", delete(handlers::delete_playlist))
        // Watch history routes
        .route("/api/user/history", get(handlers::get_history))
        .route("/api/user/history", post(handlers::add_to_history))
        // Subscription routes
        .route("/api/user/subscriptions", get(handlers::get_subscriptions))
        .route("/api/user/subscribe", post(handlers::subscribe))
        .route("/api/user/unsubscribe", post(handlers::unsubscribe))
        // Session management routes
        .route("/api/user/sessions", get(handlers::get_user_sessions))
        .route("/api/user/sessions/:id", delete(handlers::deactivate_session))
        .route("/api/user/sessions", delete(handlers::deactivate_all_sessions_except_current))
        // Account deletion routes
        .route("/api/user/account-deletion/request", post(handlers::request_account_deletion))
        .route("/api/user/account-deletion/status", get(handlers::get_user_deletion_status))
        // Admin routes
        .route("/api/admin/users", get(handlers::get_all_users))
        .route("/api/admin/users", post(handlers::create_user))
        .route("/api/admin/users/:id", get(handlers::get_single_user))
        .route("/api/admin/users/:id", post(handlers::update_user))
        .route("/api/admin/users/:id", delete(handlers::delete_user))
        // Admin SMTP settings routes
        .route("/api/admin/smtp-settings", get(handlers::get_smtp))
        .route("/api/admin/smtp-settings", post(handlers::create_smtp))
        .route("/api/admin/smtp-settings/:id", post(handlers::update_smtp))
        // Admin Email template routes
        .route("/api/admin/email-templates", get(handlers::get_templates))
        .route("/api/admin/email-templates/:name", get(handlers::get_template))
        .route("/api/admin/email-templates", post(handlers::create_template))
        .route("/api/admin/email-templates/:id", post(handlers::update_template))
        // Admin SMS settings routes
        .route("/api/admin/sms-settings", get(handlers::get_sms))
        .route("/api/admin/sms-settings", post(handlers::create_sms))
        .route("/api/admin/sms-settings/:id", post(handlers::update_sms))
        .route("/api/admin/sms-credit", get(handlers::get_credit))
        // Admin test routes
        .route("/api/admin/test-email", post(handlers::test_email))
        .route("/api/admin/test-sms", post(handlers::test_sms))
        // Admin account deletion routes
        .route("/api/admin/account-deletion/pending", get(handlers::get_pending_deletion_users))
        .route("/api/admin/account-deletion/:id/approve", post(handlers::approve_account_deletion))
        .route("/api/admin/account-deletion/:id/reject", post(handlers::reject_account_deletion))
        // S3 backup routes
        .route("/api/admin/s3-settings", get(handlers::get_s3_settings))
        .route("/api/admin/s3-settings", post(handlers::create_s3_setting))
        .route("/api/admin/s3-settings/:id", post(handlers::update_s3_setting))
        .route("/api/admin/s3-settings/test", post(handlers::test_s3_connection))
        .route("/api/admin/backups", post(handlers::create_database_backup))
        .route("/api/admin/backups", get(handlers::list_backups))
        .route("/api/admin/backups/:id/restore", post(handlers::restore_backup))
        .route("/api/admin/backups/:id", delete(handlers::delete_backup))
        .with_state(shared_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://{}", addr);

    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
        .await
        .unwrap();
}
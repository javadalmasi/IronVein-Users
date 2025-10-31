use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, FromRow, Deserialize, Serialize)]
pub struct User {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub password_hash: String,
    pub is_verified: bool,
    pub is_active: bool,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub email_verification_token: Option<String>,
    pub password_reset_token: Option<String>,
    pub password_reset_expires: Option<DateTime<Utc>>,
    pub deletion_requested_at: Option<DateTime<Utc>>,
    pub deletion_approved_at: Option<DateTime<Utc>>,
    pub deletion_rejected_at: Option<DateTime<Utc>>,
    pub deletion_rejection_reason: Option<String>,
}

#[derive(Debug, Type, Deserialize, Serialize, Clone, PartialEq)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub enum UserRole {
    User,
    Admin,
}

impl Default for UserRole {
    fn default() -> Self {
        UserRole::User
    }
}

// Import submodules
pub mod session;
pub mod account_deletion;
pub mod s3_backup;
pub mod admin;

// Re-export commonly used types
pub use session::{Session, SessionResponse};
pub use account_deletion::{RequestAccountDeletionRequest, ApproveAccountDeletionRequest, RejectAccountDeletionRequest};
pub use s3_backup::{S3Setting, CreateS3SettingRequest, UpdateS3SettingRequest, BackupInfo, RestoreBackupRequest, DeleteBackupRequest, TestS3ConnectionRequest};
pub use admin::AdminUser;

#[derive(Debug, Validate, Deserialize)]
pub struct RegisterUserRequest {
    #[validate(length(min = 1, max = 50))]
    pub first_name: String,
    #[validate(length(min = 1, max = 50))]
    pub last_name: String,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(custom(function = "validate_phone"))]
    pub phone: Option<String>,
    #[validate(length(min = 8, message = "Password must be at least 8 characters long"))]
    pub password: String,
    pub captcha_token: Option<String>, // Cloudflare Turnstile token
}

// Custom validation for Iranian phone numbers
pub fn validate_phone(phone: &str) -> Result<(), validator::ValidationError> {
    use regex::Regex;
    let re = Regex::new(r"^(?:\+98|0)?9\d{9}$").unwrap();
    if re.is_match(phone) {
        Ok(())
    } else {
        Err(validator::ValidationError::new("Invalid Iranian phone number"))
    }
}

#[derive(Debug, Validate, Deserialize)]
pub struct LoginUserRequest {
    #[validate(email)]
    pub email: Option<String>,
    pub phone: Option<String>,
    #[validate(length(min = 8))]
    pub password: String,
    pub captcha_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_verified: bool,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct Playlist {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_public: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct PlaylistVideo {
    pub playlist_id: Uuid,
    pub video_id: String,
    pub position: i32,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct WatchHistory {
    pub user_id: Uuid,
    pub video_id: String,
    pub watched_at: DateTime<Utc>,
    pub progress: Option<i32>,  // Progress in seconds
}

#[derive(Debug, FromRow, Serialize)]
pub struct Subscription {
    pub user_id: Uuid,
    pub channel_id: String,
    pub subscribed_at: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CreatePlaylistRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    pub description: Option<String>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct UpdatePlaylistRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AddToPlaylistRequest {
    pub video_id: String,
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct AddToHistoryRequest {
    pub video_id: String,
    pub progress: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ToggleSubscriptionRequest {
    pub channel_id: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: Option<T>, message: Option<String>) -> Self {
        Self {
            success: true,
            data,
            message,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            message: Some(message),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: i32,
    pub limit: i32,
    pub total_pages: i32,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct SmtpSetting {
    pub id: i32,
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
    pub sender_name: String,
    pub sender_email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CreateSmtpSettingRequest {
    #[validate(length(min = 1, max = 255))]
    pub host: String,
    #[validate(range(min = 1, max = 65535))]
    pub port: i32,
    #[validate(length(min = 1, max = 255))]
    pub username: String,
    #[validate(length(min = 1, max = 255))]
    pub password: String,
    #[validate(length(min = 1, max = 255))]
    pub sender_name: String,
    #[validate(email)]
    pub sender_email: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct UpdateSmtpSettingRequest {
    #[validate(length(min = 1, max = 255))]
    pub host: Option<String>,
    #[validate(range(min = 1, max = 65535))]
    pub port: Option<i32>,
    #[validate(length(min = 1, max = 255))]
    pub username: Option<String>,
    #[validate(length(min = 1, max = 255))]
    pub password: Option<String>,
    #[validate(length(min = 1, max = 255))]
    pub sender_name: Option<String>,
    #[validate(email)]
    pub sender_email: Option<String>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct EmailTemplate {
    pub id: i32,
    pub name: String,
    pub subject: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CreateEmailTemplateRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 500))]
    pub subject: String,
    #[validate(length(min = 1))]
    pub body: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct UpdateEmailTemplateRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(min = 1, max = 500))]
    pub subject: Option<String>,
    #[validate(length(min = 1))]
    pub body: Option<String>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct SmsSetting {
    pub id: i32,
    pub api_key: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CreateSmsSettingRequest {
    #[validate(length(min = 1, max = 255))]
    pub api_key: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct UpdateSmsSettingRequest {
    #[validate(length(min = 1, max = 255))]
    pub api_key: Option<String>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct PasswordReset {
    pub id: i32,
    pub user_id: Uuid,
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CreatePasswordResetRequest {
    #[validate(email)]
    pub email: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct VerifyPasswordResetRequest {
    pub token: String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters long"))]
    pub new_password: String,
}
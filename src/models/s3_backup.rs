use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Debug, FromRow, Serialize)]
pub struct S3Setting {
    pub id: i32,
    pub access_key: String,
    pub secret_key: String,
    pub bucket_name: String,
    pub region: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CreateS3SettingRequest {
    #[validate(length(min = 1))]
    pub access_key: String,
    #[validate(length(min = 1))]
    pub secret_key: String,
    #[validate(length(min = 1))]
    pub bucket_name: String,
    #[validate(length(min = 1))]
    pub region: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct UpdateS3SettingRequest {
    #[validate(length(min = 1))]
    pub access_key: Option<String>,
    #[validate(length(min = 1))]
    pub secret_key: Option<String>,
    #[validate(length(min = 1))]
    pub bucket_name: Option<String>,
    #[validate(length(min = 1))]
    pub region: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BackupInfo {
    pub file_name: String,
    pub created_at: DateTime<Utc>,
    pub size: i64,
}

#[derive(Debug, Validate, Deserialize)]
pub struct RestoreBackupRequest {
    #[validate(length(min = 1))]
    pub file_name: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct DeleteBackupRequest {
    #[validate(length(min = 1))]
    pub file_name: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct TestS3ConnectionRequest {
    #[validate(length(min = 1))]
    pub access_key: String,
    #[validate(length(min = 1))]
    pub secret_key: String,
    #[validate(length(min = 1))]
    pub bucket_name: String,
    #[validate(length(min = 1))]
    pub region: String,
}
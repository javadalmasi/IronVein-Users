use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Debug, Validate, Deserialize)]
pub struct RequestAccountDeletionRequest {
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Debug, Validate, Deserialize)]
pub struct ApproveAccountDeletionRequest {
    pub user_id: Uuid,
}

#[derive(Debug, Validate, Deserialize)]
pub struct RejectAccountDeletionRequest {
    pub user_id: Uuid,
    pub reason: String,
}

#[derive(Debug, FromRow, Serialize)]
pub struct DeletionRequest {
    pub id: i32,
    pub user_id: Uuid,
    pub requested_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub rejected_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
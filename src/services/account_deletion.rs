use crate::{
    models::{User, RequestAccountDeletionRequest, ApproveAccountDeletionRequest, RejectAccountDeletionRequest},
};
use anyhow::Result;
use argon2::password_hash::Error as PasswordHashError;
use chrono::Utc;
use sqlx::{Pool, Postgres};
use uuid::Uuid;

pub async fn request_account_deletion(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    request: RequestAccountDeletionRequest,
) -> Result<()> {
    // Verify user password before allowing deletion request
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(user_id)
        .fetch_one(db_pool)
        .await?;

    // Verify password
    let is_valid = crate::utils::verify_password(&request.password, &user.password_hash)
        .map_err(|_| anyhow::anyhow!("Password verification failed"))?;

    if !is_valid {
        return Err(anyhow::anyhow!("Invalid password"));
    }

    // Update user to mark deletion requested
    sqlx::query(
        "UPDATE users 
         SET deletion_requested_at = $1, updated_at = NOW() 
         WHERE id = $2 AND is_active = true"
    )
    .bind(Utc::now())
    .bind(user_id)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn approve_account_deletion(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    request: ApproveAccountDeletionRequest,
) -> Result<()> {
    // Verify admin user
    let admin_user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(admin_user_id)
        .fetch_one(db_pool)
        .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can approve account deletions"));
    }

    // Update user to mark deletion approved
    sqlx::query(
        "UPDATE users 
         SET deletion_approved_at = $1, is_active = false, updated_at = NOW() 
         WHERE id = $2 AND is_active = true AND deletion_requested_at IS NOT NULL"
    )
    .bind(Utc::now())
    .bind(request.user_id)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn reject_account_deletion(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    request: RejectAccountDeletionRequest,
) -> Result<()> {
    // Verify admin user
    let admin_user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(admin_user_id)
        .fetch_one(db_pool)
        .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can reject account deletions"));
    }

    // Update user to mark deletion rejected
    sqlx::query(
        "UPDATE users 
         SET deletion_rejected_at = $1, deletion_rejection_reason = $2, updated_at = NOW() 
         WHERE id = $3 AND is_active = true AND deletion_requested_at IS NOT NULL"
    )
    .bind(Utc::now())
    .bind(&request.reason)
    .bind(request.user_id)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn get_pending_deletion_users(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
) -> Result<Vec<User>> {
    // Verify admin user
    let admin_user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(admin_user_id)
        .fetch_one(db_pool)
        .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can view pending deletion users"));
    }

    // Get users with pending deletion requests
    let users = sqlx::query_as(
        "SELECT * FROM users 
         WHERE is_active = true AND deletion_requested_at IS NOT NULL 
         ORDER BY deletion_requested_at DESC"
    )
    .fetch_all(db_pool)
    .await?;

    Ok(users)
}

pub async fn get_user_deletion_status(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<Option<String>> {
    let user: Option<User> = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(db_pool)
        .await?;

    match user {
        Some(u) => {
            if u.deletion_approved_at.is_some() {
                Ok(Some("approved".to_string()))
            } else if u.deletion_rejected_at.is_some() {
                Ok(Some("rejected".to_string()))
            } else if u.deletion_requested_at.is_some() {
                Ok(Some("pending".to_string()))
            } else {
                Ok(Some("none".to_string()))
            }
        }
        None => Ok(None),
    }
}
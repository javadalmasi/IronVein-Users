use crate::{
    models::{AdminUser, User},
};
use anyhow::Result;
use sqlx::{Pool, Postgres};
use uuid::Uuid;
use chrono::Utc;

pub async fn get_all_users(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    page: i32,
    limit: i32,
    search_query: Option<String>,
) -> Result<(Vec<AdminUser>, i64)> {
    // Verify admin user
    let admin_user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(admin_user_id)
        .fetch_one(db_pool)
        .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can access user management"));
    }

    let offset = (page - 1) * limit;
    
    let users;
    let total: i64;
    
    if let Some(search_term) = search_query {
        let search_pattern = format!("%{}%", search_term);
        // Query with search
        let users: Vec<AdminUser> = sqlx::query_as!(
            AdminUser,
            "SELECT id, first_name, last_name, email, phone, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, deletion_requested_at, deletion_approved_at, deletion_rejected_at 
             FROM users 
             WHERE is_active = true AND (first_name ILIKE $3 OR last_name ILIKE $3 OR email ILIKE $3 OR phone ILIKE $3) 
             ORDER BY created_at DESC 
             LIMIT $1 OFFSET $2",
            limit,
            offset,
            search_pattern
        )
        .fetch_all(db_pool)
        .await?;
        
        // Count query with search
        let total: i64 = sqlx::query_scalar!(
            "SELECT COUNT(*) 
             FROM users 
             WHERE is_active = true AND (first_name ILIKE $1 OR last_name ILIKE $1 OR email ILIKE $1 OR phone ILIKE $1)",
            search_pattern
        )
        .fetch_one(db_pool)
        .await?;
    } else {
        // Query without search
        let users: Vec<AdminUser> = sqlx::query_as!(
            AdminUser,
            "SELECT id, first_name, last_name, email, phone, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, deletion_requested_at, deletion_approved_at, deletion_rejected_at 
             FROM users 
             WHERE is_active = true 
             ORDER BY created_at DESC 
             LIMIT $1 OFFSET $2",
            limit,
            offset
        )
        .fetch_all(db_pool)
        .await?;
        
        // Count query without search
        let total: i64 = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM users WHERE is_active = true"
        )
        .fetch_one(db_pool)
        .await?;
    }
    
    Ok((users, total))
}

pub async fn get_user_by_id(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    user_id: Uuid,
) -> Result<AdminUser> {
    // Verify admin user
    let admin_user = sqlx::query_as!(
        User,
        "SELECT id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, email_verification_token, password_reset_token, password_reset_expires, deletion_requested_at, deletion_approved_at, deletion_rejected_at, deletion_rejection_reason FROM users WHERE id = $1 AND is_active = true",
        admin_user_id
    )
    .fetch_one(db_pool)
    .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can access user management"));
    }

    let user = sqlx::query_as!(
        AdminUser,
        "SELECT id, first_name, last_name, email, phone, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, deletion_requested_at, deletion_approved_at, deletion_rejected_at 
         FROM users 
         WHERE id = $1 AND is_active = true",
        user_id
    )
    .fetch_one(db_pool)
    .await?;

    Ok(user)
}

pub async fn update_user(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    user_id: Uuid,
    first_name: Option<String>,
    last_name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    is_active: Option<bool>,
    role: Option<crate::models::UserRole>,
) -> Result<AdminUser> {
    // Verify admin user
    let admin_user = sqlx::query_as!(
        User,
        "SELECT id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, email_verification_token, password_reset_token, password_reset_expires, deletion_requested_at, deletion_approved_at, deletion_rejected_at, deletion_rejection_reason FROM users WHERE id = $1 AND is_active = true",
        admin_user_id
    )
    .fetch_one(db_pool)
    .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can update users"));
    }

    // Check if the new email is already taken by another user
    if let Some(ref new_email) = email {
        let existing_user: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM users WHERE email = $1 AND id != $2 AND is_active = true"
        )
        .bind(new_email)
        .bind(user_id)
        .fetch_optional(db_pool)
        .await?;

        if existing_user.is_some() {
            return Err(anyhow::anyhow!("Email address already in use by another user"));
        }
    }

    // Check if the new phone is already taken by another user
    if let Some(ref new_phone) = phone {
        let existing_user: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM users WHERE phone = $1 AND id != $2 AND is_active = true"
        )
        .bind(new_phone)
        .bind(user_id)
        .fetch_optional(db_pool)
        .await?;

        if existing_user.is_some() {
            return Err(anyhow::anyhow!("Phone number already in use by another user"));
        }
    }

    // Update each field individually if provided
    if let Some(ref first_name) = first_name {
        sqlx::query("UPDATE users SET first_name = $1, updated_at = NOW() WHERE id = $2 AND is_active = true")
            .bind(first_name)
            .bind(user_id)
            .execute(db_pool)
            .await?;
    }

    if let Some(ref last_name) = last_name {
        sqlx::query("UPDATE users SET last_name = $1, updated_at = NOW() WHERE id = $2 AND is_active = true")
            .bind(last_name)
            .bind(user_id)
            .execute(db_pool)
            .await?;
    }

    if let Some(ref email) = email {
        sqlx::query("UPDATE users SET email = $1, updated_at = NOW() WHERE id = $2 AND is_active = true")
            .bind(email)
            .bind(user_id)
            .execute(db_pool)
            .await?;
    }

    if let Some(ref phone) = phone {
        sqlx::query("UPDATE users SET phone = $1, updated_at = NOW() WHERE id = $2 AND is_active = true")
            .bind(phone)
            .bind(user_id)
            .execute(db_pool)
            .await?;
    }

    if let Some(is_active) = is_active {
        sqlx::query("UPDATE users SET is_active = $1, updated_at = NOW() WHERE id = $2 AND is_active = true")
            .bind(is_active)
            .bind(user_id)
            .execute(db_pool)
            .await?;
    }

    if let Some(role) = role {
        sqlx::query("UPDATE users SET role = $1, updated_at = NOW() WHERE id = $2 AND is_active = true")
            .bind(role)
            .bind(user_id)
            .execute(db_pool)
            .await?;
    }

    // Get the updated user
    let user = sqlx::query_as!(
        AdminUser,
        "SELECT id, first_name, last_name, email, phone, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, deletion_requested_at, deletion_approved_at, deletion_rejected_at 
         FROM users 
         WHERE id = $1 AND is_active = true",
        user_id
    )
    .fetch_one(db_pool)
    .await?;

    Ok(user)
}

pub async fn create_user(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    first_name: String,
    last_name: String,
    email: Option<String>,
    phone: Option<String>,
    password: String,
    role: crate::models::UserRole,
) -> Result<AdminUser> {
    // Verify admin user
    let admin_user = sqlx::query_as!(
        User,
        "SELECT id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, email_verification_token, password_reset_token, password_reset_expires, deletion_requested_at, deletion_approved_at, deletion_rejected_at, deletion_rejection_reason FROM users WHERE id = $1 AND is_active = true",
        admin_user_id
    )
    .fetch_one(db_pool)
    .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can create users"));
    }

    // Check if user already exists with the same email or phone
    if let Some(email) = &email {
        let existing_user: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM users WHERE email = $1 AND is_active = true"
        )
        .bind(email)
        .fetch_optional(db_pool)
        .await?;

        if existing_user.is_some() {
            return Err(anyhow::anyhow!("User with this email already exists"));
        }
    }

    if let Some(phone) = &phone {
        let existing_user: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM users WHERE phone = $1 AND is_active = true"
        )
        .bind(phone)
        .fetch_optional(db_pool)
        .await?;

        if existing_user.is_some() {
            return Err(anyhow::anyhow!("User with this phone already exists"));
        }
    }

    // Hash the password
    let password_hash = crate::utils::hash_password(&password)
        .map_err(|e| anyhow::anyhow!("Password hashing failed: {:?}", e))?;

    // Generate a new UUID for the user
    let user_id = Uuid::new_v4();

    // Insert the new user into the database
    let user: AdminUser = sqlx::query_as!(
        AdminUser,
        "INSERT INTO users (id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) 
         RETURNING id, first_name, last_name, email, phone, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, deletion_requested_at, deletion_approved_at, deletion_rejected_at",
        user_id,
        &first_name,
        &last_name,
        &email,
        &phone,
        &password_hash,
        true, // Admin-created users are automatically verified
        true, // is_active = true
        role
    )
    .fetch_one(db_pool)
    .await?;

    Ok(user)
}

pub async fn delete_user(
    db_pool: &Pool<Postgres>,
    admin_user_id: Uuid,
    user_id: Uuid,
) -> Result<()> {
    // Verify admin user
    let admin_user = sqlx::query_as!(
        User,
        "SELECT id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role as \"role: UserRole\", created_at, updated_at, email_verification_token, password_reset_token, password_reset_expires, deletion_requested_at, deletion_approved_at, deletion_rejected_at, deletion_rejection_reason FROM users WHERE id = $1 AND is_active = true",
        admin_user_id
    )
    .fetch_one(db_pool)
    .await?;

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(anyhow::anyhow!("Only admins can delete users"));
    }

    // Prevent admin from deleting themselves
    if user_id == admin_user_id {
        return Err(anyhow::anyhow!("Admin cannot delete their own account"));
    }

    // Soft delete the user (set is_active to false)
    sqlx::query("UPDATE users SET is_active = false, updated_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(db_pool)
        .await?;

    Ok(())
}
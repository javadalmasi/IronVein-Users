use crate::{
    models::{
        AddToHistoryRequest, AddToPlaylistRequest, CreatePlaylistRequest, LoginResponse,
        LoginUserRequest, RegisterUserRequest, ToggleSubscriptionRequest, UpdatePlaylistRequest, User,
        UserResponse, UserRole,
    },
    utils::{generate_verification_token, generate_jwt, generate_password_reset_token, hash_password, verify_password},
};
use anyhow::Result;
use argon2::password_hash::Error as PasswordHashError;
use std::env;
use chrono::Utc;

use rand::distributions::Alphanumeric;
use rand::{thread_rng, Rng};
use serde_json::Value;
use sqlx::{Pool, Postgres};
use uuid::Uuid;

// Import submodules
pub mod session;
pub mod account_deletion;
pub mod s3_backup;
pub mod admin;

pub async fn register_user(
    db_pool: &Pool<Postgres>,
    input: RegisterUserRequest,
) -> Result<LoginResponse> {
    // Validate that either email or phone is provided
    if input.email.is_none() && input.phone.is_none() {
        return Err(anyhow::anyhow!("Either email or phone is required"));
    }

    // Check if user already exists with the same email or phone
    if let Some(email) = &input.email {
        let existing_user: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM users WHERE email = $1 AND is_active = true"
        )
        .bind(email)
        .fetch_optional(db_pool)
        .await?;

        if existing_user.is_some() {
            return Err(anyhow::anyhow!("User with this email already exists"));
        }
    }

    if let Some(phone) = &input.phone {
        let existing_user: Option<(Uuid,)> = sqlx::query_as(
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
    let password_hash = hash_password(&input.password)
        .map_err(|e| anyhow::anyhow!("Password hashing failed: {:?}", e))?;

    // Generate verification token
    let verification_token = generate_verification_token();

    // Generate a new UUID for the user
    let user_id = Uuid::new_v4();

    // Insert the new user into the database
    let user: User = sqlx::query_as(
        "INSERT INTO users (id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role, email_verification_token) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) 
         RETURNING *"
    )
    .bind(user_id)
    .bind(&input.first_name)
    .bind(&input.last_name)
    .bind(&input.email)
    .bind(&input.phone)
    .bind(&password_hash)
    .bind(false) // is_verified = false initially
    .bind(true)  // is_active = true initially
    .bind(UserRole::User)
    .bind(&verification_token)
    .fetch_one(db_pool)
    .await?;

    // Create default playlists for the user
    create_default_playlists(db_pool, user_id).await?;

    // For now, skip sending verification email - would be implemented in production
    // In a real application, you would send the verification email here
    println!("Verification token for {}: {}", user.email.as_deref().unwrap_or("unknown"), verification_token);

    // Generate JWT token
    let token = generate_jwt(user.id.to_string())?;

    let user_response = UserResponse {
        id: user.id,
        first_name: user.first_name,
        last_name: user.last_name,
        email: user.email,
        phone: user.phone,
        is_verified: user.is_verified,
        role: user.role,
        created_at: user.created_at,
    };

    Ok(LoginResponse {
        token,
        user: user_response,
    })
}

async fn create_default_playlists(db_pool: &Pool<Postgres>, user_id: Uuid) -> Result<()> {
    // Create "Watch Later" playlist
    sqlx::query(
        "INSERT INTO playlists (id, user_id, name, description, is_public) 
         VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind("Watch Later")
    .bind("Videos you want to watch later")
    .bind(false)
    .execute(db_pool)
    .await?;

    // Create "Default Playlist" 
    sqlx::query(
        "INSERT INTO playlists (id, user_id, name, description, is_public) 
         VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind("Default Playlist")
    .bind("Your default playlist")
    .bind(false)
    .execute(db_pool)
    .await?;

    Ok(())
}



pub async fn login_user(
    db_pool: &Pool<Postgres>,
    input: LoginUserRequest,
) -> Result<LoginResponse> {
    // Find user by email or phone
    let user: Option<User> = if let Some(email) = &input.email {
        sqlx::query_as("SELECT * FROM users WHERE email = $1 AND is_active = true")
            .bind(email)
            .fetch_optional(db_pool)
            .await?
    } else if let Some(phone) = &input.phone {
        sqlx::query_as("SELECT * FROM users WHERE phone = $1 AND is_active = true")
            .bind(phone)
            .fetch_optional(db_pool)
            .await?
    } else {
        return Err(anyhow::anyhow!("Either email or phone must be provided"));
    };

    let user = user.ok_or_else(|| anyhow::anyhow!("Invalid credentials"))?;

    // Verify password
    let is_valid = verify_password(&input.password, &user.password_hash)
        .map_err(|_| anyhow::anyhow!("Password verification failed"))?;

    if !is_valid {
        return Err(anyhow::anyhow!("Invalid credentials"));
    }

    // Generate JWT token
    let token = generate_jwt(user.id.to_string())?;

    let user_response = UserResponse {
        id: user.id,
        first_name: user.first_name,
        last_name: user.last_name,
        email: user.email,
        phone: user.phone,
        is_verified: user.is_verified,
        role: user.role,
        created_at: user.created_at,
    };

    Ok(LoginResponse {
        token,
        user: user_response,
    })
}

pub async fn verify_email(db_pool: &Pool<Postgres>, token: &str) -> Result<User> {
    // Find user by verification token
    let user: Option<User> = sqlx::query_as(
        "SELECT * FROM users WHERE email_verification_token = $1 AND is_active = true"
    )
    .bind(token)
    .fetch_optional(db_pool)
    .await?;

    let mut user = user.ok_or_else(|| anyhow::anyhow!("Invalid verification token"))?;

    if user.is_verified {
        return Err(anyhow::anyhow!("Email already verified"));
    }

    // Update user to verified
    sqlx::query(
        "UPDATE users SET is_verified = true, email_verification_token = NULL WHERE id = $1"
    )
    .bind(user.id)
    .execute(db_pool)
    .await?;

    user.is_verified = true;
    user.email_verification_token = None;

    Ok(user)
}

pub async fn request_password_reset(db_pool: &Pool<Postgres>, email: &str) -> Result<()> {
    // Find user by email
    let user: Option<User> = sqlx::query_as("SELECT * FROM users WHERE email = $1 AND is_active = true")
        .bind(email)
        .fetch_optional(db_pool)
        .await?;

    let user = user.ok_or_else(|| anyhow::anyhow!("User not found"))?;

    // Generate password reset token
    let reset_token = generate_password_reset_token();
    let reset_expires = Utc::now() + chrono::Duration::minutes(15); // 15 minutes expiry

    // Update user with reset token and expiry
    sqlx::query(
        "UPDATE users SET password_reset_token = $1, password_reset_expires = $2 WHERE id = $3"
    )
    .bind(&reset_token)
    .bind(reset_expires)
    .bind(user.id)
    .execute(db_pool)
    .await?;

    // Create password reset record
    create_password_reset_token(db_pool, user.id, &reset_token).await?;

    // Send password reset email
    let mut variables = std::collections::HashMap::new();
    variables.insert("user.first_name".to_string(), user.first_name.clone());
    variables.insert("user.last_name".to_string(), user.last_name.clone());
    variables.insert("user.email".to_string(), user.email.clone().unwrap_or_default());
    variables.insert("reset_link".to_string(), format!("{}?token={}", 
        env::var("RESET_PASSWORD_URL").unwrap_or_else(|_| "http://localhost:8080/reset-password".to_string()), 
        reset_token
    ));

    match send_email(db_pool, "password_reset", &user.email.clone().unwrap_or_default(), variables).await {
        Ok(()) => {
            println!("Password reset email sent to: {}", &user.email.unwrap());
        }
        Err(e) => {
            eprintln!("Failed to send password reset email: {}", e);
            // Still return Ok even if email sending fails, as the token was created successfully
        }
    }

    Ok(())
}

pub async fn reset_password(
    db_pool: &Pool<Postgres>,
    token: &str,
    new_password: &str,
) -> Result<()> {
    // Find user by password reset token
    let user: Option<User> = sqlx::query_as(
        "SELECT * FROM users WHERE password_reset_token = $1 AND password_reset_expires > $2 AND is_active = true"
    )
    .bind(token)
    .bind(Utc::now())
    .fetch_optional(db_pool)
    .await?;

    let user = user.ok_or_else(|| anyhow::anyhow!("Invalid or expired reset token"))?;

    // Hash the new password
    let password_hash = hash_password(new_password)
        .map_err(|e| anyhow::anyhow!("Password hashing failed: {:?}", e))?;

    // Update user's password and clear reset token
    sqlx::query(
        "UPDATE users SET password_hash = $1, password_reset_token = NULL, password_reset_expires = NULL WHERE id = $2"
    )
    .bind(&password_hash)
    .bind(user.id)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn get_user_profile(db_pool: &Pool<Postgres>, user_id: Uuid) -> Result<User> {
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(user_id)
        .fetch_one(db_pool)
        .await?;

    Ok(user)
}

pub async fn update_user_profile(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    first_name: Option<String>,
    last_name: Option<String>,
    email: Option<String>,
) -> Result<User> {
    // Check if the new email is already taken by another user
    if let Some(ref new_email) = email {
        let existing_user: Option<(Uuid,)> = sqlx::query_as(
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

    // Get the updated user
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(user_id)
        .fetch_one(db_pool)
        .await?;

    Ok(user)
}

pub async fn create_playlist(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    input: CreatePlaylistRequest,
) -> Result<crate::models::Playlist> {
    let playlist_id = Uuid::new_v4();
    
    let playlist: crate::models::Playlist = sqlx::query_as(
        "INSERT INTO playlists (id, user_id, name, description, is_public) 
         VALUES ($1, $2, $3, $4, $5) 
         RETURNING *"
    )
    .bind(playlist_id)
    .bind(user_id)
    .bind(&input.name)
    .bind(&input.description)
    .bind(input.is_public.unwrap_or(false))
    .fetch_one(db_pool)
    .await?;

    Ok(playlist)
}

pub async fn get_user_playlists(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<Vec<crate::models::Playlist>> {
    let playlists = sqlx::query_as(
        "SELECT * FROM playlists WHERE user_id = $1 ORDER BY created_at DESC"
    )
    .bind(user_id)
    .fetch_all(db_pool)
    .await?;

    Ok(playlists)
}

pub async fn update_playlist(
    db_pool: &Pool<Postgres>,
    playlist_id: Uuid,
    user_id: Uuid,
    input: UpdatePlaylistRequest,
) -> Result<crate::models::Playlist> {
    // Update the playlist with the provided fields - use a fixed query structure
    // This handles all possible combinations of updates in a single query
    let query = "
        UPDATE playlists 
        SET 
            name = COALESCE($1, name),
            description = COALESCE($2, description),
            is_public = COALESCE($3, is_public),
            updated_at = NOW()
        WHERE id = $4 AND user_id = $5
    ";

    sqlx::query(query)
        .bind(input.name.as_deref())
        .bind(input.description.as_deref())
        .bind(input.is_public)
        .bind(playlist_id)
        .bind(user_id)
        .execute(db_pool)
        .await?;

    // Get the updated playlist
    let playlist: crate::models::Playlist = sqlx::query_as(
        "SELECT * FROM playlists WHERE id = $1 AND user_id = $2"
    )
    .bind(playlist_id)
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    Ok(playlist)
}

pub async fn add_video_to_playlist(
    db_pool: &Pool<Postgres>,
    playlist_id: Uuid,
    user_id: Uuid,
    input: AddToPlaylistRequest,
) -> Result<()> {
    // Check if playlist belongs to user
    let playlist_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM playlists WHERE id = $1 AND user_id = $2)"
    )
    .bind(playlist_id)
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    if !playlist_exists {
        return Err(anyhow::anyhow!("Playlist not found or doesn't belong to user"));
    }

    // Get the max position to add the video at the end if no position is specified
    let position = if let Some(pos) = input.position {
        pos
    } else {
        let max_position: Option<i32> = sqlx::query_scalar(
            "SELECT COALESCE(MAX(position), -1) FROM playlist_videos WHERE playlist_id = $1"
        )
        .bind(playlist_id)
        .fetch_one(db_pool)
        .await?;
        
        max_position.unwrap_or(-1) + 1
    };

    // Add video to playlist
    sqlx::query(
        "INSERT INTO playlist_videos (playlist_id, video_id, position) 
         VALUES ($1, $2, $3) 
         ON CONFLICT (playlist_id, video_id) DO UPDATE SET position = $3"
    )
    .bind(playlist_id)
    .bind(&input.video_id)
    .bind(position)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn remove_video_from_playlist(
    db_pool: &Pool<Postgres>,
    playlist_id: Uuid,
    user_id: Uuid,
    video_id: &str,
) -> Result<()> {
    // Check if playlist belongs to user
    let playlist_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM playlists WHERE id = $1 AND user_id = $2)"
    )
    .bind(playlist_id)
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    if !playlist_exists {
        return Err(anyhow::anyhow!("Playlist not found or doesn't belong to user"));
    }

    // Remove video from playlist
    sqlx::query(
        "DELETE FROM playlist_videos WHERE playlist_id = $1 AND video_id = $2"
    )
    .bind(playlist_id)
    .bind(video_id)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn get_user_history(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<Vec<crate::models::WatchHistory>> {
    let history = sqlx::query_as(
        "SELECT * FROM watch_history WHERE user_id = $1 ORDER BY watched_at DESC"
    )
    .bind(user_id)
    .fetch_all(db_pool)
    .await?;

    Ok(history)
}

pub async fn add_to_watch_history(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    input: AddToHistoryRequest,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO watch_history (user_id, video_id, progress) 
         VALUES ($1, $2, $3) 
         ON CONFLICT (user_id, video_id) DO UPDATE SET progress = $3, watched_at = NOW()"
    )
    .bind(user_id)
    .bind(&input.video_id)
    .bind(input.progress)
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn toggle_subscription(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    channel_id: &str,
    should_subscribe: bool,
) -> Result<()> {
    if should_subscribe {
        // Subscribe to channel
        sqlx::query(
            "INSERT INTO subscriptions (user_id, channel_id) VALUES ($1, $2) 
             ON CONFLICT (user_id, channel_id) DO NOTHING"
        )
        .bind(user_id)
        .bind(channel_id)
        .execute(db_pool)
        .await?;
    } else {
        // Unsubscribe from channel
        sqlx::query(
            "DELETE FROM subscriptions WHERE user_id = $1 AND channel_id = $2"
        )
        .bind(user_id)
        .bind(channel_id)
        .execute(db_pool)
        .await?;
    }

    Ok(())
}

pub async fn get_user_subscriptions(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<Vec<String>> {
    let subscriptions: Vec<(String,)> = sqlx::query_as(
        "SELECT channel_id FROM subscriptions WHERE user_id = $1 ORDER BY subscribed_at DESC"
    )
    .bind(user_id)
    .fetch_all(db_pool)
    .await?;

    Ok(subscriptions.into_iter().map(|(id,)| id).collect())
}

pub async fn admin_get_all_users(
    db_pool: &Pool<Postgres>,
    page: i32,
    limit: i32,
    search: Option<String>,
) -> Result<(Vec<crate::models::User>, i64)> {
    let offset = (page - 1) * limit;
    
    let users;
    let total: (i64,);
    
    if let Some(search_term) = search {
        let search_pattern = format!("%{}%", search_term);
        // Query with search
        users = sqlx::query_as(
            "SELECT * FROM users WHERE is_active = true AND (first_name ILIKE $3 OR last_name ILIKE $3 OR email ILIKE $3 OR phone ILIKE $3) ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .bind(&search_pattern)
        .fetch_all(db_pool)
        .await?;
        
        // Count query with search
        total = sqlx::query_as(
            "SELECT COUNT(*) FROM users WHERE is_active = true AND (first_name ILIKE $1 OR last_name ILIKE $1 OR email ILIKE $1 OR phone ILIKE $1)"
        )
        .bind(&search_pattern)
        .fetch_one(db_pool)
        .await?;
    } else {
        // Query without search
        users = sqlx::query_as(
            "SELECT * FROM users WHERE is_active = true ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(db_pool)
        .await?;
        
        // Count query without search
        total = sqlx::query_as(
            "SELECT COUNT(*) FROM users WHERE is_active = true"
        )
        .fetch_one(db_pool)
        .await?;
    }
    
    Ok((users, total.0))
}

pub async fn admin_get_single_user(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<crate::models::User> {
    let user: crate::models::User = sqlx::query_as(
        "SELECT * FROM users WHERE id = $1 AND is_active = true"
    )
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    Ok(user)
}

pub async fn admin_update_single_user(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    first_name: Option<String>,
    last_name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    is_active: Option<bool>,
    role: Option<crate::models::UserRole>,
) -> Result<crate::models::User> {
    // Check if the new email is already taken by another user
    if let Some(ref new_email) = email {
        let existing_user: Option<(Uuid,)> = sqlx::query_as(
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
    let user: crate::models::User = sqlx::query_as(
        "SELECT * FROM users WHERE id = $1 AND is_active = true"
    )
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    Ok(user)
}

pub async fn admin_delete_single_user(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    admin_user_id: Uuid,
) -> Result<()> {
    // Prevent admin from deleting themselves
    if user_id == admin_user_id {
        return Err(anyhow::anyhow!("Admin cannot delete their own account"));
    }

    sqlx::query("UPDATE users SET is_active = false WHERE id = $1")
        .bind(user_id)
        .execute(db_pool)
        .await?;

    Ok(())
}

pub async fn admin_create_single_user(
    db_pool: &Pool<Postgres>,
    first_name: String,
    last_name: String,
    email: String,
    phone: Option<String>,
    password: String,
    role: UserRole,
) -> Result<crate::models::User> {
    // Check if user already exists with the same email or phone
    let existing_user: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM users WHERE (email = $1 OR phone = $2) AND is_active = true"
    )
    .bind(&email)
    .bind(&phone)
    .fetch_optional(db_pool)
    .await?;

    if existing_user.is_some() {
        return Err(anyhow::anyhow!("User with this email or phone already exists"));
    }

    // Hash the password
    let password_hash = hash_password(&password)
        .map_err(|e| anyhow::anyhow!("Password hashing failed: {:?}", e))?;

    // Generate a new UUID for the user
    let user_id = Uuid::new_v4();

    // Insert the new user into the database
    let user: User = sqlx::query_as(
        "INSERT INTO users (id, first_name, last_name, email, phone, password_hash, is_verified, is_active, role) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) 
         RETURNING *"
    )
    .bind(user_id)
    .bind(&first_name)
    .bind(&last_name)
    .bind(&email)
    .bind(&phone)
    .bind(&password_hash)
    .bind(true) // Admin-created users are automatically verified
    .bind(true)  // is_active = true
    .bind(role)
    .fetch_one(db_pool)
    .await?;

    // Create default playlists for the user
    create_default_playlists(db_pool, user_id).await?;

    Ok(user)
}

pub async fn get_playlist(
    db_pool: &Pool<Postgres>,
    playlist_id: Uuid,
    user_id: Uuid,
) -> Result<crate::models::Playlist> {
    let playlist: crate::models::Playlist = sqlx::query_as(
        "SELECT * FROM playlists WHERE id = $1 AND user_id = $2"
    )
    .bind(playlist_id)
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    Ok(playlist)
}

pub async fn delete_playlist(
    db_pool: &Pool<Postgres>,
    playlist_id: Uuid,
    user_id: Uuid,
) -> Result<()> {
    // Check if playlist belongs to user
    let playlist_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM playlists WHERE id = $1 AND user_id = $2)"
    )
    .bind(playlist_id)
    .bind(user_id)
    .fetch_one(db_pool)
    .await?;

    if !playlist_exists {
        return Err(anyhow::anyhow!("Playlist not found or doesn't belong to user"));
    }

    // Delete the playlist (and its videos due to CASCADE)
    sqlx::query("DELETE FROM playlists WHERE id = $1 AND user_id = $2")
        .bind(playlist_id)
        .bind(user_id)
        .execute(db_pool)
        .await?;

    Ok(())
}

// Function to send email using SMTP settings and email templates
pub async fn send_email(
    db_pool: &Pool<Postgres>,
    template_name: &str,
    recipient: &str,
    variables: std::collections::HashMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
    use lettre::{Message, SmtpTransport, Transport};
    use crate::utils::replace_template_placeholders;
    
    // Get email template
    let template = get_email_template_by_name(db_pool, template_name).await?
        .ok_or_else(|| anyhow::anyhow!("Email template '{}' not found", template_name))?;
    
    // Get SMTP settings
    let smtp_settings = get_smtp_settings(db_pool).await?
        .ok_or_else(|| anyhow::anyhow!("SMTP settings not configured"))?;
    
    // Replace placeholders in the template
    let subject = replace_template_placeholders(&template.subject, &variables);
    let body = replace_template_placeholders(&template.body, &variables);
    
    // Create email message with HTML content
    let email = Message::builder()
        .from(format!("{} <{}>", smtp_settings.sender_name, smtp_settings.sender_email).parse()?)
        .to(recipient.parse()?)
        .header(lettre::message::header::ContentType::TEXT_HTML)
        .subject(subject)
        .body(body)?;
    
    // Configure SMTP transport
    let mailer = lettre::SmtpTransport::relay(&smtp_settings.host)?
        .credentials(lettre::transport::smtp::authentication::Credentials::new(
            smtp_settings.username.clone(),
            smtp_settings.password.clone(),
        ))
        .port(smtp_settings.port as u16)
        .build();
    
    // Send the email
    mailer.send(&email)?;
    
    Ok(())
}

// Function to send OTP via SMS
pub async fn send_otp_sms(
    db_pool: &Pool<Postgres>,
    recipient: &str,
    otp_code: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::utils::send_otp_sms as send_sms;
    
    // Get SMS settings
    let sms_settings = get_sms_settings(db_pool).await?
        .ok_or_else(|| anyhow::anyhow!("SMS settings not configured"))?;
    
    // Send SMS using national SMS API
    send_sms(&sms_settings.api_key, recipient, otp_code).await?;
    
    Ok(())
}

// Function to get SMS credit
pub async fn get_sms_credit(
    db_pool: &Pool<Postgres>,
) -> Result<i32, Box<dyn std::error::Error>> {
    use crate::utils::get_sms_credit as get_credit;
    
    // Get SMS settings
    let sms_settings = get_sms_settings(db_pool).await?
        .ok_or_else(|| anyhow::anyhow!("SMS settings not configured"))?;
    
    // Get SMS credit from API
    let credit = get_credit(&sms_settings.api_key).await?;
    
    Ok(credit)
}

// SMTP Settings functions
pub async fn get_smtp_settings(db_pool: &Pool<Postgres>) -> Result<Option<crate::models::SmtpSetting>> {
    let smtp_setting = sqlx::query_as(
        "SELECT * FROM smtp_settings ORDER BY id DESC LIMIT 1"
    )
    .fetch_optional(db_pool)
    .await?;
    
    Ok(smtp_setting)
}

pub async fn create_smtp_setting(
    db_pool: &Pool<Postgres>,
    host: &str,
    port: i32,
    username: &str,
    password: &str,
    sender_name: &str,
    sender_email: &str,
) -> Result<crate::models::SmtpSetting> {
    let smtp_setting = sqlx::query_as(
        "INSERT INTO smtp_settings (host, port, username, password, sender_name, sender_email) 
         VALUES ($1, $2, $3, $4, $5, $6) 
         RETURNING *"
    )
    .bind(host)
    .bind(port)
    .bind(username)
    .bind(password)
    .bind(sender_name)
    .bind(sender_email)
    .fetch_one(db_pool)
    .await?;

    Ok(smtp_setting)
}

pub async fn update_smtp_setting(
    db_pool: &Pool<Postgres>,
    id: i32,
    host: Option<&str>,
    port: Option<i32>,
    username: Option<&str>,
    password: Option<&str>,
    sender_name: Option<&str>,
    sender_email: Option<&str>,
) -> Result<crate::models::SmtpSetting> {
    let query = "
        UPDATE smtp_settings 
        SET 
            host = COALESCE($1, host),
            port = COALESCE($2, port),
            username = COALESCE($3, username),
            password = COALESCE($4, password),
            sender_name = COALESCE($5, sender_name),
            sender_email = COALESCE($6, sender_email),
            updated_at = NOW()
        WHERE id = $7
        RETURNING *
    ";

    let smtp_setting = sqlx::query_as(query)
        .bind(host)
        .bind(port)
        .bind(username)
        .bind(password)
        .bind(sender_name)
        .bind(sender_email)
        .bind(id)
        .fetch_one(db_pool)
        .await?;

    Ok(smtp_setting)
}

// Email Template functions
pub async fn get_email_template_by_name(
    db_pool: &Pool<Postgres>,
    name: &str,
) -> Result<Option<crate::models::EmailTemplate>> {
    let template = sqlx::query_as(
        "SELECT * FROM email_templates WHERE name = $1"
    )
    .bind(name)
    .fetch_optional(db_pool)
    .await?;
    
    Ok(template)
}

pub async fn get_all_email_templates(
    db_pool: &Pool<Postgres>,
) -> Result<Vec<crate::models::EmailTemplate>> {
    let templates = sqlx::query_as(
        "SELECT * FROM email_templates ORDER BY name"
    )
    .fetch_all(db_pool)
    .await?;
    
    Ok(templates)
}

pub async fn create_email_template(
    db_pool: &Pool<Postgres>,
    name: &str,
    subject: &str,
    body: &str,
) -> Result<crate::models::EmailTemplate> {
    let template = sqlx::query_as(
        "INSERT INTO email_templates (name, subject, body) 
         VALUES ($1, $2, $3) 
         RETURNING *"
    )
    .bind(name)
    .bind(subject)
    .bind(body)
    .fetch_one(db_pool)
    .await?;

    Ok(template)
}

pub async fn update_email_template(
    db_pool: &Pool<Postgres>,
    id: i32,
    name: Option<&str>,
    subject: Option<&str>,
    body: Option<&str>,
) -> Result<crate::models::EmailTemplate> {
    let query = "
        UPDATE email_templates 
        SET 
            name = COALESCE($1, name),
            subject = COALESCE($2, subject),
            body = COALESCE($3, body),
            updated_at = NOW()
        WHERE id = $4
        RETURNING *
    ";

    let template = sqlx::query_as(query)
        .bind(name)
        .bind(subject)
        .bind(body)
        .bind(id)
        .fetch_one(db_pool)
        .await?;

    Ok(template)
}

// SMS Settings functions
pub async fn get_sms_settings(db_pool: &Pool<Postgres>) -> Result<Option<crate::models::SmsSetting>> {
    let sms_setting = sqlx::query_as(
        "SELECT * FROM sms_settings ORDER BY id DESC LIMIT 1"
    )
    .fetch_optional(db_pool)
    .await?;
    
    Ok(sms_setting)
}

pub async fn create_sms_setting(
    db_pool: &Pool<Postgres>,
    api_key: &str,
) -> Result<crate::models::SmsSetting> {
    let sms_setting = sqlx::query_as(
        "INSERT INTO sms_settings (api_key) 
         VALUES ($1) 
         RETURNING *"
    )
    .bind(api_key)
    .fetch_one(db_pool)
    .await?;

    Ok(sms_setting)
}

pub async fn update_sms_setting(
    db_pool: &Pool<Postgres>,
    id: i32,
    api_key: Option<&str>,
) -> Result<crate::models::SmsSetting> {
    let query = "
        UPDATE sms_settings 
        SET 
            api_key = COALESCE($1, api_key),
            updated_at = NOW()
        WHERE id = $2
        RETURNING *
    ";

    let sms_setting = sqlx::query_as(query)
        .bind(api_key)
        .bind(id)
        .fetch_one(db_pool)
        .await?;

    Ok(sms_setting)
}

// Password Reset functions
pub async fn create_password_reset_token(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    token: &str,
) -> Result<crate::models::PasswordReset> {
    let expires_at = Utc::now() + chrono::Duration::minutes(15); // 15 minutes expiry
    
    let password_reset = sqlx::query_as(
        "INSERT INTO password_resets (user_id, token, expires_at) 
         VALUES ($1, $2, $3) 
         RETURNING *"
    )
    .bind(user_id)
    .bind(token)
    .bind(expires_at)
    .fetch_one(db_pool)
    .await?;

    Ok(password_reset)
}

pub async fn verify_password_reset_token(
    db_pool: &Pool<Postgres>,
    token: &str,
) -> Result<crate::models::PasswordReset> {
    let password_reset = sqlx::query_as(
        "SELECT * FROM password_resets WHERE token = $1 AND expires_at > $2"
    )
    .bind(token)
    .bind(Utc::now())
    .fetch_one(db_pool)
    .await?;

    Ok(password_reset)
}

pub async fn delete_password_reset_token(
    db_pool: &Pool<Postgres>,
    token: &str,
) -> Result<()> {
    sqlx::query(
        "DELETE FROM password_resets WHERE token = $1"
    )
    .bind(token)
    .execute(db_pool)
    .await?;

    Ok(())
}
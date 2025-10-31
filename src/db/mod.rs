use sqlx::{PgPool, migrate};

pub async fn init_db(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPool::connect(database_url).await?;
    
    // Run migrations - use the correct path for Docker build environment
    migrate!("./migrations").run(&pool).await?;
    
    Ok(pool)
}

// Function to get all active sessions for a user
pub async fn get_user_sessions(db_pool: &PgPool, user_id: uuid::Uuid) -> Result<Vec<crate::models::Session>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::Session,
        "SELECT id, user_id, token, user_agent, ip_address, created_at, expires_at, is_active, updated_at FROM sessions WHERE user_id = $1 AND is_active = true ORDER BY created_at DESC",
        user_id
    )
    .fetch_all(db_pool)
    .await
}

// Function to deactivate a specific session
pub async fn deactivate_session(db_pool: &PgPool, session_id: uuid::Uuid, user_id: uuid::Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sessions SET is_active = false, updated_at = NOW() WHERE id = $1 AND user_id = $2",
        session_id,
        user_id
    )
    .execute(db_pool)
    .await?;
    
    Ok(())
}

// Function to deactivate all sessions for a user except current one
pub async fn deactivate_all_sessions_except_current(db_pool: &PgPool, user_id: uuid::Uuid, current_session_id: uuid::Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sessions SET is_active = false, updated_at = NOW() WHERE user_id = $1 AND id != $2",
        user_id,
        current_session_id
    )
    .execute(db_pool)
    .await?;
    
    Ok(())
}

// Function to deactivate all sessions for a user
pub async fn deactivate_all_user_sessions(db_pool: &PgPool, user_id: uuid::Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sessions SET is_active = false, updated_at = NOW() WHERE user_id = $1",
        user_id
    )
    .execute(db_pool)
    .await?;
    
    Ok(())
}

// Function to create a new session
pub async fn create_session(
    db_pool: &PgPool,
    user_id: uuid::Uuid,
    token: &str,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<crate::models::Session, sqlx::Error> {
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(24); // 24 hours expiry
    
    sqlx::query_as!(
        crate::models::Session,
        "INSERT INTO sessions (user_id, token, user_agent, ip_address, expires_at) VALUES ($1, $2, $3, $4, $5) RETURNING id, user_id, token, user_agent, ip_address, created_at, expires_at, is_active, updated_at",
        user_id,
        token,
        user_agent,
        ip_address,
        expires_at
    )
    .fetch_one(db_pool)
    .await
}

// Function to get a session by token
pub async fn get_session_by_token(db_pool: &PgPool, token: &str) -> Result<Option<crate::models::Session>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::Session,
        "SELECT id, user_id, token, user_agent, ip_address, created_at, expires_at, is_active, updated_at FROM sessions WHERE token = $1 AND is_active = true AND expires_at > NOW()",
        token
    )
    .fetch_optional(db_pool)
    .await
}

// Function to delete expired sessions
pub async fn cleanup_expired_sessions(db_pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM sessions WHERE expires_at < NOW()"
    )
    .execute(db_pool)
    .await?;
    
    Ok(())
}
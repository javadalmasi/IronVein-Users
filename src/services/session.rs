use crate::{
    models::{Session, SessionResponse},
};
use anyhow::Result;
use sqlx::{Pool, Postgres};
use uuid::Uuid;
use chrono::{Utc, Duration};
use ipnetwork::IpNetwork;

pub async fn get_user_sessions(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<Vec<SessionResponse>> {
    let sessions: Vec<Session> = sqlx::query_as!(
        Session,
        "SELECT id, user_id, token, user_agent, ip_address, created_at, expires_at, is_active, updated_at
         FROM sessions 
         WHERE user_id = $1 AND is_active = true 
         ORDER BY created_at DESC",
        user_id
    )
    .fetch_all(db_pool)
    .await?;

    let session_responses: Vec<SessionResponse> = sessions
        .into_iter()
        .map(|session| SessionResponse {
            id: session.id,
            user_agent: session.user_agent,
            ip_address: session.ip_address.map(|ip| ip.to_string()),
            created_at: session.created_at,
            expires_at: session.expires_at,
            is_active: session.is_active,
        })
        .collect();

    Ok(session_responses)
}

pub async fn deactivate_session(
    db_pool: &Pool<Postgres>,
    session_id: Uuid,
    user_id: Uuid,
) -> Result<()> {
    sqlx::query!(
        "UPDATE sessions 
         SET is_active = false, updated_at = NOW()
         WHERE id = $1 AND user_id = $2",
        session_id,
        user_id
    )
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn deactivate_all_sessions_except_current(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    current_session_id: Uuid,
) -> Result<()> {
    sqlx::query!(
        "UPDATE sessions 
         SET is_active = false, updated_at = NOW()
         WHERE user_id = $1 AND id != $2",
        user_id,
        current_session_id
    )
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn deactivate_all_user_sessions(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
) -> Result<()> {
    sqlx::query!(
        "UPDATE sessions 
         SET is_active = false, updated_at = NOW()
         WHERE user_id = $1",
        user_id
    )
    .execute(db_pool)
    .await?;

    Ok(())
}

pub async fn create_session(
    db_pool: &Pool<Postgres>,
    user_id: Uuid,
    token: &str,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<Session> {
    let expires_at = Utc::now() + Duration::hours(24); // 24 hours expiry
    
    // Convert string IP to IpNetwork if provided
    let ip_network: Option<IpNetwork> = ip_address.and_then(|ip| ip.parse().ok());
    
    let session = sqlx::query_as!(
        Session,
        "INSERT INTO sessions (user_id, token, user_agent, ip_address, expires_at) 
         VALUES ($1, $2, $3, $4, $5) 
         RETURNING id, user_id, token, user_agent, ip_address, created_at, expires_at, is_active, updated_at",
        user_id,
        token,
        user_agent,
        ip_network as Option<IpNetwork>,
        expires_at
    )
    .fetch_one(db_pool)
    .await?;

    Ok(session)
}

pub async fn get_session_by_token(
    db_pool: &Pool<Postgres>,
    token: &str,
) -> Result<Option<Session>> {
    let session = sqlx::query_as!(
        Session,
        "SELECT id, user_id, token, user_agent, ip_address, created_at, expires_at, is_active, updated_at
         FROM sessions 
         WHERE token = $1 AND is_active = true AND expires_at > $2",
        token,
        Utc::now()
    )
    .fetch_optional(db_pool)
    .await?;

    Ok(session)
}

pub async fn cleanup_expired_sessions(db_pool: &Pool<Postgres>) -> Result<()> {
    sqlx::query!(
        "DELETE FROM sessions WHERE expires_at < $1",
        Utc::now()
    )
    .execute(db_pool)
    .await?;

    Ok(())
}
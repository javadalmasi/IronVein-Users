use crate::{
    models::{SessionResponse, ApiResponse},
    services,
};
use axum::{
    extract::{State, Path},
    response::Json,
    http::HeaderMap,
};
use sqlx::PgPool;
use uuid::Uuid;
use std::collections::HashMap;

// Get current user's sessions
pub async fn get_user_sessions(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<Json<ApiResponse<Vec<SessionResponse>>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::session::get_user_sessions(&state.db_pool, user_id).await {
        Ok(sessions) => Ok(Json(ApiResponse::success(
            Some(sessions),
            Some("Sessions retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Deactivate a specific session
pub async fn deactivate_session(
    Path(session_id): Path<String>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    let session_uuid = match Uuid::parse_str(&session_id) {
        Ok(uuid) => uuid,
        Err(_) => return Err(axum::http::StatusCode::BAD_REQUEST),
    };

    match services::session::deactivate_session(&state.db_pool, session_uuid, user_id).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("Session deactivated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Deactivate all sessions except current one
pub async fn deactivate_all_sessions(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Get current session ID from JWT token
    let current_session_id = match get_current_session_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::session::deactivate_all_sessions_except_current(&state.db_pool, user_id, current_session_id).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("All other sessions deactivated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Helper function to get current user ID from JWT token
async fn get_current_user_id(headers: &HeaderMap, _state: &crate::AppState) -> Result<Uuid, String> {
    let token = extract_token(headers).ok_or_else(|| "No token provided".to_string())?;
    
    match crate::utils::validate_jwt(&token) {
        Ok(claims) => {
            Uuid::parse_str(&claims.sub).map_err(|_| "Invalid user ID in token".to_string())
        }
        Err(_) => Err("Invalid or expired token".to_string()),
    }
}

// Helper function to get current session ID from JWT token
async fn get_current_session_id(headers: &HeaderMap, _state: &crate::AppState) -> Result<Uuid, String> {
    let token = extract_token(headers).ok_or_else(|| "No token provided".to_string())?;
    
    // For now, we'll just return a dummy UUID as the session ID
    // In a real implementation, you would extract the session ID from the token
    Ok(Uuid::nil())
}

// Extract JWT token from headers
fn extract_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            if value.starts_with("Bearer ") {
                Some(value[7..].to_string())
            } else {
                None
            }
        })
}
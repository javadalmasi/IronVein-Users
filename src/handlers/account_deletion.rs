use crate::{
    models::{RequestAccountDeletionRequest, ApproveAccountDeletionRequest, RejectAccountDeletionRequest, ApiResponse},
    services,
};
use axum::{
    extract::{State, Json},
    response::Json as AxumJson,
    http::HeaderMap,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

// Request account deletion
pub async fn request_account_deletion(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<RequestAccountDeletionRequest>,
) -> Result<AxumJson<ApiResponse<()>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::account_deletion::request_account_deletion(&state.db_pool, user_id, payload).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("Account deletion request submitted successfully".to_string()),
        ))),
        Err(e) => {
            eprintln!("Error requesting account deletion: {}", e);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

// Approve account deletion (admin only)
pub async fn approve_account_deletion(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<ApproveAccountDeletionRequest>,
) -> Result<AxumJson<ApiResponse<()>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::account_deletion::approve_account_deletion(&state.db_pool, admin_user_id, payload).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("Account deletion approved successfully".to_string()),
        ))),
        Err(e) => {
            eprintln!("Error approving account deletion: {}", e);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

// Reject account deletion (admin only)
pub async fn reject_account_deletion(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<RejectAccountDeletionRequest>,
) -> Result<AxumJson<ApiResponse<()>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::account_deletion::reject_account_deletion(&state.db_pool, admin_user_id, payload).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("Account deletion rejected successfully".to_string()),
        ))),
        Err(e) => {
            eprintln!("Error rejecting account deletion: {}", e);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

// Get pending deletion users (admin only)
pub async fn get_pending_deletion_users(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Vec<crate::models::User>>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::account_deletion::get_pending_deletion_users(&state.db_pool, admin_user_id).await {
        Ok(users) => Ok(AxumJson(ApiResponse::success(
            Some(users),
            Some("Pending deletion users retrieved successfully".to_string()),
        ))),
        Err(e) => {
            eprintln!("Error getting pending deletion users: {}", e);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

// Get user deletion status
pub async fn get_user_deletion_status(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Option<String>>>, axum::http::StatusCode> {
    // Get current user ID from JWT token
    let user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    match services::account_deletion::get_user_deletion_status(&state.db_pool, user_id).await {
        Ok(status) => Ok(AxumJson(ApiResponse::success(
            Some(status),
            Some("User deletion status retrieved successfully".to_string()),
        ))),
        Err(e) => {
            eprintln!("Error getting user deletion status: {}", e);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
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
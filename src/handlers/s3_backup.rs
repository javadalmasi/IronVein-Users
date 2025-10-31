use crate::{
    models::{S3Setting, CreateS3SettingRequest, UpdateS3SettingRequest, BackupInfo, RestoreBackupRequest, DeleteBackupRequest, TestS3ConnectionRequest, ApiResponse},
    services,
};
use axum::{
    extract::{State, Json, Path},
    response::Json as AxumJson,
    http::HeaderMap,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

// Get S3 settings (admin only)
pub async fn get_s3_settings(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Option<S3Setting>>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::s3_backup::get_s3_settings(&state.db_pool).await {
        Ok(s3_setting) => Ok(AxumJson(ApiResponse::success(
            Some(s3_setting),
            Some("S3 settings retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Create S3 setting (admin only)
pub async fn create_s3_setting(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<CreateS3SettingRequest>,
) -> Result<AxumJson<ApiResponse<S3Setting>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::s3_backup::create_s3_setting(&state.db_pool, payload).await {
        Ok(s3_setting) => Ok(AxumJson(ApiResponse::success(
            Some(s3_setting),
            Some("S3 settings created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Update S3 setting (admin only)
pub async fn update_s3_setting(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<UpdateS3SettingRequest>,
) -> Result<AxumJson<ApiResponse<S3Setting>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::s3_backup::update_s3_setting(&state.db_pool, id, payload).await {
        Ok(s3_setting) => Ok(AxumJson(ApiResponse::success(
            Some(s3_setting),
            Some("S3 settings updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Test S3 connection (admin only)
pub async fn test_s3_connection(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<TestS3ConnectionRequest>,
) -> Result<AxumJson<ApiResponse<bool>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::s3_backup::test_s3_connection(
        &payload.access_key,
        &payload.secret_key,
        &payload.bucket_name,
        &payload.region,
    ).await {
        Ok(success) => Ok(AxumJson(ApiResponse::success(
            Some(success),
            Some(if success {
                "S3 connection test successful".to_string()
            } else {
                "S3 connection test failed".to_string()
            }),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Create database backup (admin only)
pub async fn create_database_backup(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<String>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    // Get S3 settings
    let s3_setting = match services::s3_backup::get_s3_settings(&state.db_pool).await {
        Ok(Some(setting)) => setting,
        Ok(None) => return Err(axum::http::StatusCode::BAD_REQUEST),
        Err(_) => return Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    };

    match services::s3_backup::create_database_backup(&state.db_pool, &s3_setting).await {
        Ok(backup_filename) => Ok(AxumJson(ApiResponse::success(
            Some(backup_filename),
            Some("Database backup created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// List backups in S3 (admin only)
pub async fn list_backups(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Vec<BackupInfo>>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    // Get S3 settings
    let s3_setting = match services::s3_backup::get_s3_settings(&state.db_pool).await {
        Ok(Some(setting)) => setting,
        Ok(None) => return Err(axum::http::StatusCode::BAD_REQUEST),
        Err(_) => return Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    };

    match services::s3_backup::list_backups_in_s3(&s3_setting).await {
        Ok(backups) => Ok(AxumJson(ApiResponse::success(
            Some(backups),
            Some("Backups retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Restore database backup (admin only)
pub async fn restore_backup(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<RestoreBackupRequest>,
) -> Result<AxumJson<ApiResponse<()>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    // Get S3 settings
    let s3_setting = match services::s3_backup::get_s3_settings(&state.db_pool).await {
        Ok(Some(setting)) => setting,
        Ok(None) => return Err(axum::http::StatusCode::BAD_REQUEST),
        Err(_) => return Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    };

    match services::s3_backup::restore_database_backup(&state.db_pool, &s3_setting, &payload.file_name).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("Database backup restored successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Delete backup from S3 (admin only)
pub async fn delete_backup(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<DeleteBackupRequest>,
) -> Result<AxumJson<ApiResponse<()>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    // Get S3 settings
    let s3_setting = match services::s3_backup::get_s3_settings(&state.db_pool).await {
        Ok(Some(setting)) => setting,
        Ok(None) => return Err(axum::http::StatusCode::BAD_REQUEST),
        Err(_) => return Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    };

    match services::s3_backup::delete_backup_from_s3(&s3_setting, &payload.file_name).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("Backup deleted successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Cleanup old backups (admin only)
pub async fn cleanup_old_backups(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<()>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = match get_current_user_id(&headers, &state).await {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    // Get S3 settings
    let s3_setting = match services::s3_backup::get_s3_settings(&state.db_pool).await {
        Ok(Some(setting)) => setting,
        Ok(None) => return Err(axum::http::StatusCode::BAD_REQUEST),
        Err(_) => return Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    };

    // Cleanup backups older than 7 days
    match services::s3_backup::cleanup_old_backups(&s3_setting, 7).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("Old backups cleaned up successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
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
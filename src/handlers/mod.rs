use crate::{
    models::{
        AddToHistoryRequest, AddToPlaylistRequest, ApiResponse, CreatePlaylistRequest,
        LoginUserRequest, RegisterUserRequest, ToggleSubscriptionRequest, UpdatePlaylistRequest,
        UserResponse,
    },
    services,
    utils::validate_jwt,
};

// Import new modules
pub mod session;
pub mod account_deletion;
pub mod s3_backup;
pub mod admin;
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use sqlx::types::Uuid;
use std::collections::HashMap;

use crate::AppState;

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

// Parse JWT token to get user ID
async fn get_current_user_id(headers: &HeaderMap, state: &AppState) -> Result<Uuid, String> {
    let token = extract_token(headers).ok_or_else(|| "No token provided".to_string())?;
    
    match validate_jwt(&token) {
        Ok(claims) => {
            Uuid::parse_str(&claims.sub).map_err(|_| "Invalid user ID in token".to_string())
        }
        Err(_) => Err("Invalid or expired token".to_string()),
    }
}

#[derive(Deserialize)]
pub struct Pagination {
    page: Option<i32>,
    limit: Option<i32>,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    search: Option<String>,
}

pub async fn register_user(
    State(state): State<AppState>,
    Json(input): Json<RegisterUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, axum::http::StatusCode> {
    match services::register_user(&state.db_pool, input).await {
        Ok(login_response) => Ok(Json(ApiResponse::success(
            Some(login_response.user),
            Some("User registered successfully".to_string()),
        ))),
        Err(e) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn login_user(
    State(state): State<AppState>,
    Json(input): Json<LoginUserRequest>,
) -> Result<Json<ApiResponse<serde_json::Value>>, axum::http::StatusCode> {
    match services::login_user(&state.db_pool, input).await {
        Ok(login_response) => Ok(Json(ApiResponse::success(
            Some(serde_json::json!({
                "token": login_response.token,
                "user": login_response.user
            })),
            Some("Login successful".to_string()),
        ))),
        Err(e) => Err(axum::http::StatusCode::UNAUTHORIZED),
    }
}

pub async fn request_password_reset(
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, String>>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    if let Some(email) = payload.get("email") {
        match services::request_password_reset(&state.db_pool, email).await {
            Ok(_) => Ok(Json(ApiResponse::success(
                None,
                Some("Password reset email sent".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, String>>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    if let (Some(token), Some(new_password)) = (payload.get("token"), payload.get("newPassword")) {
        match services::reset_password(&state.db_pool, token, new_password).await {
            Ok(_) => Ok(Json(ApiResponse::success(
                None,
                Some("Password reset successful".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

pub async fn get_user_profile(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<UserResponse>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::get_user_profile(&state.db_pool, user_id).await {
        Ok(user) => Ok(Json(ApiResponse::success(
            Some(UserResponse {
                id: user.id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
                phone: user.phone,
                is_verified: user.is_verified,
                role: user.role,
                created_at: user.created_at,
            }),
            Some("Profile retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::NOT_FOUND),
    }
}

pub async fn update_user_profile(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> Result<Json<ApiResponse<UserResponse>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    let first_name = payload.get("first_name").and_then(|v| v.as_str()).map(|s| s.to_string());
    let last_name = payload.get("last_name").and_then(|v| v.as_str()).map(|s| s.to_string());
    let email = payload.get("email").and_then(|v| v.as_str()).map(|s| s.to_string());

    match services::update_user_profile(&state.db_pool, user_id, first_name, last_name, email).await {
        Ok(user) => Ok(Json(ApiResponse::success(
            Some(UserResponse {
                id: user.id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
                phone: user.phone,
                is_verified: user.is_verified,
                role: user.role,
                created_at: user.created_at,
            }),
            Some("Profile updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn get_playlists(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::models::Playlist>>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::get_user_playlists(&state.db_pool, user_id).await {
        Ok(playlists) => Ok(Json(ApiResponse::success(
            Some(playlists),
            Some("Playlists retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_playlist(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<CreatePlaylistRequest>,
) -> Result<Json<ApiResponse<crate::models::Playlist>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::create_playlist(&state.db_pool, user_id, input).await {
        Ok(playlist) => Ok(Json(ApiResponse::success(
            Some(playlist),
            Some("Playlist created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_playlist(
    Path(playlist_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<UpdatePlaylistRequest>,
) -> Result<Json<ApiResponse<crate::models::Playlist>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    let playlist_uuid = Uuid::parse_str(&playlist_id)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    match services::update_playlist(&state.db_pool, playlist_uuid, user_id, input).await {
        Ok(playlist) => Ok(Json(ApiResponse::success(
            Some(playlist),
            Some("Playlist updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn get_playlist(
    Path(playlist_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<crate::models::Playlist>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    let playlist_uuid = Uuid::parse_str(&playlist_id)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    match services::get_playlist(&state.db_pool, playlist_uuid, user_id).await {
        Ok(playlist) => Ok(Json(ApiResponse::success(
            Some(playlist),
            Some("Playlist retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::NOT_FOUND),
    }
}

pub async fn add_video_to_playlist(
    Path(playlist_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<AddToPlaylistRequest>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    let playlist_uuid = Uuid::parse_str(&playlist_id)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    match services::add_video_to_playlist(&state.db_pool, playlist_uuid, user_id, input).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("Video added to playlist successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn remove_video_from_playlist(
    Path(playlist_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    let playlist_uuid = Uuid::parse_str(&playlist_id)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    if let Some(video_id) = payload.get("videoId").and_then(|v| v.as_str()) {
        match services::remove_video_from_playlist(&state.db_pool, playlist_uuid, user_id, video_id).await {
            Ok(()) => Ok(Json(ApiResponse::success(
                None,
                Some("Video removed from playlist successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

pub async fn delete_playlist(
    Path(playlist_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    let playlist_uuid = Uuid::parse_str(&playlist_id)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    match services::delete_playlist(&state.db_pool, playlist_uuid, user_id).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("Playlist deleted successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn admin_delete_user(
    Path(user_id_str): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    let target_user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    match services::admin_delete_single_user(&state.db_pool, target_user_id, admin_user_id).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("User deleted successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_history(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::models::WatchHistory>>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::get_user_history(&state.db_pool, user_id).await {
        Ok(history) => Ok(Json(ApiResponse::success(
            Some(history),
            Some("Watch history retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn add_to_history(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<AddToHistoryRequest>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::add_to_watch_history(&state.db_pool, user_id, input).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("Added to watch history successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn get_subscriptions(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<String>>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::get_user_subscriptions(&state.db_pool, user_id).await {
        Ok(subscriptions) => Ok(Json(ApiResponse::success(
            Some(subscriptions),
            Some("Subscriptions retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn subscribe(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<ToggleSubscriptionRequest>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::toggle_subscription(&state.db_pool, user_id, &input.channel_id, true).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("Subscribed successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn unsubscribe(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<ToggleSubscriptionRequest>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    match services::toggle_subscription(&state.db_pool, user_id, &input.channel_id, false).await {
        Ok(()) => Ok(Json(ApiResponse::success(
            None,
            Some("Unsubscribed successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn admin_get_users(
    headers: HeaderMap,
    State(state): State<AppState>,
    Query(pagination): Query<Pagination>,
    Query(search_query): Query<SearchQuery>,
) -> Result<Json<ApiResponse<Vec<crate::models::User>>>, axum::http::StatusCode> {
    // Verify admin access
    let user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let user = match services::get_user_profile(&state.db_pool, user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    let page = pagination.page.unwrap_or(1);
    let limit = pagination.limit.unwrap_or(10).min(100); // Max 100 per page
    let search = search_query.search;

    match services::admin_get_all_users(&state.db_pool, page, limit, search).await {
        Ok((users, _)) => Ok(Json(ApiResponse::success(
            Some(users),
            Some("Users retrieved successfully".to_string()),
        ))),
        Err(e) => {
            eprintln!("Error in admin_get_users: {}", e);
            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn admin_get_user(
    Path(user_id_str): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<crate::models::User>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    let target_user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    match services::admin_get_single_user(&state.db_pool, target_user_id).await {
        Ok(user) => Ok(Json(ApiResponse::success(
            Some(user),
            Some("User retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::NOT_FOUND),
    }
}

pub async fn admin_update_user(
    Path(user_id_str): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> Result<Json<ApiResponse<crate::models::User>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    let target_user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| axum::http::StatusCode::BAD_REQUEST)?;

    let first_name = payload.get("first_name").and_then(|v| v.as_str()).map(|s| s.to_string());
    let last_name = payload.get("last_name").and_then(|v| v.as_str()).map(|s| s.to_string());
    let email = payload.get("email").and_then(|v| v.as_str()).map(|s| s.to_string());
    let phone = payload.get("phone").and_then(|v| v.as_str()).map(|s| s.to_string());
    let is_active = payload.get("is_active").and_then(|v| v.as_bool());
    let role = if let Some(role_str) = payload.get("role").and_then(|v| v.as_str()) {
        match role_str {
            "admin" => Some(crate::models::UserRole::Admin),
            "user" => Some(crate::models::UserRole::User),
            _ => None,
        }
    } else {
        None
    };

    match services::admin_update_single_user(
        &state.db_pool,
        target_user_id,
        first_name,
        last_name,
        email,
        phone,
        is_active,
        role,
    ).await {
        Ok(user) => Ok(Json(ApiResponse::success(
            Some(user),
            Some("User updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn admin_create_user(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> Result<Json<ApiResponse<crate::models::User>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    if let (Some(first_name), Some(last_name), Some(email), Some(password)) = (
        payload.get("first_name").and_then(|v| v.as_str()),
        payload.get("last_name").and_then(|v| v.as_str()),
        payload.get("email").and_then(|v| v.as_str()),
        payload.get("password").and_then(|v| v.as_str()),
    ) {
        let phone = payload.get("phone").and_then(|v| v.as_str()).map(|s| s.to_string());
        let role = if let Some(role_str) = payload.get("role").and_then(|v| v.as_str()) {
            match role_str {
                "admin" => crate::models::UserRole::Admin,
                _ => crate::models::UserRole::User,
            }
        } else {
            crate::models::UserRole::User
        };

        match services::admin_create_single_user(
            &state.db_pool,
            first_name.to_string(),
            last_name.to_string(),
            email.to_string(),
            phone,
            password.to_string(),
            role,
        ).await {
            Ok(user) => Ok(Json(ApiResponse::success(
                Some(user),
                Some("User created successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

// SMTP Settings endpoints
pub async fn get_smtp_settings(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Option<crate::models::SmtpSetting>>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::get_smtp_settings(&state.db_pool).await {
        Ok(smtp_setting) => Ok(Json(ApiResponse::success(
            Some(smtp_setting),
            Some("SMTP settings retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_smtp_setting(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<crate::models::CreateSmtpSettingRequest>,
) -> Result<Json<ApiResponse<crate::models::SmtpSetting>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::create_smtp_setting(
        &state.db_pool,
        &input.host,
        input.port,
        &input.username,
        &input.password,
        &input.sender_name,
        &input.sender_email,
    ).await {
        Ok(smtp_setting) => Ok(Json(ApiResponse::success(
            Some(smtp_setting),
            Some("SMTP settings created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_smtp_setting(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<crate::models::UpdateSmtpSettingRequest>,
) -> Result<Json<ApiResponse<crate::models::SmtpSetting>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::update_smtp_setting(
        &state.db_pool,
        id,
        input.host.as_deref(),
        input.port,
        input.username.as_deref(),
        input.password.as_deref(),
        input.sender_name.as_deref(),
        input.sender_email.as_deref(),
    ).await {
        Ok(smtp_setting) => Ok(Json(ApiResponse::success(
            Some(smtp_setting),
            Some("SMTP settings updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Email Template endpoints
pub async fn get_email_templates(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::models::EmailTemplate>>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::get_all_email_templates(&state.db_pool).await {
        Ok(templates) => Ok(Json(ApiResponse::success(
            Some(templates),
            Some("Email templates retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_email_template(
    Path(template_name): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<crate::models::EmailTemplate>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::get_email_template_by_name(&state.db_pool, &template_name).await {
        Ok(Some(template)) => Ok(Json(ApiResponse::success(
            Some(template),
            Some("Email template retrieved successfully".to_string()),
        ))),
        Ok(None) => Err(axum::http::StatusCode::NOT_FOUND),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_email_template(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<crate::models::CreateEmailTemplateRequest>,
) -> Result<Json<ApiResponse<crate::models::EmailTemplate>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::create_email_template(
        &state.db_pool,
        &input.name,
        &input.subject,
        &input.body,
    ).await {
        Ok(template) => Ok(Json(ApiResponse::success(
            Some(template),
            Some("Email template created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_email_template(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<crate::models::UpdateEmailTemplateRequest>,
) -> Result<Json<ApiResponse<crate::models::EmailTemplate>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::update_email_template(
        &state.db_pool,
        id,
        input.name.as_deref(),
        input.subject.as_deref(),
        input.body.as_deref(),
    ).await {
        Ok(template) => Ok(Json(ApiResponse::success(
            Some(template),
            Some("Email template updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// SMS Settings endpoints
pub async fn get_sms_settings(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Option<crate::models::SmsSetting>>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::get_sms_settings(&state.db_pool).await {
        Ok(sms_setting) => Ok(Json(ApiResponse::success(
            Some(sms_setting),
            Some("SMS settings retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_sms_setting(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<crate::models::CreateSmsSettingRequest>,
) -> Result<Json<ApiResponse<crate::models::SmsSetting>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::create_sms_setting(
        &state.db_pool,
        &input.api_key,
    ).await {
        Ok(sms_setting) => Ok(Json(ApiResponse::success(
            Some(sms_setting),
            Some("SMS settings created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_sms_setting(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(input): Json<crate::models::UpdateSmsSettingRequest>,
) -> Result<Json<ApiResponse<crate::models::SmsSetting>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::update_sms_setting(
        &state.db_pool,
        id,
        input.api_key.as_deref(),
    ).await {
        Ok(sms_setting) => Ok(Json(ApiResponse::success(
            Some(sms_setting),
            Some("SMS settings updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Endpoint to get SMS credit
pub async fn get_sms_credit(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<i32>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    match services::get_sms_credit(&state.db_pool).await {
        Ok(credit) => Ok(Json(ApiResponse::success(
            Some(credit),
            Some("SMS credit retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Endpoint to send test email
pub async fn send_test_email(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, String>>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    if let Some(recipient) = payload.get("recipient") {
        let mut variables = std::collections::HashMap::new();
        variables.insert("user.first_name".to_string(), admin_user.first_name);
        variables.insert("user.last_name".to_string(), admin_user.last_name);
        variables.insert("user.email".to_string(), admin_user.email.unwrap_or_default());
        
        match services::send_email(&state.db_pool, "register_confirmation", recipient, variables).await {
            Ok(()) => Ok(Json(ApiResponse::success(
                None,
                Some("Test email sent successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

// Endpoint to verify password reset token
pub async fn verify_password_reset_token(
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, String>>,
) -> Result<Json<ApiResponse<bool>>, axum::http::StatusCode> {
    if let Some(token) = payload.get("token") {
        match services::verify_password_reset_token(&state.db_pool, token).await {
            Ok(_) => Ok(Json(ApiResponse::success(
                Some(true),
                Some("Valid token".to_string()),
            ))),
            Err(_) => Ok(Json(ApiResponse::success(
                Some(false),
                Some("Invalid or expired token".to_string()),
            ))),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

// Endpoint to send test SMS
pub async fn send_test_sms(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(payload): Json<HashMap<String, String>>,
) -> Result<Json<ApiResponse<()>>, axum::http::StatusCode> {
    // Verify admin access
    let admin_user_id = get_current_user_id(&headers, &state)
        .await
        .map_err(|_| axum::http::StatusCode::UNAUTHORIZED)?;

    // Check if user is admin
    let admin_user = match services::get_user_profile(&state.db_pool, admin_user_id).await {
        Ok(user) => user,
        Err(_) => return Err(axum::http::StatusCode::UNAUTHORIZED),
    };

    if admin_user.role != crate::models::UserRole::Admin {
        return Err(axum::http::StatusCode::FORBIDDEN);
    }

    if let Some(recipient) = payload.get("recipient") {
        // Generate a test OTP code
        let otp_code = crate::utils::generate_otp_code(6);
        
        match services::send_otp_sms(&state.db_pool, recipient, &otp_code).await {
            Ok(()) => Ok(Json(ApiResponse::success(
                None,
                Some("Test SMS sent successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

// Export session management functions
pub use session::{
    get_user_sessions,
    deactivate_session,
    deactivate_all_sessions as deactivate_all_sessions_except_current,
};

// Export account deletion functions
pub use account_deletion::{
    request_account_deletion,
    approve_account_deletion,
    reject_account_deletion,
    get_pending_deletion_users,
    get_user_deletion_status,
};

// Export S3 backup functions
pub use s3_backup::{
    get_s3_settings,
    create_s3_setting,
    update_s3_setting,
    test_s3_connection,
    create_database_backup,
    list_backups,
    restore_backup,
    delete_backup,
    cleanup_old_backups,
};

// Export admin functions
pub use admin::{
    admin_get_users as get_all_users,
    admin_get_user as get_single_user,
    admin_update_user as update_user,
    admin_create_user as create_user,
    admin_delete_user as delete_user,
    get_smtp_settings as get_smtp,
    create_smtp_setting as create_smtp,
    update_smtp_setting as update_smtp,
    get_email_templates as get_templates,
    get_email_template as get_template,
    create_email_template as create_template,
    update_email_template as update_template,
    get_sms_settings as get_sms,
    create_sms_setting as create_sms,
    update_sms_setting as update_sms,
    get_sms_credit as get_credit,
    send_test_email as test_email,
    send_test_sms as test_sms,
};
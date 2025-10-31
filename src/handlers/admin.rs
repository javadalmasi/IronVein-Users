use crate::{
    models::{AdminUser, ApiResponse, User, SmtpSetting, CreateSmtpSettingRequest, UpdateSmtpSettingRequest, EmailTemplate, CreateEmailTemplateRequest, UpdateEmailTemplateRequest, SmsSetting, CreateSmsSettingRequest, UpdateSmsSettingRequest},
    services,
};
use axum::{
    extract::{State, Json, Query, Path},
    response::Json as AxumJson,
    http::HeaderMap,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use std::collections::HashMap;

// Get all users (admin only)
pub async fn admin_get_users(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<AxumJson<ApiResponse<Vec<AdminUser>>>, axum::http::StatusCode> {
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

    // Parse query parameters
    let page = params.get("page").and_then(|p| p.parse::<i32>().ok()).unwrap_or(1);
    let limit = params.get("limit").and_then(|l| l.parse::<i32>().ok()).unwrap_or(10).min(100);
    let search = params.get("search").cloned();

    match services::admin::get_all_users(&state.db_pool, admin_user_id, page, limit, search).await {
        Ok((users, _)) => Ok(AxumJson(ApiResponse::success(
            Some(users),
            Some("Users retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Get a specific user (admin only)
pub async fn admin_get_user(
    Path(user_id_str): Path<String>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<AdminUser>>, axum::http::StatusCode> {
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

    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::BAD_REQUEST),
    };

    match services::admin::get_user_by_id(&state.db_pool, admin_user_id, user_id).await {
        Ok(user) => Ok(AxumJson(ApiResponse::success(
            Some(user),
            Some("User retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::NOT_FOUND),
    }
}

// Update a user (admin only)
pub async fn admin_update_user(
    Path(user_id_str): Path<String>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> Result<AxumJson<ApiResponse<AdminUser>>, axum::http::StatusCode> {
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

    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::BAD_REQUEST),
    };

    let first_name = payload.get("first_name").and_then(|v| v.as_str()).map(|s| s.to_string());
    let last_name = payload.get("last_name").and_then(|v| v.as_str()).map(|s| s.to_string());
    let email = payload.get("email").and_then(|v| v.as_str()).map(|s| s.to_string());
    let phone = payload.get("phone").and_then(|v| v.as_str()).map(|s| s.to_string());
    let is_active = payload.get("is_active").and_then(|v| v.as_bool());
    let role = if let Some(role_str) = payload.get("role").and_then(|v| v.as_str()) {
        match role_str {
            "admin" => Some(crate::models::UserRole::Admin),
            _ => Some(crate::models::UserRole::User),
        }
    } else {
        None
    };

    match services::admin::update_user(
        &state.db_pool,
        admin_user_id,
        user_id,
        first_name,
        last_name,
        email,
        phone,
        is_active,
        role,
    ).await {
        Ok(user) => Ok(AxumJson(ApiResponse::success(
            Some(user),
            Some("User updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Create a new user (admin only)
pub async fn admin_create_user(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> Result<AxumJson<ApiResponse<AdminUser>>, axum::http::StatusCode> {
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

    if let (Some(first_name), Some(last_name), Some(password)) = (
        payload.get("first_name").and_then(|v| v.as_str()),
        payload.get("last_name").and_then(|v| v.as_str()),
        payload.get("password").and_then(|v| v.as_str()),
    ) {
        let email = payload.get("email").and_then(|v| v.as_str()).map(|s| s.to_string());
        let phone = payload.get("phone").and_then(|v| v.as_str()).map(|s| s.to_string());
        let role = if let Some(role_str) = payload.get("role").and_then(|v| v.as_str()) {
            match role_str {
                "admin" => crate::models::UserRole::Admin,
                _ => crate::models::UserRole::User,
            }
        } else {
            crate::models::UserRole::User
        };

        match services::admin::create_user(
            &state.db_pool,
            admin_user_id,
            first_name.to_string(),
            last_name.to_string(),
            email,
            phone,
            password.to_string(),
            role,
        ).await {
            Ok(user) => Ok(AxumJson(ApiResponse::success(
                Some(user),
                Some("User created successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

// Delete a user (admin only)
pub async fn admin_delete_user(
    Path(user_id_str): Path<String>,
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

    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(id) => id,
        Err(_) => return Err(axum::http::StatusCode::BAD_REQUEST),
    };

    match services::admin::delete_user(&state.db_pool, admin_user_id, user_id).await {
        Ok(()) => Ok(AxumJson(ApiResponse::success(
            None,
            Some("User deleted successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// SMTP Settings handlers
pub async fn get_smtp_settings(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Option<crate::models::SmtpSetting>>>, axum::http::StatusCode> {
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

    match services::get_smtp_settings(&state.db_pool).await {
        Ok(settings) => Ok(AxumJson(ApiResponse::success(
            Some(settings),
            Some("SMTP settings retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_smtp_setting(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<crate::models::CreateSmtpSettingRequest>,
) -> Result<AxumJson<ApiResponse<crate::models::SmtpSetting>>, axum::http::StatusCode> {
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

    match services::create_smtp_setting(
        &state.db_pool,
        &payload.host,
        payload.port,
        &payload.username,
        &payload.password,
        &payload.sender_name,
        &payload.sender_email,
    ).await {
        Ok(setting) => Ok(AxumJson(ApiResponse::success(
            Some(setting),
            Some("SMTP setting created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_smtp_setting(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<crate::models::UpdateSmtpSettingRequest>,
) -> Result<AxumJson<ApiResponse<crate::models::SmtpSetting>>, axum::http::StatusCode> {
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

    match services::update_smtp_setting(
        &state.db_pool,
        id,
        payload.host.as_deref(),
        payload.port,
        payload.username.as_deref(),
        payload.password.as_deref(),
        payload.sender_name.as_deref(),
        payload.sender_email.as_deref(),
    ).await {
        Ok(setting) => Ok(AxumJson(ApiResponse::success(
            Some(setting),
            Some("SMTP setting updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// Email Template handlers
pub async fn get_email_templates(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Vec<crate::models::EmailTemplate>>>, axum::http::StatusCode> {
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

    match services::get_all_email_templates(&state.db_pool).await {
        Ok(templates) => Ok(AxumJson(ApiResponse::success(
            Some(templates),
            Some("Email templates retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_email_template(
    Path(template_name): Path<String>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<crate::models::EmailTemplate>>, axum::http::StatusCode> {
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

    match services::get_email_template_by_name(&state.db_pool, &template_name).await {
        Ok(Some(template)) => Ok(AxumJson(ApiResponse::success(
            Some(template),
            Some("Email template retrieved successfully".to_string()),
        ))),
        Ok(None) => Err(axum::http::StatusCode::NOT_FOUND),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_email_template(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<crate::models::CreateEmailTemplateRequest>,
) -> Result<AxumJson<ApiResponse<crate::models::EmailTemplate>>, axum::http::StatusCode> {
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

    match services::create_email_template(
        &state.db_pool,
        &payload.name,
        &payload.subject,
        &payload.body,
    ).await {
        Ok(template) => Ok(AxumJson(ApiResponse::success(
            Some(template),
            Some("Email template created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_email_template(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<crate::models::UpdateEmailTemplateRequest>,
) -> Result<AxumJson<ApiResponse<crate::models::EmailTemplate>>, axum::http::StatusCode> {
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

    match services::update_email_template(
        &state.db_pool,
        id,
        payload.name.as_deref(),
        payload.subject.as_deref(),
        payload.body.as_deref(),
    ).await {
        Ok(template) => Ok(AxumJson(ApiResponse::success(
            Some(template),
            Some("Email template updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

// SMS Settings handlers
pub async fn get_sms_settings(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<Option<crate::models::SmsSetting>>>, axum::http::StatusCode> {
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

    match services::get_sms_settings(&state.db_pool).await {
        Ok(settings) => Ok(AxumJson(ApiResponse::success(
            Some(settings),
            Some("SMS settings retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_sms_setting(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<crate::models::CreateSmsSettingRequest>,
) -> Result<AxumJson<ApiResponse<crate::models::SmsSetting>>, axum::http::StatusCode> {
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

    match services::create_sms_setting(
        &state.db_pool,
        &payload.api_key,
    ).await {
        Ok(setting) => Ok(AxumJson(ApiResponse::success(
            Some(setting),
            Some("SMS setting created successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn update_sms_setting(
    Path(id): Path<i32>,
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<crate::models::UpdateSmsSettingRequest>,
) -> Result<AxumJson<ApiResponse<crate::models::SmsSetting>>, axum::http::StatusCode> {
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

    match services::update_sms_setting(
        &state.db_pool,
        id,
        payload.api_key.as_deref(),
    ).await {
        Ok(setting) => Ok(AxumJson(ApiResponse::success(
            Some(setting),
            Some("SMS setting updated successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
    }
}

pub async fn get_sms_credit(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
) -> Result<AxumJson<ApiResponse<i32>>, axum::http::StatusCode> {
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

    match services::get_sms_credit(&state.db_pool).await {
        Ok(credit) => Ok(AxumJson(ApiResponse::success(
            Some(credit),
            Some("SMS credit retrieved successfully".to_string()),
        ))),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Test email handler
pub async fn send_test_email(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<std::collections::HashMap<String, String>>,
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

    if let Some(recipient) = payload.get("recipient") {
        let mut variables = std::collections::HashMap::new();
        variables.insert("user.first_name".to_string(), admin_user.first_name);
        variables.insert("user.last_name".to_string(), admin_user.last_name);
        variables.insert("user.email".to_string(), admin_user.email.unwrap_or_default());
        
        match services::send_email(&state.db_pool, "register_confirmation", recipient, variables).await {
            Ok(()) => Ok(AxumJson(ApiResponse::success(
                None,
                Some("Test email sent successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
    }
}

// Test SMS handler  
pub async fn send_test_sms(
    headers: HeaderMap,
    State(state): State<crate::AppState>,
    Json(payload): Json<std::collections::HashMap<String, String>>,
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

    if let Some(recipient) = payload.get("recipient") {
        // Generate a test OTP code
        let otp_code = crate::utils::generate_otp_code(6);
        
        match services::send_otp_sms(&state.db_pool, recipient, &otp_code).await {
            Ok(()) => Ok(AxumJson(ApiResponse::success(
                None,
                Some("Test SMS sent successfully".to_string()),
            ))),
            Err(_) => Err(axum::http::StatusCode::BAD_REQUEST),
        }
    } else {
        Err(axum::http::StatusCode::BAD_REQUEST)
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
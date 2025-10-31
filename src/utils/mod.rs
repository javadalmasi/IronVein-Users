use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json;
use std::env;

use crate::models::User;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?;
    Ok(password_hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub fn check_password_strength(password: &str) -> serde_json::Value {
    let mut strength = 0;
    let mut feedback = Vec::new();

    // Length check (0-40 points)
    if password.len() >= 8 {
        strength += 20;
    } else {
        feedback.push("رمز عبور باید حداقل ۸ کاراکتر باشد");
    }
    
    if password.len() >= 12 {
        strength += 10;
    }
    
    if password.len() >= 16 {
        strength += 10;
    }

    // Character variety checks (0-40 points)
    let has_lowercase = password.chars().any(|c| c.is_lowercase());
    let has_uppercase = password.chars().any(|c| c.is_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());

    if has_lowercase {
        strength += 5;
    } else {
        feedback.push("رمز عبور باید شامل حروف کوچک باشد");
    }
    
    if has_uppercase {
        strength += 5;
    } else {
        feedback.push("رمز عبور باید شامل حروف بزرگ باشد");
    }
    
    if has_digit {
        strength += 5;
    } else {
        feedback.push("رمز عبور باید شامل اعداد باشد");
    }
    
    if has_symbol {
        strength += 5;
    } else {
        feedback.push("رمز عبور باید شامل کاراکترهای خاص باشد");
    }

    // Variety bonus (0-20 points)
    let variety_count = [has_lowercase, has_uppercase, has_digit, has_symbol]
        .iter()
        .filter(|&&b| b)
        .count();
        
    if variety_count >= 3 {
        strength += 10;
    }
    
    if variety_count >= 4 {
        strength += 10;
    }

    // Determine strength text and class
    let (text, text_class, bar_class) = if strength < 40 {
        ("رمز عبور ضعیف است", "text-red-500", "bg-red-500")
    } else if strength < 75 {
        ("رمز عبور متوسط است", "text-yellow-500", "bg-yellow-500")
    } else if strength < 90 {
        ("رمز عبور خوب است", "text-blue-500", "bg-blue-500")
    } else {
        ("رمز عبور قوی است", "text-green-500", "bg-green-500")
    };

    serde_json::json!({
        "strength": strength,
        "text": text,
        "textClass": text_class,
        "barClass": bar_class,
        "feedback": feedback
    })
}

pub fn generate_jwt(user_id: String) -> Result<String, jsonwebtoken::errors::Error> {
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let expiration_hours = env::var("JWT_EXPIRATION_HOURS")
        .unwrap_or_else(|_| "24".to_string())
        .parse::<u64>()
        .unwrap_or(24);
    
    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(expiration_hours as i64))
        .expect("Valid timestamp")
        .timestamp() as usize;
    
    let iat = chrono::Utc::now().timestamp() as usize;
    
    let claims = Claims {
        sub: user_id,
        exp: expiration,
        iat,
    };
    
    encode(&Header::default(), &claims, &EncodingKey::from_secret(jwt_secret.as_ref()))
}

pub fn validate_jwt(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let mut validation = Validation::default();
    validation.validate_exp = true;
    
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_ref()),
        &validation,
    )
    .map(|data| data.claims)
}

pub fn generate_verification_token() -> String {
    use rand::{distributions::Alphanumeric, Rng};
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect()
}

pub fn generate_password_reset_token() -> String {
    use rand::{distributions::Alphanumeric, Rng};
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect()
}

pub fn is_valid_iran_phone(phone: &str) -> bool {
    let re = regex::Regex::new(r"^(?:\+98|0)?9\d{9}$").unwrap();
    re.is_match(phone)
}

pub fn is_valid_email(email: &str) -> bool {
    let re = regex::Regex::new(r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$").unwrap();
    re.is_match(email)
}

// Function to replace placeholders in email templates
pub fn replace_template_placeholders(template: &str, variables: &std::collections::HashMap<String, String>) -> String {
    let mut result = template.to_string();
    
    for (key, value) in variables {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }
    
    result
}

// Function to generate random OTP code
pub fn generate_otp_code(length: usize) -> String {
    use rand::{distributions::Alphanumeric, Rng};
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

// Function to send OTP via national SMS API
pub async fn send_otp_sms(api_key: &str, recipient: &str, otp_code: &str) -> Result<bool, Box<dyn std::error::Error>> {
    // Construct request to national SMS API
    let client = reqwest::Client::new();
    
    // This is a placeholder for the actual national SMS API endpoint
    // Replace with the actual Iranian national SMS API endpoint
    let sms_url = format!("https://api.kavenegar.com/v1/{}/verify/lookup.json", api_key);
    
    let params = [
        ("receptor", recipient),
        ("token", otp_code),
        ("template", "verify"), // This should match your template name in the SMS service
    ];
    
    let response = client
        .post(&sms_url)
        .form(&params)
        .send()
        .await?;
    
    let status = response.status().as_u16();
    let response_text = response.text().await?;
    
    // Simple response parsing - actual response format might differ
    // Check if the request was successful
    Ok(status == 200 && response_text.contains("return") && response_text.contains("\"status\":200"))
}

// Function to get SMS credit from the API
pub async fn get_sms_credit(api_key: &str) -> Result<i32, Box<dyn std::error::Error>> {
    // Construct request to get SMS credit from national SMS API
    let client = reqwest::Client::new();
    
    // This is a placeholder for the actual national SMS API endpoint to check credit
    let credit_url = format!("https://api.kavenegar.com/v1/{}/account/info.json", api_key);
    
    let response = client
        .get(&credit_url)
        .send()
        .await?;
    
    let response_text = response.text().await?;
    
    // Parse the response to extract credit - actual response format may differ
    // For Kavenegar, the response might look like: {"return":{"status":200,"message":"success"},"entries":{"remaincredit":123.45}}
    let json: serde_json::Value = serde_json::from_str(&response_text)?;
    
    if let Some(credit) = json.get("entries").and_then(|e| e.get("remaincredit")).and_then(|c| c.as_f64()) {
        Ok(credit as i32) // Return the credit as integer
    } else {
        Err("Could not extract credit from response".into())
    }
}
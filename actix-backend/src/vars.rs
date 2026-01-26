use dotenv::dotenv;
use std::env::var;

//Return database URL
#[allow(dead_code)]
pub fn db_url() -> String {
    dotenv().ok();
    var("DATABASE_URL").unwrap()
}
//Return domain
pub fn domain() -> String {
    dotenv().ok();
    var("DOMAIN").unwrap_or_else(|_| "0.0.0.0".to_string())
}
//return PORT
pub fn port() -> u16 {
    dotenv().ok();
    var("PORT")
        .unwrap_or_else(|_| "9000".to_string())
        .parse::<u16>()
        .unwrap()
}

//Return Secret key for JWT
#[allow(dead_code)]
pub fn jwt_sc() -> String {
    dotenv().ok();
    var("JWT_SECRET").unwrap()
}

#[allow(dead_code)]
pub fn get_pass_sc() -> String {
    dotenv().ok();
    var("PASS_SECRET").unwrap()
}

pub fn google_client_id() -> String {
    dotenv().ok();
    var("GOOGLE_CLIENT_ID").unwrap()
}

pub fn otp_echo() -> bool {
    dotenv().ok();
    var("OTP_ECHO")
        .unwrap_or_else(|_| "false".to_string())
        .to_lowercase()
        .trim()
        == "true"
}

pub fn data_path() -> String {
    dotenv().ok();
    var("DATA_PATH").unwrap_or_else(|_| "data/users.json".to_string())
}

pub fn session_ttl_secs() -> u64 {
    dotenv().ok();
    var("SESSION_TTL_SECS")
        .unwrap_or_else(|_| "86400".to_string())
        .parse::<u64>()
        .unwrap_or(86400)
}

pub fn otp_ttl_secs() -> u64 {
    dotenv().ok();
    var("OTP_TTL_SECS")
        .unwrap_or_else(|_| "300".to_string())
        .parse::<u64>()
        .unwrap_or(300)
}

pub fn email_verification_ttl_secs() -> u64 {
    dotenv().ok();
    var("EMAIL_VERIFICATION_TTL_SECS")
        .unwrap_or_else(|_| "900".to_string())
        .parse::<u64>()
        .unwrap_or(900)
}

pub fn reset_ttl_secs() -> u64 {
    dotenv().ok();
    var("RESET_TTL_SECS")
        .unwrap_or_else(|_| "900".to_string())
        .parse::<u64>()
        .unwrap_or(900)
}

pub fn otp_rate_limit_count() -> u32 {
    dotenv().ok();
    var("OTP_RATE_LIMIT_COUNT")
        .unwrap_or_else(|_| "5".to_string())
        .parse::<u32>()
        .unwrap_or(5)
}

pub fn otp_rate_limit_window_secs() -> u64 {
    dotenv().ok();
    var("OTP_RATE_LIMIT_WINDOW_SECS")
        .unwrap_or_else(|_| "900".to_string())
        .parse::<u64>()
        .unwrap_or(900)
}

pub fn reset_rate_limit_count() -> u32 {
    dotenv().ok();
    var("RESET_RATE_LIMIT_COUNT")
        .unwrap_or_else(|_| "5".to_string())
        .parse::<u32>()
        .unwrap_or(5)
}

pub fn reset_rate_limit_window_secs() -> u64 {
    dotenv().ok();
    var("RESET_RATE_LIMIT_WINDOW_SECS")
        .unwrap_or_else(|_| "900".to_string())
        .parse::<u64>()
        .unwrap_or(900)
}

pub fn email_rate_limit_count() -> u32 {
    dotenv().ok();
    var("EMAIL_RATE_LIMIT_COUNT")
        .unwrap_or_else(|_| "3".to_string())
        .parse::<u32>()
        .unwrap_or(3)
}

pub fn email_rate_limit_window_secs() -> u64 {
    dotenv().ok();
    var("EMAIL_RATE_LIMIT_WINDOW_SECS")
        .unwrap_or_else(|_| "900".to_string())
        .parse::<u64>()
        .unwrap_or(900)
}

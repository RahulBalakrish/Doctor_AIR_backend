use std::collections::HashMap;
use std::sync::Mutex;

use crate::models::{OtpEntry, RateLimitEntry, Session};
use sqlx::PgPool;

pub struct AppState {
    pub app_name: String,
    pub db: PgPool,
    pub sessions: Mutex<HashMap<String, Session>>,
    pub otps: Mutex<HashMap<String, OtpEntry>>,
    pub email_verifications: Mutex<HashMap<String, OtpEntry>>,
    pub password_resets: Mutex<HashMap<String, OtpEntry>>,
    pub rate_limits: Mutex<HashMap<String, RateLimitEntry>>,
}

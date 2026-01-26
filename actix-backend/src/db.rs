use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::models::{UserPublic, UserRole};

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub password_hash: String,
    pub role: UserRole,
    pub email_verified: bool,
    pub phone_verified: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl UserRow {
    pub fn to_public(&self) -> UserPublic {
        UserPublic {
            id: self.id,
            email: self.email.clone(),
            name: self.name.clone(),
            phone: self.phone.clone(),
            role: self.role.clone(),
            email_verified: self.email_verified,
            phone_verified: self.phone_verified,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct DoctorProfileRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub specialization: Option<String>,
    pub picture_url: Option<String>,
    pub reviews: Option<serde_json::Value>,
    pub address: Option<String>,
    pub gender: Option<String>,
    pub available_slots: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct PhysicianProfileRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub specialization: Option<String>,
    pub picture_url: Option<String>,
    pub reviews: Option<serde_json::Value>,
    pub address: Option<String>,
    pub gender: Option<String>,
    pub available_slots: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct PhlebotomistProfileRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub skill_level: Option<String>,
    pub picture_url: Option<String>,
    pub reviews: Option<serde_json::Value>,
    pub address: Option<String>,
    pub gender: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct PatientProfileRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub address: Option<String>,
    pub gender: Option<String>,
    pub date_of_birth: Option<DateTime<Utc>>,
    pub emergency_contact: Option<String>,
    pub height_cm: Option<f32>,
    pub weight_kg: Option<f32>,
    pub previous_medication: Option<String>,
    pub blood_group: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

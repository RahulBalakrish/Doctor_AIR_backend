use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::errors::Result;
use crate::middleware::auth::AuthExtractor;
use crate::models::{
    DoctorSearchRequest, MessageResponse, UpdateDoctorLocationRequest,
    UpdateDoctorProfileRequest, UserRole,
};
use crate::state::AppState;

// ============ SEARCH DOCTORS ============

pub async fn search_doctors(
    data: web::Data<AppState>,
    query: web::Query<DoctorSearchRequest>,
) -> Result<HttpResponse> {
    let search_req = DoctorSearchRequest {
        query: query.query.clone(),
        specialty: query.specialty.clone(),
        city: query.city.clone(),
        min_rating: query.min_rating,
        max_fee: query.max_fee,
        is_verified: query.is_verified,
        available_today: query.available_today,
        sort_by: query.sort_by.clone(),
        limit: query.limit,
        offset: query.offset,
    };

    let results = data.search_service.search_doctors(search_req.clone()).await?;
    let total_count = data.search_service.search_doctors_count(search_req.clone()).await?;

    Ok(HttpResponse::Ok().json(json!({
        "total_count": total_count,
        "results": results,
        "limit": query.limit.unwrap_or(50),
        "offset": query.offset.unwrap_or(0)
    })))
}

pub async fn get_doctor_detail(
    data: web::Data<AppState>,
    doctor_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let doctor = data
        .search_service
        .get_doctor_detail(doctor_id.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(doctor))
}

// ============ DOCTOR PROFILE (Doctor only) ============

pub async fn update_doctor_location(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<UpdateDoctorLocationRequest>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    data.search_service
        .update_doctor_location(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Location updated successfully".to_string(),
    }))
}

pub async fn update_doctor_profile(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<UpdateDoctorProfileRequest>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    data.search_service
        .update_doctor_profile(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Profile updated successfully".to_string(),
    }))
}

// ============ FAVORITE DOCTORS ============

pub async fn add_favorite_doctor(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    doctor_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let favorite = data
        .search_service
        .add_favorite_doctor(claims.claims.sub, doctor_id.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(favorite))
}

pub async fn remove_favorite_doctor(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    doctor_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    data.search_service
        .remove_favorite_doctor(claims.claims.sub, doctor_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Doctor removed from favorites".to_string(),
    }))
}

pub async fn get_favorite_doctors(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let favorites = data
        .search_service
        .get_patient_favorite_doctors(claims.claims.sub)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "favorites": favorites,
        "count": favorites.len()
    })))
}

// ============ SEARCH HISTORY ============

pub async fn get_search_history(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let limit = params
        .get("limit")
        .and_then(|limit| limit.parse::<i64>().ok())
        .unwrap_or(10);

    let history = data
        .search_service
        .get_search_history(claims.claims.sub, limit)
        .await?;

    Ok(HttpResponse::Ok().json(history))
}

// ============ STATISTICS ============

pub async fn get_specialty_stats(data: web::Data<AppState>) -> Result<HttpResponse> {
    let stats = data.search_service.get_specialty_stats().await?;
    Ok(HttpResponse::Ok().json(json!({ "specialties": stats })))
}

pub async fn get_city_stats(data: web::Data<AppState>) -> Result<HttpResponse> {
    let stats = data.search_service.get_city_stats().await?;
    Ok(HttpResponse::Ok().json(json!({ "cities": stats })))
}

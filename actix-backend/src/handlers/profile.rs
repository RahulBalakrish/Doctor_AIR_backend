use actix_web::{web, HttpResponse};

use crate::errors::Result;
use crate::middleware::auth::AuthExtractor;
use crate::models::{MessageResponse, UpdateProfileRequest};
use crate::state::AppState;

pub async fn get_profile(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let user = data.user_service.get_user(claims.claims.sub).await?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn update_profile(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<UpdateProfileRequest>,
) -> Result<HttpResponse> {
    let user = data
        .user_service
        .update_profile(
            claims.claims.sub,
            payload.name.as_deref(),
            payload.phone.as_deref(),
        )
        .await?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn delete_account(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    data.user_service.delete_account(claims.claims.sub).await?;
    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "account deleted".to_string(),
    }))
}

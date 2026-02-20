use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::errors::Result;
use crate::middleware::auth::AuthExtractor;
use crate::models::{
    AddAllergyRequest, AddMedicalConditionRequest, AddVaccinationRequest, MessageResponse,
    ShareDocumentRequest, UpdateAllergyRequest, UpdateHealthDocumentRequest,
    UpdateMedicalConditionRequest, UpdateMedicalSummaryRequest, UpdateVaccinationRequest,
    UploadHealthDocumentRequest, UserRole,
};
use crate::state::AppState;

// ============ HEALTH DOCUMENTS ============

pub async fn upload_document(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
    payload: web::Json<UploadHealthDocumentRequest>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let patient_id = patient_id.into_inner();
    let file_url = format!(
        "https://storage.example.com/documents/{}.pdf",
        uuid::Uuid::new_v4()
    );

    let document = data
        .health_documents_service
        .upload_document(
            patient_id,
            Some(claims.claims.sub),
            &file_url,
            None,
            None,
            Some("application/pdf"),
            payload.into_inner(),
        )
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "id": document.id,
        "title": document.title,
        "document_type": document.document_type,
        "file_url": document.file_url,
        "created_at": document.created_at
    })))
}

pub async fn get_patient_documents(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let documents = data
        .health_documents_service
        .get_patient_documents(patient_id, limit, offset)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "documents": documents,
        "count": documents.len()
    })))
}

pub async fn get_document(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    document_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let document_id = document_id.into_inner();
    let document = data.health_documents_service.get_document(document_id).await?;

    if claims.claims.role == UserRole::Patient && claims.claims.sub != document.patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let _ = data
        .health_documents_service
        .log_document_access(document_id, Some(claims.claims.sub), "viewed")
        .await;

    Ok(HttpResponse::Ok().json(document))
}

pub async fn update_document(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    document_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateHealthDocumentRequest>,
) -> Result<HttpResponse> {
    let document_id = document_id.into_inner();
    let document = data.health_documents_service.get_document(document_id).await?;

    if claims.claims.role == UserRole::Doctor && document.doctor_id != Some(claims.claims.sub) {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let updated = data
        .health_documents_service
        .update_document(document_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "id": updated.id,
        "title": updated.title,
        "is_archived": updated.is_archived,
        "updated_at": updated.updated_at
    })))
}

pub async fn delete_document(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    document_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let document_id = document_id.into_inner();
    let document = data.health_documents_service.get_document(document_id).await?;

    if document.doctor_id != Some(claims.claims.sub) {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    data.health_documents_service
        .delete_document(document_id)
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Document deleted successfully".to_string(),
    }))
}

pub async fn download_document(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    document_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let document_id = document_id.into_inner();
    let document = data.health_documents_service.get_document(document_id).await?;

    if claims.claims.role == UserRole::Patient && claims.claims.sub != document.patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let _ = data
        .health_documents_service
        .log_document_access(document_id, Some(claims.claims.sub), "downloaded")
        .await;

    Ok(HttpResponse::Ok().json(json!({
        "file_url": document.file_url,
        "file_name": document.file_name,
        "message": "Document is available for download"
    })))
}

// ============ MEDICAL CONDITIONS ============

pub async fn add_medical_condition(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
    payload: web::Json<AddMedicalConditionRequest>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let condition = data
        .health_documents_service
        .add_medical_condition(patient_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(condition))
}

pub async fn get_patient_conditions(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let conditions = data
        .health_documents_service
        .get_patient_conditions(patient_id)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "conditions": conditions,
        "count": conditions.len()
    })))
}

pub async fn update_medical_condition(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
    payload: web::Json<UpdateMedicalConditionRequest>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let (_, condition_id) = path.into_inner();
    let condition = data
        .health_documents_service
        .update_medical_condition(condition_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(condition))
}

pub async fn delete_medical_condition(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let (_, condition_id) = path.into_inner();
    data.health_documents_service
        .delete_medical_condition(condition_id)
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Condition deleted successfully".to_string(),
    }))
}

// ============ ALLERGIES ============

pub async fn add_allergy(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
    payload: web::Json<AddAllergyRequest>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let allergy = data
        .health_documents_service
        .add_allergy(patient_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(allergy))
}

pub async fn get_patient_allergies(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let allergies = data
        .health_documents_service
        .get_patient_allergies(patient_id)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "allergies": allergies,
        "count": allergies.len()
    })))
}

pub async fn update_allergy(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
    payload: web::Json<UpdateAllergyRequest>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor
        && claims.claims.role != UserRole::Physician
        && claims.claims.role != UserRole::Patient
    {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let (_, allergy_id) = path.into_inner();
    let allergy = data
        .health_documents_service
        .update_allergy(allergy_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(allergy))
}

pub async fn delete_allergy(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor
        && claims.claims.role != UserRole::Physician
        && claims.claims.role != UserRole::Patient
    {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let (_, allergy_id) = path.into_inner();
    data.health_documents_service
        .delete_allergy(allergy_id)
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Allergy deleted successfully".to_string(),
    }))
}

// ============ VACCINATIONS ============

pub async fn add_vaccination(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
    payload: web::Json<AddVaccinationRequest>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let vaccination = data
        .health_documents_service
        .add_vaccination(patient_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(vaccination))
}

pub async fn get_patient_vaccinations(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let vaccinations = data
        .health_documents_service
        .get_patient_vaccinations(patient_id)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "vaccinations": vaccinations,
        "count": vaccinations.len()
    })))
}

pub async fn update_vaccination(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
    payload: web::Json<UpdateVaccinationRequest>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor
        && claims.claims.role != UserRole::Physician
        && claims.claims.role != UserRole::Patient
    {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let (_, vaccination_id) = path.into_inner();
    let vaccination = data
        .health_documents_service
        .update_vaccination(vaccination_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(vaccination))
}

pub async fn delete_vaccination(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<HttpResponse> {
    if claims.claims.role != UserRole::Doctor
        && claims.claims.role != UserRole::Physician
        && claims.claims.role != UserRole::Patient
    {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let (_, vaccination_id) = path.into_inner();
    data.health_documents_service
        .delete_vaccination(vaccination_id)
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Vaccination record deleted successfully".to_string(),
    }))
}

// ============ MEDICAL SUMMARY ============

pub async fn update_medical_summary(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateMedicalSummaryRequest>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let summary = data
        .health_documents_service
        .update_medical_summary(patient_id, claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "id": summary.id,
        "summary": summary.summary,
        "last_updated_by": summary.last_updated_by,
        "updated_at": summary.updated_at
    })))
}

pub async fn get_medical_summary(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let summary = data.health_documents_service.get_medical_summary(patient_id).await?;

    Ok(HttpResponse::Ok().json(summary))
}

// ============ DOCUMENT SHARING ============

pub async fn share_document(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    document_id: web::Path<uuid::Uuid>,
    payload: web::Json<ShareDocumentRequest>,
) -> Result<HttpResponse> {
    let document_id = document_id.into_inner();
    let document = data.health_documents_service.get_document(document_id).await?;

    if claims.claims.role == UserRole::Doctor && document.doctor_id != Some(claims.claims.sub) {
        return Err(crate::errors::ApiError::Unauthorized);
    }
    if claims.claims.role == UserRole::Patient && claims.claims.sub != document.patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let sharing = data
        .health_documents_service
        .share_document(document_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "id": sharing.id,
        "document_id": sharing.document_id,
        "shared_with_user_id": sharing.shared_with_user_id,
        "permission_level": sharing.permission_level,
        "shared_at": sharing.shared_at,
        "expires_at": sharing.expires_at
    })))
}

pub async fn get_shared_documents(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let documents = data
        .health_documents_service
        .get_shared_documents(claims.claims.sub)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "documents": documents,
        "count": documents.len()
    })))
}

pub async fn revoke_document_sharing(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<HttpResponse> {
    let (document_id, user_id) = path.into_inner();
    let document = data.health_documents_service.get_document(document_id).await?;

    if claims.claims.role == UserRole::Doctor && document.doctor_id != Some(claims.claims.sub) {
        return Err(crate::errors::ApiError::Unauthorized);
    }
    if claims.claims.role == UserRole::Patient && claims.claims.sub != document.patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    data.health_documents_service
        .revoke_document_sharing(document_id, user_id)
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Document sharing revoked successfully".to_string(),
    }))
}

// ============ HEALTH RECORDS SUMMARY ============

pub async fn get_patient_health_summary(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    patient_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let patient_id = patient_id.into_inner();
    if claims.claims.role == UserRole::Patient && claims.claims.sub != patient_id {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let summary = data
        .health_documents_service
        .get_patient_health_summary(patient_id)
        .await?;

    Ok(HttpResponse::Ok().json(summary))
}

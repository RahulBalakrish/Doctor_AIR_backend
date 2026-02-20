use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::{
    AddAllergyRequest, AddMedicalConditionRequest, AddVaccinationRequest, DocumentSharing,
    HealthDocument, MedicalCondition, MedicalSummary, PatientAllergy,
    PatientHealthRecordsSummary, ShareDocumentRequest, UpdateAllergyRequest,
    UpdateHealthDocumentRequest, UpdateMedicalConditionRequest, UpdateMedicalSummaryRequest,
    UpdateVaccinationRequest, UploadHealthDocumentRequest, VaccinationRecord,
};

#[derive(Clone)]
pub struct HealthDocumentsService {
    db: PgPool,
}

impl HealthDocumentsService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // ============ HEALTH DOCUMENTS ============

    pub async fn upload_document(
        &self,
        patient_id: Uuid,
        doctor_id: Option<Uuid>,
        file_url: &str,
        file_size: Option<i32>,
        file_name: Option<&str>,
        mime_type: Option<&str>,
        req: UploadHealthDocumentRequest,
    ) -> Result<HealthDocument> {
        let document = sqlx::query_as::<_, HealthDocument>(
            "INSERT INTO health_documents (patient_id, doctor_id, appointment_id, document_type, title, description, file_url, file_size, file_name, mime_type, is_private)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             RETURNING *",
        )
        .bind(patient_id)
        .bind(doctor_id)
        .bind(req.appointment_id)
        .bind(req.document_type)
        .bind(&req.title)
        .bind(&req.description)
        .bind(file_url)
        .bind(file_size)
        .bind(file_name)
        .bind(mime_type)
        .bind(req.is_private.unwrap_or(false))
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(document)
    }

    pub async fn get_patient_documents(
        &self,
        patient_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<HealthDocument>> {
        let documents = sqlx::query_as::<_, HealthDocument>(
            "SELECT * FROM health_documents WHERE patient_id = $1 AND is_archived = FALSE ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(patient_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(documents)
    }

    pub async fn get_document(&self, document_id: Uuid) -> Result<HealthDocument> {
        let document = sqlx::query_as::<_, HealthDocument>(
            "SELECT * FROM health_documents WHERE id = $1",
        )
        .bind(document_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Document not found".to_string()))?;

        Ok(document)
    }

    pub async fn update_document(
        &self,
        document_id: Uuid,
        req: UpdateHealthDocumentRequest,
    ) -> Result<HealthDocument> {
        let _document = self.get_document(document_id).await?;

        let updated = sqlx::query_as::<_, HealthDocument>(
            "UPDATE health_documents SET title = COALESCE($1, title), description = COALESCE($2, description),
                                         is_private = COALESCE($3, is_private), is_archived = COALESCE($4, is_archived),
                                         updated_at = NOW()
             WHERE id = $5
             RETURNING *",
        )
        .bind(req.title)
        .bind(req.description)
        .bind(req.is_private)
        .bind(req.is_archived)
        .bind(document_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    pub async fn delete_document(&self, document_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM health_documents WHERE id = $1")
            .bind(document_id)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn log_document_access(
        &self,
        document_id: Uuid,
        user_id: Option<Uuid>,
        action: &str,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO document_access_logs (document_id, user_id, action)
             VALUES ($1, $2, $3)",
        )
        .bind(document_id)
        .bind(user_id)
        .bind(action)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ MEDICAL CONDITIONS ============

    pub async fn add_medical_condition(
        &self,
        patient_id: Uuid,
        req: AddMedicalConditionRequest,
    ) -> Result<MedicalCondition> {
        let condition = sqlx::query_as::<_, MedicalCondition>(
            "INSERT INTO medical_conditions (patient_id, condition_name, description, diagnosis_date, status, severity, notes)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             RETURNING *",
        )
        .bind(patient_id)
        .bind(&req.condition_name)
        .bind(&req.description)
        .bind(req.diagnosis_date)
        .bind(&req.status)
        .bind(&req.severity)
        .bind(&req.notes)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(condition)
    }

    pub async fn get_patient_conditions(&self, patient_id: Uuid) -> Result<Vec<MedicalCondition>> {
        let conditions = sqlx::query_as::<_, MedicalCondition>(
            "SELECT * FROM medical_conditions WHERE patient_id = $1 ORDER BY created_at DESC",
        )
        .bind(patient_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(conditions)
    }

    pub async fn update_medical_condition(
        &self,
        condition_id: Uuid,
        req: UpdateMedicalConditionRequest,
    ) -> Result<MedicalCondition> {
        let _condition = sqlx::query_as::<_, MedicalCondition>(
            "SELECT * FROM medical_conditions WHERE id = $1",
        )
        .bind(condition_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Condition not found".to_string()))?;

        let updated = sqlx::query_as::<_, MedicalCondition>(
            "UPDATE medical_conditions SET condition_name = COALESCE($1, condition_name), description = COALESCE($2, description),
                                           status = COALESCE($3, status), severity = COALESCE($4, severity),
                                           notes = COALESCE($5, notes), updated_at = NOW()
             WHERE id = $6
             RETURNING *",
        )
        .bind(req.condition_name)
        .bind(req.description)
        .bind(req.status)
        .bind(req.severity)
        .bind(req.notes)
        .bind(condition_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    pub async fn delete_medical_condition(&self, condition_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM medical_conditions WHERE id = $1")
            .bind(condition_id)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ ALLERGIES ============

    pub async fn add_allergy(&self, patient_id: Uuid, req: AddAllergyRequest) -> Result<PatientAllergy> {
        let allergy = sqlx::query_as::<_, PatientAllergy>(
            "INSERT INTO patient_allergies (patient_id, allergen, reaction, severity, notes)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING *",
        )
        .bind(patient_id)
        .bind(&req.allergen)
        .bind(&req.reaction)
        .bind(&req.severity)
        .bind(&req.notes)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(allergy)
    }

    pub async fn get_patient_allergies(&self, patient_id: Uuid) -> Result<Vec<PatientAllergy>> {
        let allergies = sqlx::query_as::<_, PatientAllergy>(
            "SELECT * FROM patient_allergies WHERE patient_id = $1 ORDER BY created_at DESC",
        )
        .bind(patient_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(allergies)
    }

    pub async fn update_allergy(
        &self,
        allergy_id: Uuid,
        req: UpdateAllergyRequest,
    ) -> Result<PatientAllergy> {
        let updated = sqlx::query_as::<_, PatientAllergy>(
            "UPDATE patient_allergies SET allergen = COALESCE($1, allergen), reaction = COALESCE($2, reaction),
                                          severity = COALESCE($3, severity), notes = COALESCE($4, notes),
                                          updated_at = NOW()
             WHERE id = $5
             RETURNING *",
        )
        .bind(req.allergen)
        .bind(req.reaction)
        .bind(req.severity)
        .bind(req.notes)
        .bind(allergy_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    pub async fn delete_allergy(&self, allergy_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM patient_allergies WHERE id = $1")
            .bind(allergy_id)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ VACCINATIONS ============

    pub async fn add_vaccination(
        &self,
        patient_id: Uuid,
        req: AddVaccinationRequest,
    ) -> Result<VaccinationRecord> {
        let vaccination = sqlx::query_as::<_, VaccinationRecord>(
            "INSERT INTO vaccination_records (patient_id, vaccine_name, vaccination_date, expiry_date, provider, batch_number, certificate_url, notes)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING *",
        )
        .bind(patient_id)
        .bind(&req.vaccine_name)
        .bind(req.vaccination_date)
        .bind(req.expiry_date)
        .bind(&req.provider)
        .bind(&req.batch_number)
        .bind(&req.certificate_url)
        .bind(&req.notes)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(vaccination)
    }

    pub async fn get_patient_vaccinations(
        &self,
        patient_id: Uuid,
    ) -> Result<Vec<VaccinationRecord>> {
        let vaccinations = sqlx::query_as::<_, VaccinationRecord>(
            "SELECT * FROM vaccination_records WHERE patient_id = $1 ORDER BY vaccination_date DESC",
        )
        .bind(patient_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(vaccinations)
    }

    pub async fn update_vaccination(
        &self,
        vaccination_id: Uuid,
        req: UpdateVaccinationRequest,
    ) -> Result<VaccinationRecord> {
        let updated = sqlx::query_as::<_, VaccinationRecord>(
            "UPDATE vaccination_records SET vaccine_name = COALESCE($1, vaccine_name),
                                            vaccination_date = COALESCE($2, vaccination_date),
                                            expiry_date = COALESCE($3, expiry_date),
                                            provider = COALESCE($4, provider),
                                            batch_number = COALESCE($5, batch_number),
                                            notes = COALESCE($6, notes),
                                            updated_at = NOW()
             WHERE id = $7
             RETURNING *",
        )
        .bind(req.vaccine_name)
        .bind(req.vaccination_date)
        .bind(req.expiry_date)
        .bind(req.provider)
        .bind(req.batch_number)
        .bind(req.notes)
        .bind(vaccination_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    pub async fn delete_vaccination(&self, vaccination_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM vaccination_records WHERE id = $1")
            .bind(vaccination_id)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ MEDICAL SUMMARY ============

    pub async fn update_medical_summary(
        &self,
        patient_id: Uuid,
        doctor_id: Uuid,
        req: UpdateMedicalSummaryRequest,
    ) -> Result<MedicalSummary> {
        let summary = sqlx::query_as::<_, MedicalSummary>(
            "INSERT INTO medical_summaries (patient_id, summary, last_updated_by)
             VALUES ($1, $2, $3)
             ON CONFLICT (patient_id) DO UPDATE
             SET summary = EXCLUDED.summary, last_updated_by = EXCLUDED.last_updated_by, updated_at = NOW()
             RETURNING *",
        )
        .bind(patient_id)
        .bind(&req.summary)
        .bind(doctor_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(summary)
    }

    pub async fn get_medical_summary(&self, patient_id: Uuid) -> Result<Option<MedicalSummary>> {
        let summary = sqlx::query_as::<_, MedicalSummary>(
            "SELECT * FROM medical_summaries WHERE patient_id = $1",
        )
        .bind(patient_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(summary)
    }

    // ============ DOCUMENT SHARING ============

    pub async fn share_document(
        &self,
        document_id: Uuid,
        req: ShareDocumentRequest,
    ) -> Result<DocumentSharing> {
        let sharing = sqlx::query_as::<_, DocumentSharing>(
            "INSERT INTO document_sharing (document_id, shared_with_user_id, permission_level, expires_at)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (document_id, shared_with_user_id) DO UPDATE
             SET permission_level = EXCLUDED.permission_level, expires_at = EXCLUDED.expires_at
             RETURNING *",
        )
        .bind(document_id)
        .bind(req.shared_with_user_id)
        .bind(req.permission_level.as_deref().unwrap_or("view"))
        .bind(req.expires_at)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(sharing)
    }

    pub async fn get_shared_documents(&self, user_id: Uuid) -> Result<Vec<HealthDocument>> {
        let documents = sqlx::query_as::<_, HealthDocument>(
            "SELECT hd.* FROM health_documents hd
             JOIN document_sharing ds ON hd.id = ds.document_id
             WHERE ds.shared_with_user_id = $1 AND (ds.expires_at IS NULL OR ds.expires_at > NOW())
             ORDER BY hd.created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(documents)
    }

    pub async fn revoke_document_sharing(&self, document_id: Uuid, user_id: Uuid) -> Result<()> {
        sqlx::query(
            "DELETE FROM document_sharing WHERE document_id = $1 AND shared_with_user_id = $2",
        )
        .bind(document_id)
        .bind(user_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ HEALTH RECORDS SUMMARY ============

    pub async fn get_patient_health_summary(
        &self,
        patient_id: Uuid,
    ) -> Result<PatientHealthRecordsSummary> {
        let doc_count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM health_documents WHERE patient_id = $1 AND is_archived = FALSE",
        )
        .bind(patient_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        let conditions = self.get_patient_conditions(patient_id).await?;
        let allergies = self.get_patient_allergies(patient_id).await?;
        let vaccinations = self.get_patient_vaccinations(patient_id).await?;
        let medical_summary = self.get_medical_summary(patient_id).await?;

        Ok(PatientHealthRecordsSummary {
            patient_id,
            documents_count: doc_count,
            medical_conditions: conditions,
            allergies,
            vaccinations,
            medical_summary: medical_summary.map(|summary| summary.summary),
            last_updated: Utc::now(),
        })
    }
}

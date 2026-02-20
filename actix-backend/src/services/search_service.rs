use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::{
    CityStats, DoctorDetailResponse, DoctorReviewWithPatient, DoctorSearchRequest,
    DoctorSearchResult, FavoriteDoctor, SearchHistory, SpecialtyStats,
    UpdateDoctorLocationRequest, UpdateDoctorProfileRequest,
};
use crate::models::db::{DoctorAvailabilitySchedule, DoctorSpecialty};

#[derive(Clone)]
pub struct SearchService {
    db: PgPool,
}

impl SearchService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // ============ SEARCH DOCTORS ============

    pub async fn search_doctors(&self, req: DoctorSearchRequest) -> Result<Vec<DoctorSearchResult>> {
        let limit = req.limit.unwrap_or(50);
        let offset = req.offset.unwrap_or(0);
        let sort_by = req.sort_by.as_deref().unwrap_or("rating");

        let query =
            "SELECT u.id, u.name, u.email, u.phone, u.address, u.city, u.state, u.country,
                    u.bio, u.profile_image_url, u.is_verified,
                    AVG(dr.rating)::float8 as average_rating, COUNT(dr.id) as total_reviews,
                    COUNT(DISTINCT ds.id) as specialties_count
             FROM users u
             LEFT JOIN doctor_reviews dr ON u.id = dr.doctor_id
             LEFT JOIN doctor_specialties ds ON u.id = ds.doctor_id
             WHERE (u.role = 'doctor' OR u.role = 'physician')
               AND ($1::text IS NULL OR to_tsvector('english', COALESCE(u.name, '') || ' ' || COALESCE(u.bio, '')) @@ plainto_tsquery('english', $1))
               AND ($2::text IS NULL OR ds.specialty ILIKE $2)
               AND ($3::text IS NULL OR u.city ILIKE $3)
               AND ($4::boolean IS NULL OR u.is_verified = $4)
             GROUP BY u.id
             HAVING ($5::float8 IS NULL OR AVG(dr.rating) >= $5)";

        let query = match sort_by {
            "rating" => format!("{} ORDER BY average_rating DESC NULLS LAST LIMIT $6 OFFSET $7", query),
            "availability" => format!("{} ORDER BY u.created_at DESC LIMIT $6 OFFSET $7", query),
            "fee" => format!("{} ORDER BY u.id LIMIT $6 OFFSET $7", query),
            _ => format!("{} ORDER BY average_rating DESC NULLS LAST LIMIT $6 OFFSET $7", query),
        };

        let search_query = req.query.as_deref().map(|value| value.to_string());
        let specialty = req.specialty.as_deref().map(|value| format!("%{}%", value));
        let city = req.city.as_deref().map(|value| format!("%{}%", value));

        let results = sqlx::query_as::<_, DoctorSearchResult>(&query)
            .bind(search_query)
            .bind(specialty)
            .bind(city)
            .bind(req.is_verified)
            .bind(req.min_rating)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(results)
    }

    pub async fn search_doctors_count(&self, req: DoctorSearchRequest) -> Result<i64> {
        let search_query = req.query.as_deref().map(|value| value.to_string());
        let specialty = req.specialty.as_deref().map(|value| format!("%{}%", value));
        let city = req.city.as_deref().map(|value| format!("%{}%", value));

        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(DISTINCT u.id)
             FROM users u
             LEFT JOIN doctor_reviews dr ON u.id = dr.doctor_id
             LEFT JOIN doctor_specialties ds ON u.id = ds.doctor_id
             WHERE (u.role = 'doctor' OR u.role = 'physician')
               AND ($1::text IS NULL OR to_tsvector('english', COALESCE(u.name, '') || ' ' || COALESCE(u.bio, '')) @@ plainto_tsquery('english', $1))
               AND ($2::text IS NULL OR ds.specialty ILIKE $2)
               AND ($3::text IS NULL OR u.city ILIKE $3)
               AND ($4::boolean IS NULL OR u.is_verified = $4)
             GROUP BY u.id
             HAVING ($5::float8 IS NULL OR AVG(dr.rating) >= $5)"
        )
        .bind(search_query)
        .bind(specialty)
        .bind(city)
        .bind(req.is_verified)
        .bind(req.min_rating)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?
        .into_iter()
        .sum();

        Ok(count)
    }

    pub async fn get_doctor_detail(&self, doctor_id: Uuid) -> Result<DoctorDetailResponse> {
        // Get doctor info with ratings
        let doctor = sqlx::query_as::<_, (
            String, String, String, Option<String>, Option<String>,
            Option<String>, Option<String>, Option<String>, Option<String>,
            Option<String>, bool, Option<f64>, i64
        )>(
            "SELECT u.name, u.email, u.phone, u.address, u.city, u.state, u.country, u.postal_code, u.bio,
                    u.profile_image_url, u.is_verified,
                    AVG(dr.rating)::float8, COUNT(dr.id)
             FROM users u
             LEFT JOIN doctor_reviews dr ON u.id = dr.doctor_id
             WHERE u.id = $1 AND (u.role = 'doctor' OR u.role = 'physician')
             GROUP BY u.id"
        )
        .bind(doctor_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Doctor not found".to_string()))?;

        // Get specialties
        let specialties = sqlx::query_as::<_, DoctorSpecialty>(
            "SELECT * FROM doctor_specialties WHERE doctor_id = $1"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        // Get recent reviews
        let reviews = sqlx::query_as::<_, (Uuid, String, i32, Option<String>, chrono::DateTime<chrono::Utc>)>(
            "SELECT dr.id, u.name, dr.rating, dr.review, dr.created_at
             FROM doctor_reviews dr
             JOIN users u ON dr.patient_id = u.id
             WHERE dr.doctor_id = $1
             ORDER BY dr.created_at DESC
             LIMIT 5"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        let recent_reviews = reviews
            .into_iter()
            .map(|(id, name, rating, review, created_at)| DoctorReviewWithPatient {
                id,
                patient_name: name,
                rating,
                review,
                created_at,
            })
            .collect();

        // Get availability schedule
        let availability_schedule = sqlx::query_as::<_, DoctorAvailabilitySchedule>(
            "SELECT * FROM doctor_availability_schedule WHERE doctor_id = $1 ORDER BY day_of_week, start_time"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(DoctorDetailResponse {
            id: doctor_id,
            name: doctor.0,
            email: doctor.1,
            phone: doctor.2,
            address: doctor.3,
            city: doctor.4,
            state: doctor.5,
            country: doctor.6,
            postal_code: doctor.7,
            bio: doctor.8,
            profile_image_url: doctor.9,
            is_verified: doctor.10,
            specialties,
            average_rating: doctor.11,
            total_reviews: doctor.12,
            recent_reviews,
            availability_schedule,
        })
    }

    // ============ DOCTOR PROFILE ============

    pub async fn update_doctor_location(
        &self,
        doctor_id: Uuid,
        req: UpdateDoctorLocationRequest,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE users SET address = COALESCE($1, address), city = COALESCE($2, city),
                              state = COALESCE($3, state), country = COALESCE($4, country),
                              postal_code = COALESCE($5, postal_code),
                              latitude = COALESCE($6, latitude), longitude = COALESCE($7, longitude),
                              updated_at = NOW()
             WHERE id = $8"
        )
        .bind(req.address)
        .bind(req.city)
        .bind(req.state)
        .bind(req.country)
        .bind(req.postal_code)
        .bind(req.latitude)
        .bind(req.longitude)
        .bind(doctor_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn update_doctor_profile(
        &self,
        doctor_id: Uuid,
        req: UpdateDoctorProfileRequest,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE users SET bio = COALESCE($1, bio), profile_image_url = COALESCE($2, profile_image_url),
                              updated_at = NOW()
             WHERE id = $3"
        )
        .bind(req.bio)
        .bind(req.profile_image_url)
        .bind(doctor_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ FAVORITE DOCTORS ============

    pub async fn add_favorite_doctor(
        &self,
        patient_id: Uuid,
        doctor_id: Uuid,
    ) -> Result<FavoriteDoctor> {
        // Verify doctor exists
        sqlx::query_scalar::<_, String>(
            "SELECT id FROM users WHERE id = $1 AND (role = 'doctor' OR role = 'physician')"
        )
        .bind(doctor_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Doctor not found".to_string()))?;

        let favorite = sqlx::query_as::<_, FavoriteDoctor>(
            "INSERT INTO favorite_doctors (patient_id, doctor_id)
             VALUES ($1, $2)
             ON CONFLICT (patient_id, doctor_id) DO NOTHING
             RETURNING *"
        )
        .bind(patient_id)
        .bind(doctor_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Could not add favorite".to_string()))?;

        Ok(favorite)
    }

    pub async fn remove_favorite_doctor(
        &self,
        patient_id: Uuid,
        doctor_id: Uuid,
    ) -> Result<()> {
        sqlx::query("DELETE FROM favorite_doctors WHERE patient_id = $1 AND doctor_id = $2")
            .bind(patient_id)
            .bind(doctor_id)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn get_patient_favorite_doctors(
        &self,
        patient_id: Uuid,
    ) -> Result<Vec<DoctorSearchResult>> {
        let favorites = sqlx::query_as::<_, DoctorSearchResult>(
            "SELECT u.id, u.name, u.email, u.phone, u.address, u.city, u.state, u.country,
                    u.bio, u.profile_image_url, u.is_verified,
                    AVG(dr.rating)::float8 as average_rating, COUNT(dr.id) as total_reviews,
                    COUNT(DISTINCT ds.id) as specialties_count
             FROM favorite_doctors fd
             JOIN users u ON fd.doctor_id = u.id
             LEFT JOIN doctor_reviews dr ON u.id = dr.doctor_id
             LEFT JOIN doctor_specialties ds ON u.id = ds.doctor_id
             WHERE fd.patient_id = $1
             GROUP BY u.id
             ORDER BY u.name"
        )
        .bind(patient_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(favorites)
    }

    // ============ SEARCH HISTORY ============

    #[allow(dead_code)]
    pub async fn save_search(
        &self,
        user_id: Uuid,
        query: Option<&str>,
        filters: Option<serde_json::Value>,
        results_count: Option<i32>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO doctor_search_history (user_id, search_query, filters, results_count)
             VALUES ($1, $2, $3, $4)"
        )
        .bind(user_id)
        .bind(query)
        .bind(filters)
        .bind(results_count)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn get_search_history(&self, user_id: Uuid, limit: i64) -> Result<Vec<SearchHistory>> {
        let history = sqlx::query_as::<_, SearchHistory>(
            "SELECT * FROM doctor_search_history WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(history)
    }

    // ============ STATISTICS ============

    pub async fn get_specialty_stats(&self) -> Result<Vec<SpecialtyStats>> {
        let stats = sqlx::query_as::<_, (String, i64, Option<f64>)>(
            "SELECT ds.specialty, COUNT(DISTINCT ds.doctor_id), AVG(dr.rating)::float8
             FROM doctor_specialties ds
             LEFT JOIN doctor_reviews dr ON ds.doctor_id = dr.doctor_id
             GROUP BY ds.specialty
             ORDER BY COUNT(DISTINCT ds.doctor_id) DESC"
        )
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?
        .into_iter()
        .map(|(specialty, count, avg_rating)| SpecialtyStats {
            specialty,
            doctor_count: count,
            average_rating: avg_rating,
        })
        .collect();

        Ok(stats)
    }

    pub async fn get_city_stats(&self) -> Result<Vec<CityStats>> {
        let stats = sqlx::query_as::<_, (Option<String>, i64)>(
            "SELECT city, COUNT(*)
             FROM users
             WHERE (role = 'doctor' OR role = 'physician') AND city IS NOT NULL
             GROUP BY city
             ORDER BY COUNT(*) DESC"
        )
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?
        .into_iter()
        .filter_map(|(city, count)| {
            city.map(|name| CityStats {
                city: name,
                doctor_count: count,
            })
        })
        .collect();

        Ok(stats)
    }
}

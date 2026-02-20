use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::db::{
    AddSpecialtyRequest, Appointment, AppointmentStatus, BookAppointmentRequest,
    BulkCreateTimeSlotsRequest, CreateReviewRequest, CreateTimeSlotRequest,
    DoctorAvailabilitySchedule, DoctorReview, DoctorSpecialty, DoctorTimeSlot,
    SetAvailabilityScheduleRequest, TimeSlotStatus, UpdateAppointmentRequest,
};

#[derive(Clone)]
pub struct AppointmentService {
    db: PgPool,
}

impl AppointmentService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // ============ TIME SLOTS ============

    pub async fn create_time_slot(
        &self,
        doctor_id: Uuid,
        req: CreateTimeSlotRequest,
    ) -> Result<DoctorTimeSlot> {
        let duration = req.duration_minutes.unwrap_or(30);
        
        let slot = sqlx::query_as::<_, DoctorTimeSlot>(
            "INSERT INTO doctor_time_slots (doctor_id, date, start_time, end_time, duration_minutes, status)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING *"
        )
        .bind(doctor_id)
        .bind(req.date)
        .bind(req.start_time)
        .bind(req.end_time)
        .bind(duration)
        .bind(TimeSlotStatus::Available)
        .fetch_one(&self.db)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate") {
                ApiError::ValidationError("Time slot already exists for this date and time".to_string())
            } else {
                ApiError::InternalServerError
            }
        })?;

        Ok(slot)
    }

    pub async fn create_bulk_time_slots(
        &self,
        doctor_id: Uuid,
        req: BulkCreateTimeSlotsRequest,
    ) -> Result<Vec<DoctorTimeSlot>> {
        let duration = req.duration_minutes.unwrap_or(30);
        let mut slots = Vec::new();

        for date in req.dates {
            let slot = sqlx::query_as::<_, DoctorTimeSlot>(
                "INSERT INTO doctor_time_slots (doctor_id, date, start_time, end_time, duration_minutes, status)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT DO NOTHING
                 RETURNING *"
            )
            .bind(doctor_id)
            .bind(date)
            .bind(req.start_time)
            .bind(req.end_time)
            .bind(duration)
            .bind(TimeSlotStatus::Available)
            .fetch_optional(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

            if let Some(slot) = slot {
                slots.push(slot);
            }
        }

        Ok(slots)
    }

    pub async fn get_available_slots(
        &self,
        doctor_id: Uuid,
        date: NaiveDate,
    ) -> Result<Vec<DoctorTimeSlot>> {
        let slots = sqlx::query_as::<_, DoctorTimeSlot>(
            "SELECT * FROM doctor_time_slots 
             WHERE doctor_id = $1 AND date = $2 AND status = $3
             ORDER BY start_time"
        )
        .bind(doctor_id)
        .bind(date)
        .bind(TimeSlotStatus::Available)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(slots)
    }

    pub async fn get_available_slots_range(
        &self,
        doctor_id: Uuid,
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<DoctorTimeSlot>> {
        let slots = sqlx::query_as::<_, DoctorTimeSlot>(
            "SELECT * FROM doctor_time_slots 
             WHERE doctor_id = $1 AND date >= $2 AND date <= $3 AND status = $4
             ORDER BY date, start_time"
        )
        .bind(doctor_id)
        .bind(start_date)
        .bind(end_date)
        .bind(TimeSlotStatus::Available)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(slots)
    }

    // ============ APPOINTMENTS ============

    pub async fn book_appointment(
        &self,
        patient_id: Uuid,
        req: BookAppointmentRequest,
    ) -> Result<Appointment> {
        // Get the time slot
        let time_slot = sqlx::query_as::<_, DoctorTimeSlot>(
            "SELECT * FROM doctor_time_slots WHERE id = $1"
        )
        .bind(req.time_slot_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Time slot not found".to_string()))?;

        // Verify slot is available
        if time_slot.status != TimeSlotStatus::Available {
            return Err(ApiError::ValidationError("Time slot is not available".to_string()));
        }

        // Verify doctor_id matches
        if time_slot.doctor_id != req.doctor_id {
            return Err(ApiError::ValidationError("Doctor ID does not match time slot".to_string()));
        }

        // Begin transaction
        let mut tx = self.db.begin().await
            .map_err(|_| ApiError::InternalServerError)?;

        // Create appointment
        let appointment = sqlx::query_as::<_, Appointment>(
            "INSERT INTO appointments (patient_id, doctor_id, time_slot_id, appointment_date, start_time, end_time, status, reason_for_visit)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING *"
        )
        .bind(patient_id)
        .bind(req.doctor_id)
        .bind(req.time_slot_id)
        .bind(time_slot.date)
        .bind(time_slot.start_time)
        .bind(time_slot.end_time)
        .bind(AppointmentStatus::Scheduled)
        .bind(&req.reason_for_visit)
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        // Mark time slot as booked
        sqlx::query(
            "UPDATE doctor_time_slots SET status = $1, updated_at = NOW() WHERE id = $2"
        )
        .bind(TimeSlotStatus::Booked)
        .bind(req.time_slot_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        tx.commit().await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(appointment)
    }

    pub async fn get_patient_appointments(
        &self,
        patient_id: Uuid,
    ) -> Result<Vec<Appointment>> {
        let appointments = sqlx::query_as::<_, Appointment>(
            "SELECT * FROM appointments WHERE patient_id = $1 ORDER BY appointment_date DESC"
        )
        .bind(patient_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(appointments)
    }

    pub async fn get_doctor_appointments(
        &self,
        doctor_id: Uuid,
    ) -> Result<Vec<Appointment>> {
        let appointments = sqlx::query_as::<_, Appointment>(
            "SELECT * FROM appointments WHERE doctor_id = $1 ORDER BY appointment_date DESC"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(appointments)
    }

    pub async fn get_appointment(&self, appointment_id: Uuid) -> Result<Appointment> {
        let appointment = sqlx::query_as::<_, Appointment>(
            "SELECT * FROM appointments WHERE id = $1"
        )
        .bind(appointment_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Appointment not found".to_string()))?;

        Ok(appointment)
    }

    pub async fn update_appointment(
        &self,
        appointment_id: Uuid,
        req: UpdateAppointmentRequest,
    ) -> Result<Appointment> {
        let appointment = sqlx::query_as::<_, Appointment>(
            "SELECT * FROM appointments WHERE id = $1"
        )
        .bind(appointment_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Appointment not found".to_string()))?;

        let status = req.status.unwrap_or(appointment.status);
        let reason = req.reason_for_visit.or(appointment.reason_for_visit);
        let notes = req.notes.or(appointment.notes);

        let updated = sqlx::query_as::<_, Appointment>(
            "UPDATE appointments SET status = $1, reason_for_visit = $2, notes = $3, updated_at = NOW()
             WHERE id = $4
             RETURNING *"
        )
        .bind(status)
        .bind(reason)
        .bind(notes)
        .bind(appointment_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    pub async fn cancel_appointment(&self, appointment_id: Uuid) -> Result<()> {
        let appointment = sqlx::query_as::<_, Appointment>(
            "SELECT * FROM appointments WHERE id = $1"
        )
        .bind(appointment_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Appointment not found".to_string()))?;

        if appointment.status == AppointmentStatus::Cancelled {
            return Err(ApiError::ValidationError("Appointment is already cancelled".to_string()));
        }

        let mut tx = self.db.begin().await
            .map_err(|_| ApiError::InternalServerError)?;

        // Update appointment status
        sqlx::query(
            "UPDATE appointments SET status = $1, updated_at = NOW() WHERE id = $2"
        )
        .bind(AppointmentStatus::Cancelled)
        .bind(appointment_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        // Mark time slot as available again
        sqlx::query(
            "UPDATE doctor_time_slots SET status = $1, updated_at = NOW() WHERE id = $2"
        )
        .bind(TimeSlotStatus::Available)
        .bind(appointment.time_slot_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        tx.commit().await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ SPECIALTIES ============

    pub async fn add_specialty(
        &self,
        doctor_id: Uuid,
        req: AddSpecialtyRequest,
    ) -> Result<DoctorSpecialty> {
        let specialty = sqlx::query_as::<_, DoctorSpecialty>(
            "INSERT INTO doctor_specialties (doctor_id, specialty, years_of_experience)
             VALUES ($1, $2, $3)
             RETURNING *"
        )
        .bind(doctor_id)
        .bind(&req.specialty)
        .bind(req.years_of_experience)
        .fetch_one(&self.db)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate") {
                ApiError::ValidationError("Specialty already exists for this doctor".to_string())
            } else {
                ApiError::InternalServerError
            }
        })?;

        Ok(specialty)
    }

    pub async fn get_doctor_specialties(&self, doctor_id: Uuid) -> Result<Vec<DoctorSpecialty>> {
        let specialties = sqlx::query_as::<_, DoctorSpecialty>(
            "SELECT * FROM doctor_specialties WHERE doctor_id = $1"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(specialties)
    }

    // ============ REVIEWS ============

    pub async fn create_review(
        &self,
        patient_id: Uuid,
        req: CreateReviewRequest,
    ) -> Result<DoctorReview> {
        // Verify appointment exists and belongs to patient
        let appointment = sqlx::query_as::<_, Appointment>(
            "SELECT * FROM appointments WHERE id = $1 AND patient_id = $2"
        )
        .bind(req.appointment_id)
        .bind(patient_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Appointment not found".to_string()))?;

        if req.rating < 1 || req.rating > 5 {
            return Err(ApiError::ValidationError("Rating must be between 1 and 5".to_string()));
        }

        let review = sqlx::query_as::<_, DoctorReview>(
            "INSERT INTO doctor_reviews (doctor_id, patient_id, rating, review, appointment_id)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING *"
        )
        .bind(appointment.doctor_id)
        .bind(patient_id)
        .bind(req.rating)
        .bind(&req.review)
        .bind(req.appointment_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(review)
    }

    pub async fn get_doctor_reviews(&self, doctor_id: Uuid) -> Result<Vec<DoctorReview>> {
        let reviews = sqlx::query_as::<_, DoctorReview>(
            "SELECT * FROM doctor_reviews WHERE doctor_id = $1 ORDER BY created_at DESC"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(reviews)
    }

    #[allow(dead_code)]
    pub async fn get_doctor_rating(&self, doctor_id: Uuid) -> Result<(Option<f64>, i64)> {
        #[derive(sqlx::FromRow)]
        struct RatingResult {
            avg_rating: Option<f64>,
            total_reviews: i64,
        }

        let result = sqlx::query_as::<_, RatingResult>(
            "SELECT AVG(rating)::float8 as avg_rating, COUNT(*) as total_reviews FROM doctor_reviews WHERE doctor_id = $1"
        )
        .bind(doctor_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok((result.avg_rating, result.total_reviews))
    }

    // ============ AVAILABILITY SCHEDULE ============

    pub async fn set_availability_schedule(
        &self,
        doctor_id: Uuid,
        req: SetAvailabilityScheduleRequest,
    ) -> Result<DoctorAvailabilitySchedule> {
        if req.day_of_week < 0 || req.day_of_week > 6 {
            return Err(ApiError::ValidationError("Day of week must be between 0 and 6".to_string()));
        }

        let schedule = sqlx::query_as::<_, DoctorAvailabilitySchedule>(
            "INSERT INTO doctor_availability_schedule (doctor_id, day_of_week, start_time, end_time, is_available)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (doctor_id, day_of_week, start_time) DO UPDATE
             SET end_time = EXCLUDED.end_time, is_available = EXCLUDED.is_available, updated_at = NOW()
             RETURNING *"
        )
        .bind(doctor_id)
        .bind(req.day_of_week)
        .bind(req.start_time)
        .bind(req.end_time)
        .bind(req.is_available)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(schedule)
    }

    pub async fn get_availability_schedule(&self, doctor_id: Uuid) -> Result<Vec<DoctorAvailabilitySchedule>> {
        let schedule = sqlx::query_as::<_, DoctorAvailabilitySchedule>(
            "SELECT * FROM doctor_availability_schedule WHERE doctor_id = $1 ORDER BY day_of_week, start_time"
        )
        .bind(doctor_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(schedule)
    }
}

mod tests {
    #[cfg(test)]
    mod appointment_service_tests {
        use super::*;

        // Add tests here when needed
    }
}

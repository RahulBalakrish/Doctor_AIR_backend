use actix_web::{web, HttpResponse};
use chrono::NaiveDate;

use crate::errors::Result;
use crate::middleware::auth::AuthExtractor;
use crate::models::db::{
    AddSpecialtyRequest, AvailableSlotResponse, BookAppointmentRequest,
    BulkCreateTimeSlotsRequest, CreateReviewRequest, CreateTimeSlotRequest,
    SetAvailabilityScheduleRequest, UpdateAppointmentRequest,
};
use crate::models::{MessageResponse, UserRole};
use crate::state::AppState;

// ============ TIME SLOTS (Doctor only) ============

pub async fn create_time_slot(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<CreateTimeSlotRequest>,
) -> Result<HttpResponse> {
    // Verify user is a doctor
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let slot = data.appointment_service
        .create_time_slot(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(slot))
}

pub async fn create_bulk_time_slots(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<BulkCreateTimeSlotsRequest>,
) -> Result<HttpResponse> {
    // Verify user is a doctor
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let slots = data.appointment_service
        .create_bulk_time_slots(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(slots))
}

// ============ AVAILABLE SLOTS (Patient can view) ============

pub async fn get_available_slots(
    data: web::Data<AppState>,
    doctor_id: web::Path<uuid::Uuid>,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let date_str = params.get("date")
        .ok_or(crate::errors::ApiError::ValidationError("Date parameter required".to_string()))?;
    
    let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|_| crate::errors::ApiError::ValidationError("Invalid date format. Use YYYY-MM-DD".to_string()))?;

    let slots = data
        .appointment_service
        .get_available_slots(doctor_id.into_inner(), date)
        .await?;

    let response: Vec<AvailableSlotResponse> = slots.into_iter().map(|slot| {
        AvailableSlotResponse {
            time_slot_id: slot.id,
            date: slot.date,
            start_time: slot.start_time,
            end_time: slot.end_time,
        }
    }).collect();

    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_available_slots_range(
    data: web::Data<AppState>,
    doctor_id: web::Path<uuid::Uuid>,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let start_date_str = params.get("start_date")
        .ok_or(crate::errors::ApiError::ValidationError("start_date parameter required".to_string()))?;
    let end_date_str = params.get("end_date")
        .ok_or(crate::errors::ApiError::ValidationError("end_date parameter required".to_string()))?;

    let start_date = NaiveDate::parse_from_str(start_date_str, "%Y-%m-%d")
        .map_err(|_| crate::errors::ApiError::ValidationError("Invalid start_date format. Use YYYY-MM-DD".to_string()))?;
    let end_date = NaiveDate::parse_from_str(end_date_str, "%Y-%m-%d")
        .map_err(|_| crate::errors::ApiError::ValidationError("Invalid end_date format. Use YYYY-MM-DD".to_string()))?;

    let slots = data
        .appointment_service
        .get_available_slots_range(doctor_id.into_inner(), start_date, end_date)
        .await?;

    let response: Vec<AvailableSlotResponse> = slots.into_iter().map(|slot| {
        AvailableSlotResponse {
            time_slot_id: slot.id,
            date: slot.date,
            start_time: slot.start_time,
            end_time: slot.end_time,
        }
    }).collect();

    Ok(HttpResponse::Ok().json(response))
}

// ============ APPOINTMENTS ============

pub async fn book_appointment(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<BookAppointmentRequest>,
) -> Result<HttpResponse> {
    // Only patients can book
    if claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let appointment = data.appointment_service
        .book_appointment(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(appointment))
}

pub async fn get_my_appointments(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let appointments = data.appointment_service
        .get_patient_appointments(claims.claims.sub)
        .await?;

    Ok(HttpResponse::Ok().json(appointments))
}

pub async fn get_doctor_appointments(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    // Only doctors can view their appointments
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let appointments = data.appointment_service
        .get_doctor_appointments(claims.claims.sub)
        .await?;

    Ok(HttpResponse::Ok().json(appointments))
}

pub async fn get_appointment(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    appointment_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let appointment = data.appointment_service
        .get_appointment(appointment_id.into_inner())
        .await?;

    // Verify user is either the patient or doctor for this appointment
    if appointment.patient_id != claims.claims.sub && appointment.doctor_id != claims.claims.sub {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    Ok(HttpResponse::Ok().json(appointment))
}

pub async fn update_appointment(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    appointment_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateAppointmentRequest>,
) -> Result<HttpResponse> {
    let appointment_id = appointment_id.into_inner();
    let appointment = data.appointment_service
        .get_appointment(appointment_id)
        .await?;

    // Verify user is either the patient or doctor for this appointment
    if appointment.patient_id != claims.claims.sub && appointment.doctor_id != claims.claims.sub {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let updated = data
        .appointment_service
        .update_appointment(appointment_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(updated))
}

pub async fn cancel_appointment(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    appointment_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let appointment_id = appointment_id.into_inner();
    let appointment = data.appointment_service
        .get_appointment(appointment_id)
        .await?;

    // Verify user is either the patient or doctor for this appointment
    if appointment.patient_id != claims.claims.sub && appointment.doctor_id != claims.claims.sub {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    data
        .appointment_service
        .cancel_appointment(appointment_id)
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Appointment cancelled successfully".to_string(),
    }))
}

// ============ SPECIALTIES (Doctor only) ============

pub async fn add_specialty(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<AddSpecialtyRequest>,
) -> Result<HttpResponse> {
    // Verify user is a doctor
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let specialty = data.appointment_service
        .add_specialty(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(specialty))
}

pub async fn get_doctor_specialties(
    data: web::Data<AppState>,
    doctor_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let specialties = data.appointment_service
        .get_doctor_specialties(doctor_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(specialties))
}

// ============ REVIEWS ============

pub async fn create_review(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<CreateReviewRequest>,
) -> Result<HttpResponse> {
    // Only patients can create reviews
    if claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let review = data.appointment_service
        .create_review(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(review))
}

pub async fn get_doctor_reviews(
    data: web::Data<AppState>,
    doctor_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let reviews = data.appointment_service
        .get_doctor_reviews(doctor_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(reviews))
}

// ============ AVAILABILITY SCHEDULE (Doctor only) ============

pub async fn set_availability_schedule(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<SetAvailabilityScheduleRequest>,
) -> Result<HttpResponse> {
    // Verify user is a doctor
    if claims.claims.role != UserRole::Doctor && claims.claims.role != UserRole::Physician {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let schedule = data.appointment_service
        .set_availability_schedule(claims.claims.sub, payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(schedule))
}

pub async fn get_availability_schedule(
    data: web::Data<AppState>,
    doctor_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let schedule = data.appointment_service
        .get_availability_schedule(doctor_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(schedule))
}

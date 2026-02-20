use actix_web::web::{self, ServiceConfig};
use crate::handlers;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/", web::get().to(handlers::auth::health))
            .route("/auth/signup", web::post().to(handlers::auth::signup))
            .route("/auth/login", web::post().to(handlers::auth::login))
            .route(
                "/password/reset/request",
                web::post().to(handlers::auth::password_reset_request),
            )
            .route(
                "/password/reset/confirm",
                web::post().to(handlers::auth::password_reset_confirm),
            )
            .route("/password", web::patch().to(handlers::auth::password_change))
            // Profile routes (require auth)
            .route("/profile", web::get().to(handlers::profile::get_profile))
            .route("/profile", web::patch().to(handlers::profile::update_profile))
            .route("/account", web::delete().to(handlers::profile::delete_account))
            // Protected routes (require auth)
            .route("/appointments", web::get().to(handlers::appointments::get_my_appointments))
            .route("/appointments", web::post().to(handlers::appointments::book_appointment))
            .route("/appointments/:id", web::get().to(handlers::appointments::get_appointment))
            .route("/appointments/:id", web::patch().to(handlers::appointments::update_appointment))
            .route("/appointments/:id/cancel", web::post().to(handlers::appointments::cancel_appointment))
            
            // Doctor only
            .route("/time-slots", web::post().to(handlers::appointments::create_time_slot))
            .route("/time-slots/bulk", web::post().to(handlers::appointments::create_bulk_time_slots))
            .route("/doctor/appointments", web::get().to(handlers::appointments::get_doctor_appointments))
            .route("/availability-schedule", web::post().to(handlers::appointments::set_availability_schedule))
            .route("/specialties", web::post().to(handlers::appointments::add_specialty))
            
            // Public routes
            .route("/doctors/:doctor_id/slots", web::get().to(handlers::appointments::get_available_slots))
            .route("/doctors/:doctor_id/slots/range", web::get().to(handlers::appointments::get_available_slots_range))
            .route("/doctors/:doctor_id/specialties", web::get().to(handlers::appointments::get_doctor_specialties))
            .route("/doctors/:doctor_id/reviews", web::get().to(handlers::appointments::get_doctor_reviews))
            .route("/doctors/:doctor_id/availability", web::get().to(handlers::appointments::get_availability_schedule))
            
            // Reviews
            .route("/reviews", web::post().to(handlers::appointments::create_review))

            // ============ MESSAGING ROUTES (Protected) ============
            .route("/messages/send", web::post().to(handlers::messaging::send_message))
            .route("/messages/unread-count", web::get().to(handlers::messaging::get_unread_message_count))

            // Conversations
            .route("/conversations", web::get().to(handlers::messaging::get_conversations))
            .route("/conversations/:user_id/messages", web::get().to(handlers::messaging::get_conversation))

            // Mark as read
            .route("/messages/:message_id/read", web::post().to(handlers::messaging::mark_message_as_read))

            // ============ NOTIFICATIONS ROUTES (Protected) ============
            .route("/notifications", web::get().to(handlers::messaging::get_notifications))
            .route("/notifications/unread-count", web::get().to(handlers::messaging::get_unread_count))
            .route("/notifications/:notification_id/read", web::post().to(handlers::messaging::mark_notification_as_read))

            // Notification preferences
            .route("/notification-preferences", web::get().to(handlers::messaging::get_notification_preferences))
            .route("/notification-preferences", web::patch().to(handlers::messaging::update_notification_preferences))

            // ============ PUSH TOKENS (Protected) ============
            .route("/push-tokens", web::post().to(handlers::messaging::register_push_token))
            .route("/push-tokens", web::get().to(handlers::messaging::get_push_tokens))
            .route("/push-tokens/:token_id", web::delete().to(handlers::messaging::deactivate_push_token))

            // ============ SEARCH ROUTES ============
            // Public routes (no auth needed)
            .route("/doctors/search", web::get().to(handlers::search::search_doctors))
            .route("/doctors/:doctor_id", web::get().to(handlers::search::get_doctor_detail))
            .route("/doctors/stats/specialties", web::get().to(handlers::search::get_specialty_stats))
            .route("/doctors/stats/cities", web::get().to(handlers::search::get_city_stats))

            // Protected routes (require auth)
            .route("/doctors/favorites", web::get().to(handlers::search::get_favorite_doctors))
            .route("/doctors/:doctor_id/favorite", web::post().to(handlers::search::add_favorite_doctor))
            .route("/doctors/:doctor_id/favorite", web::delete().to(handlers::search::remove_favorite_doctor))
            .route("/search-history", web::get().to(handlers::search::get_search_history))

            // Doctor only
            .route("/doctor/profile", web::patch().to(handlers::search::update_doctor_profile))
            .route("/doctor/location", web::patch().to(handlers::search::update_doctor_location))

            // ============ ADMIN ROUTES (Protected) ============
            // Dashboard (Admin only)
            .route("/admin/dashboard", web::get().to(handlers::admin::get_dashboard_stats))

            // Admin Management (Super Admin only)
            .route("/admin/admins", web::post().to(handlers::admin::create_admin))
            .route("/admin/admins", web::get().to(handlers::admin::list_admins))
            .route("/admin/admins/:admin_id", web::get().to(handlers::admin::get_admin))
            .route("/admin/admins/:admin_id", web::patch().to(handlers::admin::update_admin))

            // User Reports (Moderator)
            .route("/admin/reports/users", web::post().to(handlers::admin::create_user_report))
            .route("/admin/reports/users", web::get().to(handlers::admin::get_user_reports))
            .route(
                "/admin/reports/users/:report_id/review",
                web::post().to(handlers::admin::review_user_report),
            )

            // Doctor Verification (Admin)
            .route(
                "/admin/verifications/doctors",
                web::get().to(handlers::admin::get_pending_verifications),
            )
            .route(
                "/admin/verifications/doctors",
                web::post().to(handlers::admin::verify_doctor),
            )

            // Announcements (Admin)
            .route("/admin/announcements", web::post().to(handlers::admin::create_announcement))
            .route("/admin/announcements", web::get().to(handlers::admin::get_announcements))
            .route(
                "/admin/announcements/:announcement_id",
                web::patch().to(handlers::admin::update_announcement),
            )

            // Support Tickets (Support staff)
            .route(
                "/admin/support-tickets",
                web::post().to(handlers::admin::create_support_ticket),
            )
            .route(
                "/admin/support-tickets",
                web::get().to(handlers::admin::get_support_tickets),
            )
            .route(
                "/admin/support-tickets/:ticket_id",
                web::patch().to(handlers::admin::update_support_ticket),
            )

            // Audit Logs (Super Admin)
            .route("/admin/logs/audit", web::get().to(handlers::admin::get_audit_logs))

            // ============ NOTIFICATION ROUTES (Protected) ============
            // Email templates
            .route("/notifications/email/templates", web::post().to(handlers::notifications::create_email_template))
            .route("/notifications/email/templates", web::get().to(handlers::notifications::list_email_templates))
            .route("/notifications/email/templates/:name", web::get().to(handlers::notifications::get_email_template))
            .route(
                "/notifications/email/templates/:template_id",
                web::patch().to(handlers::notifications::update_email_template),
            )

            // Email send/logs
            .route("/notifications/email/send", web::post().to(handlers::notifications::send_email))
            .route(
                "/notifications/email/send-templated",
                web::post().to(handlers::notifications::send_templated_email),
            )
            .route("/notifications/email/send-bulk", web::post().to(handlers::notifications::send_bulk_email))
            .route("/notifications/email/logs", web::get().to(handlers::notifications::get_email_logs))

            // SMS send/logs
            .route("/notifications/sms/send", web::post().to(handlers::notifications::send_sms))
            .route("/notifications/sms/logs", web::get().to(handlers::notifications::get_sms_logs))

            // Blacklists
            .route("/notifications/blacklist/email", web::post().to(handlers::notifications::add_email_blacklist))
            .route(
                "/notifications/blacklist/email/:email",
                web::delete().to(handlers::notifications::remove_email_blacklist),
            )
            .route("/notifications/blacklist/sms", web::post().to(handlers::notifications::add_sms_blacklist))
            .route(
                "/notifications/blacklist/sms/:phone_number",
                web::delete().to(handlers::notifications::remove_sms_blacklist),
            )

            // Statistics
            .route("/notifications/email/stats", web::get().to(handlers::notifications::get_email_statistics))
            .route("/notifications/sms/stats", web::get().to(handlers::notifications::get_sms_statistics))

            // ============ HEALTH DOCUMENTS (Protected) ============
            .route(
                "/patients/:patient_id/documents",
                web::post().to(handlers::health_documents::upload_document),
            )
            .route(
                "/patients/:patient_id/documents",
                web::get().to(handlers::health_documents::get_patient_documents),
            )
            .route(
                "/documents/:document_id",
                web::get().to(handlers::health_documents::get_document),
            )
            .route(
                "/documents/:document_id",
                web::patch().to(handlers::health_documents::update_document),
            )
            .route(
                "/documents/:document_id",
                web::delete().to(handlers::health_documents::delete_document),
            )
            .route(
                "/documents/:document_id/download",
                web::get().to(handlers::health_documents::download_document),
            )

            // Medical conditions
            .route(
                "/patients/:patient_id/conditions",
                web::post().to(handlers::health_documents::add_medical_condition),
            )
            .route(
                "/patients/:patient_id/conditions",
                web::get().to(handlers::health_documents::get_patient_conditions),
            )
            .route(
                "/patients/:patient_id/conditions/:condition_id",
                web::patch().to(handlers::health_documents::update_medical_condition),
            )
            .route(
                "/patients/:patient_id/conditions/:condition_id",
                web::delete().to(handlers::health_documents::delete_medical_condition),
            )

            // Allergies
            .route(
                "/patients/:patient_id/allergies",
                web::post().to(handlers::health_documents::add_allergy),
            )
            .route(
                "/patients/:patient_id/allergies",
                web::get().to(handlers::health_documents::get_patient_allergies),
            )
            .route(
                "/patients/:patient_id/allergies/:allergy_id",
                web::patch().to(handlers::health_documents::update_allergy),
            )
            .route(
                "/patients/:patient_id/allergies/:allergy_id",
                web::delete().to(handlers::health_documents::delete_allergy),
            )

            // Vaccinations
            .route(
                "/patients/:patient_id/vaccinations",
                web::post().to(handlers::health_documents::add_vaccination),
            )
            .route(
                "/patients/:patient_id/vaccinations",
                web::get().to(handlers::health_documents::get_patient_vaccinations),
            )
            .route(
                "/patients/:patient_id/vaccinations/:vaccination_id",
                web::patch().to(handlers::health_documents::update_vaccination),
            )
            .route(
                "/patients/:patient_id/vaccinations/:vaccination_id",
                web::delete().to(handlers::health_documents::delete_vaccination),
            )

            // Medical summary
            .route(
                "/patients/:patient_id/medical-summary",
                web::patch().to(handlers::health_documents::update_medical_summary),
            )
            .route(
                "/patients/:patient_id/medical-summary",
                web::get().to(handlers::health_documents::get_medical_summary),
            )

            // Document sharing
            .route(
                "/documents/:document_id/share",
                web::post().to(handlers::health_documents::share_document),
            )
            .route(
                "/documents/shared-with-me",
                web::get().to(handlers::health_documents::get_shared_documents),
            )
            .route(
                "/documents/:document_id/share/:user_id",
                web::delete().to(handlers::health_documents::revoke_document_sharing),
            )

            // Health records summary
            .route(
                "/patients/:patient_id/health-summary",
                web::get().to(handlers::health_documents::get_patient_health_summary),
            )

    );
}

use actix_web::body::EitherBody;
use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{http::StatusCode, web, Error, HttpResponse};
use futures_util::future::{ok, LocalBoxFuture, Ready};
use std::task::{Context, Poll};
use std::time::SystemTime;

use crate::models::ErrorResponse;
use crate::state::AppState;

pub struct Auth;

pub struct AuthMiddleware<S> {
    service: S,
}

impl<S, B> Transform<S, ServiceRequest> for Auth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Transform = AuthMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(AuthMiddleware { service })
    }
}

impl<S, B> Service<ServiceRequest> for AuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, ctx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let path = req.path().to_string();
        let method = req.method().to_string();
        let is_public = is_public_route(&method, &path);

        if is_public {
            let fut = self.service.call(req);
            return Box::pin(async move { fut.await.map(|res| res.map_into_left_body()) });
        }

        let app_data = match req.app_data::<web::Data<AppState>>() {
            Some(data) => data.clone(),
            None => {
                let response = HttpResponse::InternalServerError().json(ErrorResponse {
                    error: "app state unavailable".to_string(),
                });
                return Box::pin(async move {
                    Ok(req.into_response(response.map_into_right_body()))
                });
            }
        };

        let token = match extract_bearer_token(&req) {
            Ok(token) => token,
            Err(response) => {
                return Box::pin(async move {
                    Ok(req.into_response(response.map_into_right_body()))
                })
            }
        };

        let mut sessions = match app_data.sessions.lock() {
            Ok(guard) => guard,
            Err(_) => {
                let response = HttpResponse::InternalServerError().json(ErrorResponse {
                    error: "session store unavailable".to_string(),
                });
                return Box::pin(async move {
                    Ok(req.into_response(response.map_into_right_body()))
                });
            }
        };

        let session = match sessions.get(&token) {
            Some(session) => session.clone(),
            None => {
                let response = HttpResponse::Unauthorized().json(ErrorResponse {
                    error: "invalid or expired token".to_string(),
                });
                return Box::pin(async move {
                    Ok(req.into_response(response.map_into_right_body()))
                });
            }
        };
        if session.expires_at <= SystemTime::now() {
            sessions.remove(&token);
            let response = HttpResponse::Unauthorized().json(ErrorResponse {
                error: "session expired".to_string(),
            });
            return Box::pin(async move {
                Ok(req.into_response(response.map_into_right_body()))
            });
        }
        drop(sessions);

        let fut = self.service.call(req);
        Box::pin(async move { fut.await.map(|res| res.map_into_left_body()) })
    }
}

fn is_public_route(method: &str, path: &str) -> bool {
    if method == "GET" && path == "/" {
        return true;
    }

    matches!(
        (method, path),
        ("POST", "/patients/signup")
            | ("POST", "/patients/login")
            | ("POST", "/patients/signup/google")
            | ("POST", "/patients/login/google")
            | ("POST", "/patients/login/phone/request")
            | ("POST", "/patients/login/phone/verify")
            | ("POST", "/patients/password/reset/request")
            | ("POST", "/patients/password/reset/confirm")
            | ("POST", "/doctors/signup")
            | ("POST", "/doctors/login")
            | ("POST", "/doctors/signup/google")
            | ("POST", "/doctors/login/google")
            | ("POST", "/doctors/login/phone/request")
            | ("POST", "/doctors/login/phone/verify")
            | ("POST", "/doctors/password/reset/request")
            | ("POST", "/doctors/password/reset/confirm")
            | ("POST", "/physicians/signup")
            | ("POST", "/physicians/login")
            | ("POST", "/physicians/signup/google")
            | ("POST", "/physicians/login/google")
            | ("POST", "/physicians/login/phone/request")
            | ("POST", "/physicians/login/phone/verify")
            | ("POST", "/physicians/password/reset/request")
            | ("POST", "/physicians/password/reset/confirm")
            | ("POST", "/phlebotomists/signup")
            | ("POST", "/phlebotomists/login")
            | ("POST", "/phlebotomists/signup/google")
            | ("POST", "/phlebotomists/login/google")
            | ("POST", "/phlebotomists/login/phone/request")
            | ("POST", "/phlebotomists/login/phone/verify")
            | ("POST", "/phlebotomists/password/reset/request")
            | ("POST", "/phlebotomists/password/reset/confirm")
    )
}


fn extract_bearer_token(req: &ServiceRequest) -> Result<String, HttpResponse> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "missing authorization token"))?;

    let token = header
        .strip_prefix("Bearer ")
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "invalid authorization scheme"))?;

    if token.trim().is_empty() {
        return Err(error_response(
            StatusCode::UNAUTHORIZED,
            "authorization token is empty",
        ));
    }

    Ok(token.to_string())
}

fn error_response(status: StatusCode, message: &str) -> HttpResponse {
    HttpResponse::build(status).json(ErrorResponse {
        error: message.to_string(),
    })
}

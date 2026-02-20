use actix_web::dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{Error, HttpMessage};
use futures_util::future::LocalBoxFuture;
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use log::info;
use serde::{Deserialize, Serialize};
use std::future::{ready, Ready};
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::UserRole;
use crate::state::AppState;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: Uuid,
    pub email: String,
    pub role: UserRole,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Clone, Debug)]
pub struct AuthExtractor {
    pub claims: TokenClaims,
}

pub struct AuthMiddleware;

pub struct AuthMiddlewareService<S> {
    service: S,
}

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddlewareService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService { service }))
    }
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let path = req.path().to_string();

        // Skip auth for public routes
        if self.is_public_route(&path) {
            info!("Skipping auth for public route: {}", path);
            let fut = self.service.call(req);
            return Box::pin(async move { fut.await });
        }

        info!("auth middleware invoked for {} {}", req.method(), req.path());

        let auth_header = req
            .headers()
            .get("Authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(|v| v.to_string());

        let app_state = match req.app_data::<actix_web::web::Data<AppState>>() {
            Some(data) => data.clone(),
            None => {
                info!("AppState not found");
                let err: Error = ApiError::InternalServerError.into();
                return Box::pin(async move { Err(err) });
            }
        };

        match auth_header {
            Some(token) => {
                match decode_token(&token, &app_state.jwt_secret) {
                    Ok(claims) => {
                        info!("Token decoded successfully for user: {}", claims.sub);
                        req.extensions_mut().insert(AuthExtractor { claims });
                        let fut = self.service.call(req);
                        Box::pin(async move { fut.await })
                    }
                    Err(err) => {
                        info!("Token decode failed: {:?}", err);
                        Box::pin(async move { Err(err.into()) })
                    }
                }
            }
            None => {
                info!("No authorization header found");
                Box::pin(async move { Err(ApiError::Unauthorized.into()) })
            }
        }
    }
}

impl<S, B> AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    fn is_public_route(&self, path: &str) -> bool {
        path == "/"
            || path.starts_with("/auth/")
            || path.starts_with("/password/reset/")
            || path.ends_with("/direct-test")
    }
}

fn decode_token(token: &str, secret: &str) -> Result<TokenClaims, ApiError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    let token_data = decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|err| {
        info!("JWT decode error: {:?}", err);
        ApiError::InvalidToken
    })?;
    Ok(token_data.claims)
}

impl actix_web::FromRequest for AuthExtractor {
    type Error = Error;
    type Future = Ready<Result<Self, Error>>;

    fn from_request(req: &actix_web::HttpRequest, _: &mut actix_web::dev::Payload) -> Self::Future {
        if let Some(extractor) = req.extensions().get::<AuthExtractor>() {
            return ready(Ok(extractor.clone()));
        }
        ready(Err(ApiError::Unauthorized.into()))
    }
}
use actix_web::{http::StatusCode, HttpResponse};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

use crate::handlers::error_response;

#[derive(Debug, Deserialize)]
struct GoogleKeys {
    keys: Vec<GoogleJwk>,
}

#[derive(Debug, Deserialize)]
struct GoogleJwk {
    kid: String,
    n: String,
    e: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct GoogleClaims {
    pub email: String,
    pub email_verified: bool,
    pub name: Option<String>,
    pub sub: String,
    pub aud: String,
    pub iss: String,
    pub exp: usize,
    pub iat: usize,
}

pub async fn verify_google_id_token(token: &str, client_id: &str) -> Result<GoogleClaims, HttpResponse> {
    let header = decode_header(token)
        .map_err(|_| error_response(StatusCode::UNAUTHORIZED, "invalid google token header"))?;
    let kid = header
        .kid
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "missing google token key id"))?;

    let keys = fetch_google_keys()
        .await
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch google keys"))?;

    let key = keys
        .keys
        .into_iter()
        .find(|key| key.kid == kid)
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "google key not found"))?;

    let decoding_key = DecodingKey::from_rsa_components(&key.n, &key.e)
        .map_err(|_| error_response(StatusCode::UNAUTHORIZED, "invalid google key"))?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[client_id]);
    validation.set_issuer(&["https://accounts.google.com", "accounts.google.com"]);

    let token_data = decode::<GoogleClaims>(token, &decoding_key, &validation)
        .map_err(|_| error_response(StatusCode::UNAUTHORIZED, "google token verification failed"))?;

    Ok(token_data.claims)
}

async fn fetch_google_keys() -> Result<GoogleKeys, reqwest::Error> {
    reqwest::get("https://www.googleapis.com/oauth2/v3/certs")
        .await?
        .json::<GoogleKeys>()
        .await
}

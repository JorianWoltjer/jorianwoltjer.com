use std::{env, sync::LazyLock};

use axum::{
    extract::State,
    http::{self, HeaderMap, StatusCode},
    response::IntoResponse,
    Extension, Json,
};
use serde::Deserialize;
use tower_sessions::Session;

use crate::{handler::internal_error, html_template, schema::*, templates::*, AppState};

use super::MiddlewareData;

static TURNSTILE_SITE_KEY: LazyLock<String> =
    LazyLock::new(|| env::var("TURNSTILE_SITE_KEY").unwrap_or_default());
static TURNSTILE_SECRET_KEY: LazyLock<Option<String>> = LazyLock::new(|| {
    env::var("TURNSTILE_SECRET_KEY")
        .ok()
        .filter(|secret| !secret.trim().is_empty())
});
static TURNSTILE_CLIENT: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

pub(crate) fn turnstile_enabled() -> bool {
    TURNSTILE_SECRET_KEY.is_some()
}

#[derive(Deserialize)]
struct TurnstileResponse {
    success: bool,
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    action: String,
}

impl TurnstileResponse {
    fn valid_for_login(&self) -> bool {
        self.success
            && (self.hostname == crate::get_domain(crate::SITE_BASE_URL)
                || self.hostname == "localhost")
            && self.action == "admin_login"
    }
}

async fn verify_turnstile(secret: &str, token: Option<&str>) -> Result<(), StatusCode> {
    let token = token
        .filter(|token| !token.is_empty())
        .ok_or(StatusCode::FORBIDDEN)?;
    let result = TURNSTILE_CLIENT
        .post("https://challenges.cloudflare.com/turnstile/v0/siteverify")
        .json(&serde_json::json!({ "secret": secret, "response": token }))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(internal_error)?
        .json::<TurnstileResponse>()
        .await
        .map_err(internal_error)?;

    if result.valid_for_login() {
        Ok(())
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

pub async fn login_check() -> StatusCode {
    StatusCode::NO_CONTENT
}

pub async fn get_login(
    Extension(middleware): Extension<MiddlewareData>,
    url: http::Uri,
) -> impl IntoResponse {
    html_template(
        middleware.logged_in,
        LoginTemplate {
            middleware,
            metadata: Metadata::only_title(url, "Login"),
            turnstile_enabled: turnstile_enabled(),
            turnstile_site_key: TURNSTILE_SITE_KEY.clone(),
        },
    )
}

pub async fn post_login(
    session: Session,
    State(state): State<AppState>,
    Json(login): Json<Login>,
) -> Result<HeaderMap, StatusCode> {
    if let Some(secret) = TURNSTILE_SECRET_KEY.as_deref() {
        verify_turnstile(secret, login.turnstile_token.as_deref()).await?;
    }

    let password_hash = sqlx::query!("SELECT value FROM secrets WHERE name = 'password_hash'")
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?
        .value;

    match bcrypt::verify(login.password, &password_hash) {
        Ok(true) => {
            session
                .insert("logged_in", true)
                .await
                .map_err(internal_error)?;
            let mut headers = HeaderMap::new();
            headers.insert("Clear-Site-Data", "\"cache\"".parse().unwrap());
            Ok(headers)
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

pub async fn post_logout(session: Session) -> Result<HeaderMap, StatusCode> {
    session.delete().await.map_err(internal_error)?;
    let mut headers = HeaderMap::new();
    headers.insert("Clear-Site-Data", "\"*\"".parse().unwrap());
    Ok(headers)
}

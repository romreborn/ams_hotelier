mod access;
mod admin;
mod audit;
mod auth;
mod master;
#[cfg(test)]
mod testing;

use std::io::IsTerminal;

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;

const USAGE: &str = "usage:
  ams-server
  ams-server create-admin <username> <full name> <property code> <property name> <timezone> <currency>";

/// Error body format: `code`, `message`, `details` (PRD 05 §3).
#[derive(Debug)]
pub enum ApiError {
    Validation(&'static str),
    InvalidCredentials,
    Unauthorized,
    Forbidden,
    NotFound,
    VersionConflict,
    /// A business rule rejected the change.
    Rule(&'static str),
    /// A database constraint rejected the data; holds the constraint name.
    Duplicate(Option<String>),
    InvalidData(Option<String>),
    Internal,
}

impl ApiError {
    pub fn internal(error: impl std::fmt::Display) -> Self {
        eprintln!("internal error: {error}");
        Self::Internal
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &error {
            let constraint = db.constraint().map(str::to_string);
            match db.code().as_deref() {
                Some("23505") => return Self::Duplicate(constraint),
                // Other constraint violations, and class 22: a value of the wrong type or range.
                Some(code) if code.starts_with("23") || code.starts_with("22") => {
                    return Self::InvalidData(constraint);
                }
                _ => {}
            }
        }
        Self::internal(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let details = match &self {
            Self::Duplicate(constraint) | Self::InvalidData(constraint) => constraint.clone(),
            _ => None,
        };
        let (status, code, message) = match self {
            Self::Validation(message) => (StatusCode::BAD_REQUEST, "validation_error", message),
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                "invalid_credentials",
                "Username atau password salah, atau akun terkunci sementara.",
            ),
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Session tidak valid atau sudah habis.",
            ),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "permission_denied",
                "Anda tidak memiliki izin untuk aksi ini.",
            ),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found", "Data tidak ditemukan."),
            Self::VersionConflict => (
                StatusCode::CONFLICT,
                "version_conflict",
                "Data sudah diubah pengguna lain. Muat ulang lalu coba lagi.",
            ),
            Self::Rule(message) => (StatusCode::CONFLICT, "rule_violation", message),
            Self::Duplicate(_) => (StatusCode::CONFLICT, "duplicate", "Data sudah ada."),
            Self::InvalidData(_) => (
                StatusCode::BAD_REQUEST,
                "validation_error",
                "Data tidak valid.",
            ),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "Terjadi kesalahan di server.",
            ),
        };
        let body = json!({ "code": code, "message": message, "details": details });
        (status, Json(body)).into_response()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let admin = match args.as_slice() {
        [] => None,
        [
            "create-admin",
            username,
            full_name,
            code,
            name,
            timezone,
            currency,
        ] => Some(auth::AdminSetup {
            username: username.to_string(),
            full_name: full_name.to_string(),
            property_code: code.to_string(),
            property_name: name.to_string(),
            timezone: timezone.to_string(),
            currency: currency.to_string(),
        }),
        _ => return Err(USAGE.into()),
    };

    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?;
    let pool = PgPool::connect(&url).await?;
    // Applies pending migrations at startup. The installer must back up first (PRD 05 §9).
    sqlx::migrate!().run(&pool).await?;

    if let Some(setup) = admin {
        auth::create_admin(&pool, setup, read_password()?).await?;
        println!("admin created");
        return Ok(());
    }

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    if !listener.local_addr()?.ip().is_loopback() {
        eprintln!("WARNING: no TLS yet. Passwords and tokens cross the network unencrypted.");
    }
    println!("listening on {addr}");
    axum::serve(listener, app(pool)).await?;
    Ok(())
}

fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/me", get(access::me))
        .route("/api/v1/auth/password", post(auth::change_password))
        .merge(admin::routes())
        .merge(master::routes())
        .layer(cors())
        .with_state(pool)
}

/// Lets the desktop webview call the API. Requests carry no cookies.
fn cors() -> CorsLayer {
    let mut origins = vec![
        HeaderValue::from_static("http://tauri.localhost"),
        HeaderValue::from_static("tauri://localhost"),
    ];
    if cfg!(debug_assertions) {
        // Vite dev server.
        origins.push(HeaderValue::from_static("http://localhost:1420"));
    }
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PATCH])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static(access::PROPERTY_HEADER),
        ])
}

/// Hidden prompt in a terminal; one line from stdin otherwise.
fn read_password() -> Result<String, Box<dyn std::error::Error>> {
    if std::io::stdin().is_terminal() {
        let password = rpassword::prompt_password("Password: ")?;
        if rpassword::prompt_password("Repeat password: ")? != password {
            return Err("passwords do not match".into());
        }
        Ok(password)
    } else {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        Ok(line.trim_end_matches(['\r', '\n']).to_string())
    }
}

async fn health(State(pool): State<PgPool>) -> (StatusCode, Json<Value>) {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "ok" }))),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "database_unavailable" })),
        ),
    }
}

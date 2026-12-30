//! Login, logout, and first-admin bootstrap (PRD 05 §7).

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{ApiError, access::CurrentUser};

// The lock and session durations are written in the SQL below.
const MAX_FAILED_LOGINS: i16 = 5;
const MIN_PASSWORD: usize = 8;
const MAX_PASSWORD: usize = 128;

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
    workstation: Option<String>,
}

#[derive(Serialize)]
pub struct LoginResponse {
    token: String,
    expires_at: String,
    user: UserInfo,
}

#[derive(Serialize)]
pub struct UserInfo {
    id: Uuid,
    username: String,
    full_name: String,
}

pub async fn login(
    State(pool): State<PgPool>,
    body: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, ApiError> {
    let Ok(Json(req)) = body else {
        return Err(ApiError::Validation("Body request tidak valid."));
    };
    let username = req.username.trim().to_lowercase();
    let workstation = req.workstation.as_deref();
    if username.is_empty() || req.password.is_empty() || req.password.len() > MAX_PASSWORD {
        return Err(ApiError::Validation("Username atau password tidak valid."));
    }
    if workstation.is_some_and(|w| w.chars().count() > 100) {
        return Err(ApiError::Validation("Nama workstation terlalu panjang."));
    }

    let mut tx = pool.begin().await?;
    // The row lock serializes attempts per user, so parallel guesses cannot skip the lockout.
    let user: Option<(Uuid, String, String, i16, bool, bool)> = sqlx::query_as(
        "SELECT id, full_name, password_hash, failed_login_count,
                coalesce(locked_until > now(), false), is_active
         FROM users WHERE username = $1 FOR UPDATE",
    )
    .bind(&username)
    .fetch_optional(&mut *tx)
    .await?;

    let stored_hash = user.as_ref().map(|u| u.2.clone());
    let password_ok = verify_password(req.password, stored_hash).await?;

    let Some((id, full_name, _, failed, locked, active)) = user else {
        // The typed username is not stored: people sometimes type a password there.
        audit(&mut tx, "LOGIN_FAILED", None, None, workstation).await?;
        tx.commit().await?;
        return Err(ApiError::InvalidCredentials);
    };

    if locked || !active || !password_ok {
        if active && !locked {
            count_failure(&mut tx, id, failed, workstation).await?;
        }
        audit(&mut tx, "LOGIN_FAILED", Some(id), None, workstation).await?;
        tx.commit().await?;
        return Err(ApiError::InvalidCredentials);
    }

    sqlx::query("UPDATE users SET failed_login_count = 0, locked_until = NULL WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let token = new_token()?;
    let (expires_at,): (String,) = sqlx::query_as(
        "INSERT INTO sessions (user_id, token_hash, workstation, expires_at)
         VALUES ($1, $2, $3, now() + interval '12 hours')
         RETURNING to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')",
    )
    .bind(id)
    .bind(token_hash(&token))
    .bind(workstation)
    .fetch_one(&mut *tx)
    .await?;
    audit(&mut tx, "LOGIN", Some(id), Some(id), workstation).await?;
    tx.commit().await?;

    Ok(Json(LoginResponse {
        token,
        expires_at,
        user: UserInfo {
            id,
            username,
            full_name,
        },
    }))
}

/// Counts a wrong password, and locks the account at the limit.
/// The caller must hold the row lock on the user.
async fn count_failure(
    conn: &mut PgConnection,
    id: Uuid,
    failed: i16,
    workstation: Option<&str>,
) -> Result<(), sqlx::Error> {
    let lock_now = failed + 1 >= MAX_FAILED_LOGINS;
    sqlx::query(
        "UPDATE users SET
            failed_login_count = CASE WHEN $2 THEN 0 ELSE failed_login_count + 1 END,
            locked_until = CASE WHEN $2 THEN now() + interval '15 minutes'
                                ELSE locked_until END
         WHERE id = $1",
    )
    .bind(id)
    .bind(lock_now)
    .execute(&mut *conn)
    .await?;
    if lock_now {
        audit(conn, "ACCOUNT_LOCKED", Some(id), None, workstation).await?;
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PasswordChange {
    current_password: String,
    new_password: String,
}

/// Changes the caller's own password and ends their other sessions.
/// Wrong guesses count toward the lockout, so an unattended session cannot be used to guess.
pub async fn change_password(
    user: CurrentUser,
    State(pool): State<PgPool>,
    body: Result<Json<PasswordChange>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Ok(Json(req)) = body else {
        return Err(ApiError::Validation("Body request tidak valid."));
    };
    if req.current_password.len() > MAX_PASSWORD {
        return Err(ApiError::Validation("Password saat ini salah."));
    }
    if req.current_password == req.new_password {
        return Err(ApiError::Validation(
            "Password baru harus berbeda dari password saat ini.",
        ));
    }
    let new_hash = hash_password(req.new_password).await?;
    let workstation = user.workstation.as_deref();

    let mut tx = pool.begin().await?;
    let (stored, failed, locked): (String, i16, bool) = sqlx::query_as(
        "SELECT password_hash, failed_login_count, coalesce(locked_until > now(), false)
         FROM users WHERE id = $1 FOR UPDATE",
    )
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;
    if locked {
        return Err(ApiError::Rule(
            "Akun terkunci sementara karena terlalu banyak percobaan. Coba lagi nanti.",
        ));
    }
    if !verify_password(req.current_password, Some(stored)).await? {
        count_failure(&mut tx, user.id, failed, workstation).await?;
        audit(
            &mut tx,
            "PASSWORD_CHANGE_FAILED",
            Some(user.id),
            Some(user.id),
            workstation,
        )
        .await?;
        tx.commit().await?;
        return Err(ApiError::Validation("Password saat ini salah."));
    }
    sqlx::query(
        "UPDATE users SET password_hash = $2, failed_login_count = 0,
                version = version + 1, updated_at = now()
         WHERE id = $1",
    )
    .bind(user.id)
    .bind(new_hash)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE sessions SET revoked_at = now()
         WHERE user_id = $1 AND id <> $2 AND revoked_at IS NULL",
    )
    .bind(user.id)
    .bind(user.session_id)
    .execute(&mut *tx)
    .await?;
    audit(
        &mut tx,
        "PASSWORD_CHANGED",
        Some(user.id),
        Some(user.id),
        workstation,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn logout(
    State(pool): State<PgPool>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = bearer_token(&headers).ok_or(ApiError::Unauthorized)?;

    let mut tx = pool.begin().await?;
    let (user_id, workstation): (Uuid, Option<String>) = sqlx::query_as(
        "UPDATE sessions SET revoked_at = now()
         WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > now()
         RETURNING user_id, workstation",
    )
    .bind(token_hash(token))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::Unauthorized)?;
    audit(
        &mut tx,
        "LOGOUT",
        Some(user_id),
        Some(user_id),
        workstation.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

pub struct AdminSetup {
    pub username: String,
    pub full_name: String,
    pub property_code: String,
    pub property_name: String,
    pub timezone: String,
    pub currency: String,
}

/// Creates the first user, with an ADMIN role on the given property.
/// Fails when any user already exists.
pub async fn create_admin(
    pool: &PgPool,
    setup: AdminSetup,
    password: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let username = setup.username.trim().to_lowercase();
    if username.is_empty() {
        return Err("username is empty".into());
    }
    let password_hash = hash_password(password)
        .await
        .map_err(|_| format!("password must be {MIN_PASSWORD} to {MAX_PASSWORD} characters"))?;

    let mut tx = pool.begin().await?;
    sqlx::query("LOCK TABLE users IN EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    let (has_user,): (bool,) = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM users)")
        .fetch_one(&mut *tx)
        .await?;
    if has_user {
        return Err("a user already exists; create-admin only creates the first one".into());
    }
    let (known_timezone,): (bool,) =
        sqlx::query_as("SELECT EXISTS (SELECT 1 FROM pg_timezone_names WHERE name = $1)")
            .bind(&setup.timezone)
            .fetch_one(&mut *tx)
            .await?;
    if !known_timezone {
        return Err(format!("unknown timezone: {}", setup.timezone).into());
    }

    sqlx::query(
        "INSERT INTO properties (code, name, timezone, currency) VALUES ($1, $2, $3, $4)
         ON CONFLICT (code) DO NOTHING",
    )
    .bind(&setup.property_code)
    .bind(&setup.property_name)
    .bind(&setup.timezone)
    .bind(&setup.currency)
    .execute(&mut *tx)
    .await?;
    let (property_id,): (Uuid,) = sqlx::query_as("SELECT id FROM properties WHERE code = $1")
        .bind(&setup.property_code)
        .fetch_one(&mut *tx)
        .await?;
    let (role_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO roles (property_id, code, name) VALUES ($1, 'ADMIN', 'System Administrator')
         ON CONFLICT (property_id, code) DO UPDATE SET name = roles.name
         RETURNING id",
    )
    .bind(property_id)
    .fetch_one(&mut *tx)
    .await?;
    // No business transaction permissions for the administrator (PRD 02 §4).
    sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_code)
         SELECT $1, code FROM permissions
         WHERE module IN ('admin', 'audit') OR code IN ('room.view', 'room.master.manage')
         ON CONFLICT DO NOTHING",
    )
    .bind(role_id)
    .execute(&mut *tx)
    .await?;
    let (user_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO users (username, full_name, password_hash) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&username)
    .bind(&setup.full_name)
    .bind(&password_hash)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(role_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO audit_logs (property_id, module, action, entity_type, entity_id)
         VALUES ($1, 'ADMIN', 'BOOTSTRAP_ADMIN', 'user', $2)",
    )
    .bind(property_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Hashes even for an unknown user, so response time does not reveal which usernames exist.
async fn verify_password(password: String, stored_hash: Option<String>) -> Result<bool, ApiError> {
    tokio::task::spawn_blocking(move || match stored_hash {
        Some(hash) => PasswordHash::new(&hash).is_ok_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        }),
        None => {
            let _ = Argon2::default().hash_password(password.as_bytes());
            false
        }
    })
    .await
    .map_err(ApiError::internal)
}

fn new_token() -> Result<String, ApiError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(ApiError::internal)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

async fn audit(
    conn: &mut PgConnection,
    action: &str,
    target: Option<Uuid>,
    actor: Option<Uuid>,
    workstation: Option<&str>,
) -> Result<(), sqlx::Error> {
    crate::audit::record(
        conn,
        crate::audit::Entry {
            module: "AUTH",
            action,
            entity_type: "user",
            entity_id: target,
            actor,
            workstation,
            ..Default::default()
        },
    )
    .await
}

/// Argon2id hash of a new password, after the length check.
pub async fn hash_password(password: String) -> Result<String, ApiError> {
    if password.len() < MIN_PASSWORD || password.len() > MAX_PASSWORD {
        return Err(ApiError::Validation(
            "Password harus 8 sampai 128 karakter.",
        ));
    }
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> AdminSetup {
        AdminSetup {
            username: "Admin".into(),
            full_name: "Admin".into(),
            property_code: "T1".into(),
            property_name: "Test".into(),
            timezone: "Asia/Jakarta".into(),
            currency: "IDR".into(),
        }
    }

    async fn try_login(
        pool: &PgPool,
        username: &str,
        password: &str,
    ) -> Result<LoginResponse, ApiError> {
        let req = LoginRequest {
            username: username.into(),
            password: password.into(),
            workstation: Some("FD-01".into()),
        };
        login(State(pool.clone()), Ok(Json(req))).await.map(|j| j.0)
    }

    async fn try_logout(pool: &PgPool, token: &str) -> Result<StatusCode, ApiError> {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, format!("Bearer {token}").parse().unwrap());
        logout(State(pool.clone()), headers).await
    }

    async fn count(pool: &PgPool, sql: &'static str) -> i64 {
        let (n,): (i64,) = sqlx::query_as(sql).fetch_one(pool).await.unwrap();
        n
    }

    #[sqlx::test]
    async fn login_lockout_and_logout(pool: PgPool) {
        create_admin(&pool, setup(), "rahasia-123".into())
            .await
            .unwrap();
        assert!(
            create_admin(&pool, setup(), "rahasia-123".into())
                .await
                .is_err()
        );
        assert_eq!(
            count(&pool, "SELECT count(*) FROM role_permissions").await,
            5
        );
        assert!(try_login(&pool, "nobody", "rahasia-123").await.is_err());

        // Four failures do not lock, and success resets the counter.
        for _ in 0..4 {
            assert!(try_login(&pool, "admin", "salah").await.is_err());
        }
        assert!(try_login(&pool, " ADMIN ", "rahasia-123").await.is_ok());

        // Five failures lock the account, even against the right password.
        for _ in 0..5 {
            assert!(try_login(&pool, "admin", "salah").await.is_err());
        }
        assert!(try_login(&pool, "admin", "rahasia-123").await.is_err());
        assert_eq!(
            count(
                &pool,
                "SELECT count(*) FROM audit_logs WHERE action = 'ACCOUNT_LOCKED'"
            )
            .await,
            1
        );

        sqlx::query("UPDATE users SET locked_until = now() - interval '1 second'")
            .execute(&pool)
            .await
            .unwrap();
        let session = try_login(&pool, "admin", "rahasia-123").await.unwrap();
        assert_eq!(
            count(
                &pool,
                "SELECT count(*) FROM sessions WHERE expires_at - created_at = interval '12 hours'"
            )
            .await,
            2
        );

        assert!(try_logout(&pool, "bukan-token").await.is_err());
        assert!(try_logout(&pool, &session.token).await.is_ok());
        assert!(try_logout(&pool, &session.token).await.is_err());

        let old = try_login(&pool, "admin", "rahasia-123").await.unwrap();
        sqlx::query(
            "UPDATE sessions SET created_at = now() - interval '13 hours',
                                 expires_at = now() - interval '1 hour'",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(try_logout(&pool, &old.token).await.is_err());
    }

    #[sqlx::test]
    async fn change_own_password(pool: PgPool) {
        use crate::testing::Client;
        use serde_json::json;

        let here = Client::admin(&pool).await;
        let elsewhere = here.login_as("admin", "rahasia-123").await;
        let change = |current: &'static str, new: &'static str| {
            here.post(
                "/api/v1/auth/password",
                json!({"current_password": current, "new_password": new}),
            )
        };

        assert_eq!(
            change("rahasia-123", "pendek").await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            change("rahasia-123", "rahasia-123").await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(elsewhere.get("/api/v1/auth/me").await.0, StatusCode::OK);

        let (status, _) = change("rahasia-123", "baru-rahasia").await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        // This session stays, the other one ends.
        assert_eq!(here.get("/api/v1/auth/me").await.0, StatusCode::OK);
        assert_eq!(
            elsewhere.get("/api/v1/auth/me").await.0,
            StatusCode::UNAUTHORIZED
        );
        assert!(try_login(&pool, "admin", "rahasia-123").await.is_err());
        assert!(try_login(&pool, "admin", "baru-rahasia").await.is_ok());

        // Guessing the current password locks the account.
        for _ in 0..5 {
            assert_eq!(
                change("tebakan-123", "lain-rahasia").await.0,
                StatusCode::BAD_REQUEST
            );
        }
        assert_eq!(
            change("baru-rahasia", "lain-rahasia").await.0,
            StatusCode::CONFLICT
        );
        assert!(try_login(&pool, "admin", "baru-rahasia").await.is_err());
    }
}

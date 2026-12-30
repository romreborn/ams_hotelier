//! Session and permission checks (PRD 05 §7). Handlers take `CurrentUser` or `Access`
//! as an argument, so a request without a valid session never reaches the handler body.

use axum::{
    Json,
    extract::{FromRequestParts, State},
    http::request::Parts,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    ApiError,
    auth::{bearer_token, token_hash},
};

/// Header that selects the property for a request.
pub const PROPERTY_HEADER: &str = "x-property-id";

/// A request with a valid session of an active user.
pub struct CurrentUser {
    pub id: Uuid,
    pub session_id: Uuid,
    pub workstation: Option<String>,
}

impl FromRequestParts<PgPool> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, ApiError> {
        let token = bearer_token(&parts.headers).ok_or(ApiError::Unauthorized)?;
        let (id, session_id, workstation): (Uuid, Uuid, Option<String>) = sqlx::query_as(
            "SELECT u.id, s.id, s.workstation FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > now()
               AND u.is_active",
        )
        .bind(token_hash(token))
        .fetch_optional(pool)
        .await?
        .ok_or(ApiError::Unauthorized)?;
        Ok(Self {
            id,
            session_id,
            workstation,
        })
    }
}

/// A signed-in user's permissions on the property named by the request.
/// Every query of the handler must filter by `property_id`.
pub struct Access {
    pub property_id: Uuid,
    pub user_id: Uuid,
    pub workstation: Option<String>,
    permissions: Vec<String>,
}

impl Access {
    pub fn require(&self, permission: &str) -> Result<(), ApiError> {
        if self.permissions.iter().any(|p| p == permission) {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        }
    }
}

impl FromRequestParts<PgPool> for Access {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, ApiError> {
        let user = CurrentUser::from_request_parts(parts, pool).await?;
        let property_id = parts
            .headers
            .get(PROPERTY_HEADER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| Uuid::parse_str(v).ok())
            .ok_or(ApiError::Validation("Header X-Property-Id wajib diisi."))?;
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT DISTINCT rp.permission_code
             FROM user_roles ur
             JOIN roles r ON r.id = ur.role_id
             JOIN role_permissions rp ON rp.role_id = r.id
             WHERE ur.user_id = $1 AND r.property_id = $2 AND r.is_active",
        )
        .bind(user.id)
        .bind(property_id)
        .fetch_all(pool)
        .await?;
        Ok(Self {
            property_id,
            user_id: user.id,
            workstation: user.workstation,
            permissions: rows.into_iter().map(|r| r.0).collect(),
        })
    }
}

/// The signed-in user, with the properties and permissions they can use.
pub async fn me(user: CurrentUser, State(pool): State<PgPool>) -> Result<Json<Value>, ApiError> {
    let (username, full_name): (String, String) =
        sqlx::query_as("SELECT username, full_name FROM users WHERE id = $1")
            .bind(user.id)
            .fetch_one(&pool)
            .await?;
    let properties: Vec<(Uuid, String, String, Vec<String>)> = sqlx::query_as(
        "SELECT p.id, p.code, p.name,
                array_agg(DISTINCT rp.permission_code::text ORDER BY rp.permission_code::text)
         FROM user_roles ur
         JOIN roles r ON r.id = ur.role_id AND r.is_active
         JOIN properties p ON p.id = r.property_id
         JOIN role_permissions rp ON rp.role_id = r.id
         WHERE ur.user_id = $1
         GROUP BY p.id
         ORDER BY p.code",
    )
    .bind(user.id)
    .fetch_all(&pool)
    .await?;
    let properties: Vec<Value> = properties
        .into_iter()
        .map(|(id, code, name, permissions)| {
            json!({ "id": id, "code": code, "name": name, "permissions": permissions })
        })
        .collect();
    Ok(Json(json!({
        "user": { "id": user.id, "username": username, "full_name": full_name },
        "properties": properties,
    })))
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    use super::*;
    use crate::{app, auth::AdminSetup, auth::create_admin};

    async fn call(
        pool: &PgPool,
        uri: &str,
        token: Option<&str>,
        property: Option<&str>,
    ) -> (StatusCode, Value) {
        let mut request = Request::get(uri);
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        if let Some(property) = property {
            request = request.header(PROPERTY_HEADER, property);
        }
        let response = app(pool.clone())
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    async fn run(pool: &PgPool, sql: &'static str) {
        sqlx::query(sql).execute(pool).await.unwrap();
    }

    #[sqlx::test]
    async fn session_and_permission_checks(pool: PgPool) {
        let setup = AdminSetup {
            username: "admin".into(),
            full_name: "Admin".into(),
            property_code: "T1".into(),
            property_name: "Test".into(),
            timezone: "Asia/Jakarta".into(),
            currency: "IDR".into(),
        };
        create_admin(&pool, setup, "rahasia-123".into())
            .await
            .unwrap();

        let request = Request::post("/api/v1/auth/login")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"username":"admin","password":"rahasia-123"}"#,
            ))
            .unwrap();
        let response = app(pool.clone()).oneshot(request).await.unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let login: Value = serde_json::from_slice(&body).unwrap();
        let token = login["token"].as_str().unwrap();

        let (status, me) = call(&pool, "/api/v1/auth/me", Some(token), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            me["properties"][0]["permissions"].as_array().unwrap().len(),
            5
        );
        let property = me["properties"][0]["id"].as_str().unwrap();
        let get = |token, property| call(&pool, "/api/v1/property", token, property);

        let (status, body) = get(Some(token), Some(property)).await;
        assert_eq!((status, &body["code"]), (StatusCode::OK, &json!("T1")));

        assert_eq!(get(None, Some(property)).await.0, StatusCode::UNAUTHORIZED);
        assert_eq!(
            get(Some("palsu"), Some(property)).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(get(Some(token), None).await.0, StatusCode::BAD_REQUEST);
        // A property where the user has no role.
        let other = "00000000-0000-0000-0000-000000000000";
        let (status, body) = get(Some(token), Some(other)).await;
        assert_eq!(
            (status, &body["code"]),
            (StatusCode::FORBIDDEN, &json!("permission_denied"))
        );

        run(
            &pool,
            "DELETE FROM role_permissions WHERE permission_code = 'room.view'",
        )
        .await;
        assert_eq!(
            get(Some(token), Some(property)).await.0,
            StatusCode::FORBIDDEN
        );
        run(
            &pool,
            "INSERT INTO role_permissions SELECT id, 'room.view' FROM roles",
        )
        .await;
        run(&pool, "UPDATE roles SET is_active = false").await;
        assert_eq!(
            get(Some(token), Some(property)).await.0,
            StatusCode::FORBIDDEN
        );
        run(&pool, "UPDATE roles SET is_active = true").await;
        assert_eq!(get(Some(token), Some(property)).await.0, StatusCode::OK);

        // Deactivating a user ends their open sessions at once.
        run(&pool, "UPDATE users SET is_active = false").await;
        assert_eq!(
            get(Some(token), Some(property)).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
}

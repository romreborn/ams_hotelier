//! User and role management (PRD 01 §4).

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection, rejection::PathRejection},
    http::StatusCode,
    routing::{get, patch},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{ApiError, access::Access, audit, auth};

const USERS: &str = "admin.user.manage";
const ROLES: &str = "admin.role.manage";

pub fn routes() -> Router<PgPool> {
    Router::new()
        .route("/api/v1/permissions", get(list_permissions))
        .route("/api/v1/roles", get(list_roles).post(create_role))
        .route("/api/v1/roles/{id}", patch(update_role))
        .route("/api/v1/users", get(list_users).post(create_user))
        .route("/api/v1/users/{id}", patch(update_user))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewRole {
    code: String,
    name: String,
    permissions: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleChange {
    version: i64,
    name: Option<String>,
    is_active: Option<bool>,
    permissions: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewUser {
    username: String,
    full_name: String,
    password: String,
    role_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UserChange {
    version: i64,
    full_name: Option<String>,
    is_active: Option<bool>,
    password: Option<String>,
    role_ids: Option<Vec<Uuid>>,
}

fn body<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    body.map(|Json(b)| b)
        .map_err(|_| ApiError::Validation("Body request tidak valid."))
}

fn path_id(id: Result<Path<Uuid>, PathRejection>) -> Result<Uuid, ApiError> {
    id.map(|Path(id)| id).map_err(|_| ApiError::NotFound)
}

fn text(value: &str, max: usize) -> Result<&str, ApiError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max {
        return Err(ApiError::Validation(
            "Field teks kosong atau terlalu panjang.",
        ));
    }
    Ok(value)
}

async fn list_permissions(
    access: Access,
    State(pool): State<PgPool>,
) -> Result<Json<Value>, ApiError> {
    access.require(ROLES)?;
    let (rows,): (Value,) = sqlx::query_as(
        "SELECT coalesce(jsonb_agg(to_jsonb(p) ORDER BY p.code), '[]') FROM permissions p",
    )
    .fetch_one(&pool)
    .await?;
    Ok(Json(rows))
}

async fn list_roles(access: Access, State(pool): State<PgPool>) -> Result<Json<Value>, ApiError> {
    // User managers need the list to assign roles.
    access.require(ROLES).or_else(|_| access.require(USERS))?;
    let (rows,): (Value,) = sqlx::query_as(
        "SELECT coalesce(jsonb_agg(to_jsonb(r) || jsonb_build_object('permissions',
                    ARRAY(SELECT permission_code FROM role_permissions
                          WHERE role_id = r.id ORDER BY 1)) ORDER BY r.code), '[]')
         FROM roles r WHERE r.property_id = $1",
    )
    .bind(access.property_id)
    .fetch_one(&pool)
    .await?;
    Ok(Json(rows))
}

/// The role as shown in responses and audit rows. Locks it against concurrent changes.
async fn role_snapshot(
    conn: &mut PgConnection,
    property_id: Uuid,
    id: Uuid,
) -> Result<Value, ApiError> {
    let (role,): (Value,) = sqlx::query_as(
        "SELECT to_jsonb(r) || jsonb_build_object('permissions',
                    ARRAY(SELECT permission_code FROM role_permissions
                          WHERE role_id = r.id ORDER BY 1))
         FROM roles r WHERE r.id = $1 AND r.property_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(property_id)
    .fetch_optional(conn)
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(role)
}

async fn set_permissions(
    conn: &mut PgConnection,
    role_id: Uuid,
    permissions: &[String],
) -> Result<(), ApiError> {
    sqlx::query("DELETE FROM role_permissions WHERE role_id = $1")
        .bind(role_id)
        .execute(&mut *conn)
        .await?;
    // An unknown code fails on the foreign key.
    sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_code)
         SELECT $1, code FROM unnest($2::text[]) AS code
         ON CONFLICT DO NOTHING",
    )
    .bind(role_id)
    .bind(permissions)
    .execute(conn)
    .await?;
    Ok(())
}

async fn create_role(
    access: Access,
    State(pool): State<PgPool>,
    request: Result<Json<NewRole>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    access.require(ROLES)?;
    let request = body(request)?;
    let code = text(&request.code, 40)?.to_uppercase();
    let name = text(&request.name, 100)?;

    let mut tx = pool.begin().await?;
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO roles (property_id, code, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(access.property_id)
    .bind(&code)
    .bind(name)
    .fetch_one(&mut *tx)
    .await?;
    set_permissions(&mut tx, id, &request.permissions).await?;
    let role = role_snapshot(&mut tx, access.property_id, id).await?;
    record(&mut tx, &access, "role", id, "CREATE", None, &role).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(role)))
}

async fn update_role(
    access: Access,
    State(pool): State<PgPool>,
    id: Result<Path<Uuid>, PathRejection>,
    request: Result<Json<RoleChange>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    access.require(ROLES)?;
    let id = path_id(id)?;
    let request = body(request)?;
    let name = request.name.as_deref().map(|n| text(n, 100)).transpose()?;

    let mut tx = pool.begin().await?;
    let before = role_snapshot(&mut tx, access.property_id, id).await?;
    if before["version"].as_i64() != Some(request.version) {
        return Err(ApiError::VersionConflict);
    }
    let (holds_role,): (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM user_roles WHERE role_id = $1 AND user_id = $2)",
    )
    .bind(id)
    .bind(access.user_id)
    .fetch_one(&mut *tx)
    .await?;
    if holds_role {
        return Err(ApiError::Rule(
            "Role yang Anda pakai sendiri tidak dapat diubah oleh Anda.",
        ));
    }
    sqlx::query(
        "UPDATE roles SET name = coalesce($2, name), is_active = coalesce($3, is_active),
                version = version + 1, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(request.is_active)
    .execute(&mut *tx)
    .await?;
    if let Some(permissions) = &request.permissions {
        set_permissions(&mut tx, id, permissions).await?;
    }
    let after = role_snapshot(&mut tx, access.property_id, id).await?;
    record(
        &mut tx,
        &access,
        "role",
        id,
        "UPDATE",
        Some(&before),
        &after,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Users of this property, plus users that have no role anywhere.
const VISIBLE_USER: &str = "(EXISTS (SELECT 1 FROM user_roles ur JOIN roles r ON r.id = ur.role_id
                  WHERE ur.user_id = u.id AND r.property_id = $1)
     OR NOT EXISTS (SELECT 1 FROM user_roles ur WHERE ur.user_id = u.id))";

/// Never includes the password hash.
const USER_JSON: &str = "jsonb_build_object(
    'id', u.id, 'username', u.username, 'full_name', u.full_name, 'is_active', u.is_active,
    'version', u.version,
    'role_ids', ARRAY(SELECT ur.role_id FROM user_roles ur JOIN roles r ON r.id = ur.role_id
                      WHERE ur.user_id = u.id AND r.property_id = $1 ORDER BY 1))";

async fn list_users(access: Access, State(pool): State<PgPool>) -> Result<Json<Value>, ApiError> {
    access.require(USERS)?;
    let (rows,): (Value,) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT coalesce(jsonb_agg({USER_JSON} ORDER BY u.username), '[]')
         FROM users u WHERE {VISIBLE_USER}"
    )))
    .bind(access.property_id)
    .fetch_one(&pool)
    .await?;
    Ok(Json(rows))
}

async fn user_snapshot(
    conn: &mut PgConnection,
    property_id: Uuid,
    id: Uuid,
) -> Result<Value, ApiError> {
    let (user,): (Value,) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_JSON} FROM users u WHERE u.id = $2 AND {VISIBLE_USER} FOR UPDATE"
    )))
    .bind(property_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(user)
}

/// Roles with admin rights may only be handed out, or their holders changed,
/// by someone who manages roles. Otherwise a user manager could take over an admin.
async fn guard_admin_roles(
    conn: &mut PgConnection,
    access: &Access,
    role_ids: &[Uuid],
) -> Result<(), ApiError> {
    let (grants_role_management,): (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM role_permissions
                        WHERE role_id = ANY($1) AND permission_code LIKE 'admin.%')",
    )
    .bind(role_ids)
    .fetch_one(conn)
    .await?;
    if grants_role_management {
        access.require(ROLES)?;
    }
    Ok(())
}

/// Replaces the user's roles on this property only.
async fn set_roles(
    conn: &mut PgConnection,
    access: &Access,
    user_id: Uuid,
    role_ids: &[Uuid],
) -> Result<(), ApiError> {
    guard_admin_roles(conn, access, role_ids).await?;
    let (all_local,): (bool,) = sqlx::query_as(
        "SELECT NOT EXISTS (SELECT 1 FROM unnest($1::uuid[]) AS wanted(id)
            WHERE wanted.id NOT IN (SELECT id FROM roles WHERE property_id = $2))",
    )
    .bind(role_ids)
    .bind(access.property_id)
    .fetch_one(&mut *conn)
    .await?;
    if !all_local {
        return Err(ApiError::Validation("Role tidak ditemukan."));
    }
    sqlx::query(
        "DELETE FROM user_roles WHERE user_id = $1
           AND role_id IN (SELECT id FROM roles WHERE property_id = $2)",
    )
    .bind(user_id)
    .bind(access.property_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id)
         SELECT $1, id FROM unnest($2::uuid[]) AS id ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(role_ids)
    .execute(conn)
    .await?;
    Ok(())
}

async fn create_user(
    access: Access,
    State(pool): State<PgPool>,
    request: Result<Json<NewUser>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    access.require(USERS)?;
    let request = body(request)?;
    let username = text(&request.username, 50)?.to_lowercase();
    let full_name = text(&request.full_name, 150)?;
    if request.role_ids.is_empty() {
        return Err(ApiError::Validation(
            "User baru membutuhkan minimal satu role.",
        ));
    }
    let password_hash = auth::hash_password(request.password).await?;

    let mut tx = pool.begin().await?;
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO users (username, full_name, password_hash) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&username)
    .bind(full_name)
    .bind(&password_hash)
    .fetch_one(&mut *tx)
    .await?;
    set_roles(&mut tx, &access, id, &request.role_ids).await?;
    let user = user_snapshot(&mut tx, access.property_id, id).await?;
    record(&mut tx, &access, "user", id, "CREATE", None, &user).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn update_user(
    access: Access,
    State(pool): State<PgPool>,
    id: Result<Path<Uuid>, PathRejection>,
    request: Result<Json<UserChange>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    access.require(USERS)?;
    let id = path_id(id)?;
    let request = body(request)?;
    if id == access.user_id {
        return Err(ApiError::Rule(
            "Akun sendiri tidak dapat diubah lewat menu ini.",
        ));
    }
    let full_name = request
        .full_name
        .as_deref()
        .map(|n| text(n, 150))
        .transpose()?;
    let password_hash = match request.password {
        Some(password) => Some(auth::hash_password(password).await?),
        None => None,
    };

    let mut tx = pool.begin().await?;
    let before = user_snapshot(&mut tx, access.property_id, id).await?;
    if before["version"].as_i64() != Some(request.version) {
        return Err(ApiError::VersionConflict);
    }
    // Name, password, and active flag are shared by all properties.
    let (elsewhere, current_roles): (bool, Vec<Uuid>) = sqlx::query_as(
        "SELECT coalesce(bool_or(r.property_id <> $2), false), coalesce(array_agg(r.id), '{}')
         FROM user_roles ur JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = $1",
    )
    .bind(id)
    .bind(access.property_id)
    .fetch_one(&mut *tx)
    .await?;
    let changes_account =
        full_name.is_some() || request.is_active.is_some() || password_hash.is_some();
    if elsewhere && changes_account {
        return Err(ApiError::Forbidden);
    }
    guard_admin_roles(&mut tx, &access, &current_roles).await?;

    sqlx::query(
        "UPDATE users SET full_name = coalesce($2, full_name),
                is_active = coalesce($3, is_active),
                password_hash = coalesce($4, password_hash),
                failed_login_count = CASE WHEN $4 IS NULL THEN failed_login_count ELSE 0 END,
                locked_until = CASE WHEN $4 IS NULL THEN locked_until END,
                version = version + 1, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(full_name)
    .bind(request.is_active)
    .bind(&password_hash)
    .execute(&mut *tx)
    .await?;
    // A new password or a disabled account ends every open session.
    if password_hash.is_some() || request.is_active == Some(false) {
        sqlx::query(
            "UPDATE sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    if let Some(role_ids) = &request.role_ids {
        set_roles(&mut tx, &access, id, role_ids).await?;
    }
    let after = user_snapshot(&mut tx, access.property_id, id).await?;
    let mut audited = after.clone();
    audited["password_reset"] = json!(password_hash.is_some());
    record(
        &mut tx,
        &access,
        "user",
        id,
        "UPDATE",
        Some(&before),
        &audited,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(after))
}

async fn record(
    conn: &mut PgConnection,
    access: &Access,
    entity_type: &str,
    entity_id: Uuid,
    action: &str,
    before: Option<&Value>,
    after: &Value,
) -> Result<(), sqlx::Error> {
    audit::record(
        conn,
        audit::Entry {
            property_id: Some(access.property_id),
            module: "ADMIN",
            action,
            entity_type,
            entity_id: Some(entity_id),
            actor: Some(access.user_id),
            workstation: access.workstation.as_deref(),
            before,
            after: Some(after),
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Client;

    #[sqlx::test]
    async fn users_and_roles(pool: PgPool) {
        let admin = Client::admin(&pool).await;

        let (status, role) = admin
            .post(
                "/api/v1/roles",
                json!({"code":"receptionist","name":"Receptionist","permissions":["room.view"]}),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{role}");
        let (status, _) = admin
            .post(
                "/api/v1/roles",
                json!({"code":"X","name":"X","permissions":["nope"]}),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let new_user = json!({"username":"Rina","full_name":"Rina","password":"rahasia-123",
                              "role_ids":[role["id"]]});
        let (status, user) = admin.post("/api/v1/users", new_user).await;
        assert_eq!(status, StatusCode::CREATED, "{user}");
        assert!(user.get("password_hash").is_none());

        let rina = admin.login_as("rina", "rahasia-123").await;
        assert_eq!(rina.get("/api/v1/rooms").await.0, StatusCode::OK);
        assert_eq!(rina.get("/api/v1/users").await.0, StatusCode::FORBIDDEN);
        assert_eq!(
            rina.post("/api/v1/buildings", json!({"code":"G","name":"G"}))
                .await
                .0,
            StatusCode::FORBIDDEN
        );

        // Admins cannot edit their own account or the role they hold.
        let (_, me) = admin.get("/api/v1/auth/me").await;
        let own = format!("/api/v1/users/{}", me["user"]["id"].as_str().unwrap());
        let (status, _) = admin
            .patch(&own, json!({"version":1,"is_active":false}))
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (_, roles) = admin.get("/api/v1/roles").await;
        let admin_role = roles
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["code"] == "ADMIN")
            .unwrap()["id"]
            .clone();

        // A user manager without role management cannot reach admin accounts.
        let (_, clerk_role) = admin
            .post(
                "/api/v1/roles",
                json!({"code":"HR","name":"HR","permissions":["admin.user.manage"]}),
            )
            .await;
        let clerk = json!({"username":"hr","full_name":"HR","password":"rahasia-123",
                           "role_ids":[clerk_role["id"]]});
        assert_eq!(
            admin.post("/api/v1/users", clerk).await.0,
            StatusCode::CREATED
        );
        let hr = admin.login_as("hr", "rahasia-123").await;
        let takeover = json!({"version":1,"password":"dibajak-123"});
        assert_eq!(hr.patch(&own, takeover).await.0, StatusCode::FORBIDDEN);
        let sneaky = json!({"username":"x","full_name":"X","password":"rahasia-123",
                            "role_ids":[admin_role]});
        assert_eq!(
            hr.post("/api/v1/users", sneaky).await.0,
            StatusCode::FORBIDDEN
        );

        // A password reset ends the open session.
        let uri = format!("/api/v1/users/{}", user["id"].as_str().unwrap());
        let (status, _) = admin
            .patch(&uri, json!({"version":1,"password":"baru-rahasia"}))
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(rina.get("/api/v1/rooms").await.0, StatusCode::UNAUTHORIZED);
        admin.login_as("rina", "baru-rahasia").await;

        let (leaks,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM audit_logs
             WHERE after_data::text LIKE '%rahasia%' OR after_data::text LIKE '%argon2%'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(leaks, 0);
    }
}

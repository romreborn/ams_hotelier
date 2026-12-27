//! Master data (PRD 01 RM-01 to RM-05). One set of handlers serves every table;
//! a `Resource` lists what a client may write. Columns that are not listed, such as
//! the room status dimensions, cannot be set here.

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection, rejection::PathRejection},
    http::StatusCode,
    routing::get,
};
use serde_json::{Map, Value};
use sqlx::{AssertSqlSafe, PgConnection, PgPool};
use uuid::Uuid;

use crate::{ApiError, access::Access, audit};

const READ: &str = "room.view";
const WRITE: &str = "room.master.manage";

struct Resource {
    table: &'static str,
    /// Column that limits a row to the caller's property.
    scope: &'static str,
    columns: &'static [&'static str],
    /// Text columns that may not be blank.
    required_text: &'static [&'static str],
    order_by: &'static str,
}

const PROPERTY: Resource = Resource {
    table: "properties",
    scope: "id",
    columns: &[
        "code",
        "name",
        "address",
        "timezone",
        "currency",
        "check_in_time",
        "check_out_time",
        "tentative_hold_hours",
        "no_show_time",
        "inspection_required",
        "stayover_daily",
        "block_unpaid_checkout",
    ],
    required_text: &["code", "name", "timezone"],
    order_by: "t.code",
};

const BUILDINGS: Resource = Resource {
    table: "buildings",
    scope: "property_id",
    columns: &["code", "name", "description", "is_active"],
    required_text: &["code", "name"],
    order_by: "t.code",
};

const FLOORS: Resource = Resource {
    table: "floors",
    scope: "property_id",
    columns: &["building_id", "name", "display_order", "is_active"],
    required_text: &["name"],
    order_by: "t.display_order, t.name",
};

const ROOM_TYPES: Resource = Resource {
    table: "room_types",
    scope: "property_id",
    columns: &[
        "code",
        "name",
        "description",
        "short_description",
        "max_adults",
        "max_children",
        "max_occupancy",
        "room_size_sqm",
        "bed_configuration",
        "smoking_policy",
        "default_view",
        "default_check_in_time",
        "default_check_out_time",
        "is_sellable",
        "is_active",
        "display_order",
    ],
    required_text: &["code", "name"],
    order_by: "t.display_order, t.code",
};

const ROOMS: Resource = Resource {
    table: "rooms",
    scope: "property_id",
    columns: &[
        "floor_id",
        "room_type_id",
        "room_number",
        "display_name",
        "capacity_override",
        "internal_notes",
        "is_active",
    ],
    required_text: &["room_number"],
    order_by: "t.room_number",
};

pub fn routes() -> Router<PgPool> {
    let mut router = Router::new().route(
        "/api/v1/property",
        get(|access: Access, State(pool): State<PgPool>| async move {
            let id = access.property_id;
            read_one(&PROPERTY, access, &pool, id).await
        })
        .patch(
            |access: Access, State(pool): State<PgPool>, body| async move {
                let id = access.property_id;
                update(&PROPERTY, access, &pool, id, body).await
            },
        ),
    );
    let collections: [(&str, &'static Resource); 4] = [
        ("buildings", &BUILDINGS),
        ("floors", &FLOORS),
        ("room-types", &ROOM_TYPES),
        ("rooms", &ROOMS),
    ];
    for (path, resource) in collections {
        router = router
            .route(
                &format!("/api/v1/{path}"),
                get(
                    move |access: Access, State(pool): State<PgPool>| async move {
                        list(resource, access, &pool).await
                    },
                )
                .post(
                    move |access: Access, State(pool): State<PgPool>, body| async move {
                        create(resource, access, &pool, body).await
                    },
                ),
            )
            .route(
                &format!("/api/v1/{path}/{{id}}"),
                get(
                    move |access: Access, State(pool): State<PgPool>, id| async move {
                        read_one(resource, access, &pool, path_id(id)?).await
                    },
                )
                .patch(
                    move |access: Access, State(pool): State<PgPool>, id, body| async move {
                        update(resource, access, &pool, path_id(id)?, body).await
                    },
                ),
            );
    }
    router
}

fn path_id(id: Result<Path<Uuid>, PathRejection>) -> Result<Uuid, ApiError> {
    id.map(|Path(id)| id).map_err(|_| ApiError::NotFound)
}

type Body = Result<Json<Value>, JsonRejection>;

/// Keeps only writable columns and normalizes text. An unknown field is an error, not ignored.
fn fields(resource: &Resource, body: Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut clean = Map::new();
    for (key, mut value) in body {
        if !resource.columns.contains(&key.as_str()) {
            return Err(ApiError::Validation(
                "Ada field yang tidak dikenal atau tidak boleh diubah.",
            ));
        }
        if let Value::String(text) = &mut value {
            *text = text.trim().to_string();
            if key == "room_number" {
                *text = text.to_uppercase();
            }
            if text.is_empty() && resource.required_text.contains(&key.as_str()) {
                return Err(ApiError::Validation("Field wajib tidak boleh kosong."));
            }
        }
        clean.insert(key, value);
    }
    Ok(clean)
}

fn object(body: Body) -> Result<Map<String, Value>, ApiError> {
    match body {
        Ok(Json(Value::Object(map))) => Ok(map),
        _ => Err(ApiError::Validation("Body request tidak valid.")),
    }
}

// Table and column names below come only from the constants above, never from the request.

async fn list(resource: &Resource, access: Access, pool: &PgPool) -> Result<Json<Value>, ApiError> {
    access.require(READ)?;
    let Resource {
        table,
        scope,
        order_by,
        ..
    } = resource;
    let (rows,): (Value,) = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT coalesce(jsonb_agg(to_jsonb(t) ORDER BY {order_by}), '[]')
         FROM {table} t WHERE t.{scope} = $1"
    )))
    .bind(access.property_id)
    .fetch_one(pool)
    .await?;
    Ok(Json(rows))
}

async fn read_one(
    resource: &Resource,
    access: Access,
    pool: &PgPool,
    id: Uuid,
) -> Result<Json<Value>, ApiError> {
    access.require(READ)?;
    let Resource { table, scope, .. } = resource;
    let (row,): (Value,) = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT to_jsonb(t) FROM {table} t WHERE t.id = $1 AND t.{scope} = $2"
    )))
    .bind(id)
    .bind(access.property_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(row))
}

async fn create(
    resource: &Resource,
    access: Access,
    pool: &PgPool,
    body: Body,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    access.require(WRITE)?;
    let data = fields(resource, object(body)?)?;
    if data.is_empty() {
        return Err(ApiError::Validation("Body request kosong."));
    }
    let table = resource.table;
    // Only the sent columns are inserted, so the others keep their database default.
    let columns: Vec<&str> = data.keys().map(String::as_str).collect();
    let names = columns.join(", ");
    let values = columns
        .iter()
        .map(|c| format!("r.{c}"))
        .collect::<Vec<_>>()
        .join(", ");

    let mut tx = pool.begin().await?;
    lock_property(&mut tx, access.property_id).await?;
    let (row,): (Value,) = sqlx::query_as(AssertSqlSafe(format!(
        "INSERT INTO {table} AS t (property_id, {names})
         SELECT $1, {values} FROM jsonb_populate_record(NULL::{table}, $2) r
         RETURNING to_jsonb(t)"
    )))
    .bind(access.property_id)
    .bind(Value::Object(data))
    .fetch_one(&mut *tx)
    .await?;
    check_invariants(&mut tx, access.property_id).await?;
    record(&mut tx, &access, table, "CREATE", None, &row).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

/// Partial update with optimistic concurrency: the body must carry the current `version`.
async fn update(
    resource: &Resource,
    access: Access,
    pool: &PgPool,
    id: Uuid,
    body: Body,
) -> Result<Json<Value>, ApiError> {
    access.require(WRITE)?;
    let mut body = object(body)?;
    let version = body
        .remove("version")
        .and_then(|v| v.as_i64())
        .ok_or(ApiError::Validation("Field version wajib diisi."))?;
    let data = fields(resource, body)?;
    if data.is_empty() {
        return Err(ApiError::Validation("Tidak ada data yang diubah."));
    }
    let Resource { table, scope, .. } = resource;
    let assignments = data
        .keys()
        .map(|c| format!("{c} = r.{c}"))
        .collect::<Vec<_>>()
        .join(", ");

    let mut tx = pool.begin().await?;
    lock_property(&mut tx, access.property_id).await?;
    let (before,): (Value,) = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT to_jsonb(t) FROM {table} t WHERE t.id = $1 AND t.{scope} = $2 FOR UPDATE"
    )))
    .bind(id)
    .bind(access.property_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    if before["version"].as_i64() != Some(version) {
        return Err(ApiError::VersionConflict);
    }
    let (after,): (Value,) = sqlx::query_as(AssertSqlSafe(format!(
        "UPDATE {table} AS t SET {assignments}, version = t.version + 1, updated_at = now()
         FROM jsonb_populate_record(NULL::{table}, $1) r
         WHERE t.id = $2
         RETURNING to_jsonb(t)"
    )))
    .bind(Value::Object(data))
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    check_invariants(&mut tx, access.property_id).await?;
    record(&mut tx, &access, table, "UPDATE", Some(&before), &after).await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Serializes master data writes of one property, so the checks below cannot race.
async fn lock_property(conn: &mut PgConnection, property_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1 FROM properties WHERE id = $1 FOR NO KEY UPDATE")
        .bind(property_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Rules that span tables. Runs after the write; an error rolls the write back.
async fn check_invariants(conn: &mut PgConnection, property_id: Uuid) -> Result<(), ApiError> {
    // PRD 01 §7.3. This also blocks deactivating a parent that still has active rooms.
    let (orphaned,): (bool,) = sqlx::query_as(
        "SELECT EXISTS (
            SELECT 1 FROM rooms r
            JOIN floors f ON f.id = r.floor_id
            JOIN buildings b ON b.id = f.building_id
            JOIN room_types t ON t.id = r.room_type_id
            WHERE r.property_id = $1 AND r.is_active
              AND NOT (f.is_active AND b.is_active AND t.is_active))",
    )
    .bind(property_id)
    .fetch_one(&mut *conn)
    .await?;
    if orphaned {
        return Err(ApiError::Rule(
            "Kamar aktif membutuhkan gedung, lantai, dan tipe kamar yang aktif.",
        ));
    }
    let (known_timezone,): (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM pg_timezone_names n, properties p
                        WHERE p.id = $1 AND n.name = p.timezone)",
    )
    .bind(property_id)
    .fetch_one(conn)
    .await?;
    if !known_timezone {
        return Err(ApiError::Validation("Zona waktu tidak dikenal."));
    }
    Ok(())
}

async fn record(
    conn: &mut PgConnection,
    access: &Access,
    table: &str,
    action: &str,
    before: Option<&Value>,
    after: &Value,
) -> Result<(), sqlx::Error> {
    audit::record(
        conn,
        audit::Entry {
            property_id: Some(access.property_id),
            module: "ROOM",
            action,
            entity_type: table,
            entity_id: after["id"].as_str().and_then(|id| Uuid::parse_str(id).ok()),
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
    use serde_json::json;

    use super::*;
    use crate::testing::Client;

    #[sqlx::test]
    async fn master_data_rules(pool: PgPool) {
        let admin = Client::admin(&pool).await;
        let post = |uri: &'static str, body: Value| admin.post(uri, body);

        let (status, building) = post("/api/v1/buildings", json!({"code":"G1","name":"A"})).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(building["is_active"], true);
        let (status, body) = post("/api/v1/buildings", json!({"code":"G1","name":"B"})).await;
        assert_eq!(
            (status, &body["code"]),
            (StatusCode::CONFLICT, &json!("duplicate"))
        );

        let (_, floor) = post(
            "/api/v1/floors",
            json!({"building_id":building["id"],"name":"1"}),
        )
        .await;
        let (_, kind) = post(
            "/api/v1/room-types",
            json!({"code":"DLX","name":"Deluxe","max_occupancy":3}),
        )
        .await;
        let (status, _) = post(
            "/api/v1/room-types",
            json!({"code":"BAD","name":"Bad","max_adults":4,"max_occupancy":2}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let room = json!({"floor_id":floor["id"],"room_type_id":kind["id"],"room_number":" a101 "});
        let (status, room) = post("/api/v1/rooms", room).await;
        assert_eq!(status, StatusCode::CREATED, "{room}");
        assert_eq!(room["room_number"], "A101");
        assert_eq!(room["occupancy_status"], "VACANT");

        // Status dimensions are not writable here, and unknown ids are not found.
        let uri = format!("/api/v1/rooms/{}", room["id"].as_str().unwrap());
        let (status, _) = admin
            .patch(&uri, json!({"version":1,"occupancy_status":"OCCUPIED"}))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = admin.get("/api/v1/rooms/bukan-id").await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (status, changed) = admin
            .patch(&uri, json!({"version":1,"display_name":"Suite"}))
            .await;
        assert_eq!((status, &changed["version"]), (StatusCode::OK, &json!(2)));
        assert_eq!(changed["room_number"], "A101");
        let (status, body) = admin
            .patch(&uri, json!({"version":1,"display_name":"Lama"}))
            .await;
        assert_eq!(
            (status, &body["code"]),
            (StatusCode::CONFLICT, &json!("version_conflict"))
        );

        // A building with an active room cannot be deactivated.
        let building_uri = format!("/api/v1/buildings/{}", building["id"].as_str().unwrap());
        let off = json!({"version":1,"is_active":false});
        let (status, body) = admin.patch(&building_uri, off.clone()).await;
        assert_eq!(
            (status, &body["code"]),
            (StatusCode::CONFLICT, &json!("rule_violation"))
        );
        admin
            .patch(&uri, json!({"version":2,"is_active":false}))
            .await;
        assert_eq!(admin.patch(&building_uri, off).await.0, StatusCode::OK);
        // And the room cannot come back while its building is inactive.
        let (status, _) = admin
            .patch(&uri, json!({"version":3,"is_active":true}))
            .await;
        assert_eq!(status, StatusCode::CONFLICT);

        let (status, _) = admin
            .patch(
                "/api/v1/property",
                json!({"version":1,"timezone":"Mars/Base"}),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, property) = admin
            .patch(
                "/api/v1/property",
                json!({"version":1,"check_in_time":"15:00"}),
            )
            .await;
        assert_eq!(
            (status, &property["check_in_time"]),
            (StatusCode::OK, &json!("15:00:00"))
        );

        let (_, list) = admin.get("/api/v1/rooms").await;
        assert_eq!(list.as_array().unwrap().len(), 1);
        let (rows,): (i64,) =
            sqlx::query_as("SELECT count(*) FROM audit_logs WHERE module = 'ROOM'")
                .fetch_one(&pool)
                .await
                .unwrap();
        // 4 creates, 4 successful updates. Rejected writes leave no row.
        assert_eq!(rows, 8);
    }
}

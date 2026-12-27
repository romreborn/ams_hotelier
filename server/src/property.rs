//! Hotel profile (PRD 01 RM-01). Read only for now; editing belongs to T1-01.

use axum::{Json, extract::State};
use serde_json::Value;
use sqlx::PgPool;

use crate::{ApiError, access::Access};

pub async fn get_property(
    access: Access,
    State(pool): State<PgPool>,
) -> Result<Json<Value>, ApiError> {
    access.require("room.view")?;
    let (property,): (Value,) =
        sqlx::query_as("SELECT to_jsonb(p) FROM properties p WHERE p.id = $1")
            .bind(access.property_id)
            .fetch_one(&pool)
            .await?;
    Ok(Json(property))
}

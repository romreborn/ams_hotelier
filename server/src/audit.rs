//! Writes `audit_logs` (PRD 01 RM-09). Call it inside the transaction of the change.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Default)]
pub struct Entry<'a> {
    pub property_id: Option<Uuid>,
    pub module: &'a str,
    pub action: &'a str,
    pub entity_type: &'a str,
    pub entity_id: Option<Uuid>,
    pub actor: Option<Uuid>,
    pub workstation: Option<&'a str>,
    /// Never put passwords, hashes, or tokens in `before` and `after`.
    pub before: Option<&'a Value>,
    pub after: Option<&'a Value>,
}

/// The actor's roles are read at the time of the action, limited to `property_id` when set.
pub async fn record(conn: &mut PgConnection, entry: Entry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO audit_logs
            (property_id, module, action, entity_type, entity_id, actor_user_id, actor_roles,
             workstation, before_data, after_data)
         VALUES ($1, $2, $3, $4, $5, $6,
            ARRAY(SELECT r.code::text FROM user_roles ur JOIN roles r ON r.id = ur.role_id
                  WHERE ur.user_id = $6 AND r.is_active
                    AND ($1::uuid IS NULL OR r.property_id = $1)),
            $7, $8, $9)",
    )
    .bind(entry.property_id)
    .bind(entry.module)
    .bind(entry.action)
    .bind(entry.entity_type)
    .bind(entry.entity_id)
    .bind(entry.actor)
    .bind(entry.workstation)
    .bind(entry.before)
    .bind(entry.after)
    .execute(conn)
    .await?;
    Ok(())
}

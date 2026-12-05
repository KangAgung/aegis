use serde_json::Value;
use sqlx::PgTransaction;
use uuid::Uuid;

use crate::models::OutboxEvent;

pub async fn insert(
    tx: &mut PgTransaction<'_>,
    id: Uuid,
    subject: &str,
    payload: &Value,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"INSERT INTO outbox_events (id, subject, payload)
        VALUES ($1, $2, $3)"#,
        id,
        subject,
        payload,
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn lock_pending(
    tx: &mut PgTransaction<'_>,
    limit: i64,
) -> sqlx::Result<Vec<OutboxEvent>> {
    sqlx::query_as!(
        OutboxEvent,
        r#"SELECT id, subject, payload, created_at, attempts, last_error
        FROM outbox_events
        ORDER BY created_at, id
        LIMIT $1
        FOR UPDATE SKIP LOCKED"#,
        limit,
    )
    .fetch_all(&mut **tx)
    .await
}

pub async fn delete(tx: &mut PgTransaction<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(r#"DELETE FROM outbox_events WHERE id = $1"#, id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn record_failure(
    tx: &mut PgTransaction<'_>,
    id: Uuid,
    error: &str,
) -> sqlx::Result<i32> {
    sqlx::query_scalar!(
        r#"UPDATE outbox_events
        SET attempts = attempts + 1, last_error = $2
        WHERE id = $1
        RETURNING attempts"#,
        id,
        error,
    )
    .fetch_one(&mut **tx)
    .await
}

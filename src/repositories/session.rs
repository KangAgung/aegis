use std::net::IpAddr;

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::{NewSession, RefreshSession, Role, Session, SessionRotation};

pub async fn insert(db: impl PgExecutor<'_>, data: NewSession<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        r#"INSERT INTO sessions (
            id, user_id, refresh_token_hash, remember_me, expires_at,
            ip_address, user_agent, city, country_code, latitude, longitude
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)"#,
        data.id,
        data.user_id,
        data.refresh_token_hash,
        data.remember_me,
        data.expires_at,
        data.client.ip_address as Option<IpAddr>,
        data.client.user_agent.as_deref(),
        data.client.city.as_deref(),
        data.client.country_code.as_deref(),
        data.client.latitude,
        data.client.longitude,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<RefreshSession>> {
    sqlx::query_as!(
        RefreshSession,
        r#"SELECT s.id, s.user_id, s.refresh_token_hash, s.remember_me, s.expires_at,
            u.role AS "role: Role"
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.id = $1"#,
        id,
    )
    .fetch_optional(db)
    .await
}

pub async fn list_by_user_id(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<Vec<Session>> {
    sqlx::query_as!(
        Session,
        r#"SELECT id, user_id, remember_me, ip_address AS "ip_address: IpAddr", user_agent,
            city, country_code, latitude, longitude, created_at, last_used_at, expires_at
        FROM sessions
        WHERE user_id = $1 AND expires_at > now()
        ORDER BY last_used_at DESC"#,
        user_id,
    )
    .fetch_all(db)
    .await
}

pub async fn rotate(db: impl PgExecutor<'_>, data: SessionRotation<'_>) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        r#"UPDATE sessions
        SET refresh_token_hash = $3,
            expires_at = $4,
            last_used_at = now(),
            ip_address = $5,
            user_agent = $6,
            city = $7,
            country_code = $8,
            latitude = $9,
            longitude = $10
        WHERE id = $1 AND refresh_token_hash = $2"#,
        data.id,
        data.old_hash,
        data.new_hash,
        data.expires_at,
        data.client.ip_address as Option<IpAddr>,
        data.client.user_agent.as_deref(),
        data.client.city.as_deref(),
        data.client.country_code.as_deref(),
        data.client.latitude,
        data.client.longitude,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete_by_id_and_user_id(
    db: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        r#"DELETE FROM sessions WHERE id = $1 AND user_id = $2 RETURNING id"#,
        id,
        user_id,
    )
    .fetch_optional(db)
    .await
}

pub async fn delete_all_by_user_id(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        r#"DELETE FROM sessions WHERE user_id = $1 RETURNING id"#,
        user_id,
    )
    .fetch_all(db)
    .await
}

pub async fn delete_others_by_user_id(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    keep_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        r#"DELETE FROM sessions WHERE user_id = $1 AND id <> $2 RETURNING id"#,
        user_id,
        keep_id,
    )
    .fetch_all(db)
    .await
}

pub async fn delete_expired_batch(db: impl PgExecutor<'_>, limit: i64) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        r#"DELETE FROM sessions
        WHERE id IN (
            SELECT id FROM sessions
            WHERE expires_at < now()
            LIMIT $1
        )"#,
        limit,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::Role;
use crate::models::{NewUser, User, UserCredentials};

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT id, email::text AS "email!", display_name, role AS "role: Role", email_verified_at, created_at, updated_at
        FROM users
        WHERE id = $1"#,
        id,
    ).fetch_optional(db).await
}

pub async fn find_credential_by_email(
    db: impl PgExecutor<'_>,
    email: &str,
) -> sqlx::Result<Option<UserCredentials>> {
    sqlx::query_as!(
        UserCredentials,
        r#"SELECT id, password_hash, role AS "role: Role", email_verified_at
        FROM users
        WHERE email = $1::text::citext"#,
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn insert(db: impl PgExecutor<'_>, data: NewUser<'_>) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        r#"INSERT INTO users (id, email, password_hash, display_name)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (email) DO NOTHING
        RETURNING id"#,
        data.id,
        data.email,
        data.password_hash,
        data.display_name,
    )
    .fetch_optional(db)
    .await
}

pub async fn update_password(
    db: impl PgExecutor<'_>,
    id: Uuid,
    password_hash: &str,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!(
        r#"UPDATE users
        SET password_hash = $2,
            email_verified_at = COALESCE(email_verified_at, now()),
            updated_at = now()
        WHERE id = $1
        RETURNING email::text AS "email!""#,
        id,
        password_hash,
    )
    .fetch_optional(db)
    .await
}

pub async fn find_credential_by_id(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<UserCredentials>> {
    sqlx::query_as!(
        UserCredentials,
        r#"SELECT id, password_hash, role AS "role: Role", email_verified_at
        FROM users
        WHERE id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn mark_email_verified(
    db: impl PgExecutor<'_>,
    email: &str,
) -> sqlx::Result<Option<(Uuid, Role)>> {
    let row = sqlx::query!(
        r#"UPDATE users
        SET email_verified_at = now(), updated_at = now()
        WHERE email = $1::text::citext AND email_verified_at IS NULL
        RETURNING id, role AS "role: Role""#,
        email,
    )
    .fetch_optional(db)
    .await?;

    Ok(row.map(|r| (r.id, r.role)))
}

pub async fn update_display_name(
    db: impl PgExecutor<'_>,
    id: Uuid,
    display_name: &str,
) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"UPDATE users
        SET display_name = $2, updated_at = now()
        WHERE id = $1
        RETURNING id, email::text AS "email!", display_name, role AS "role: Role", email_verified_at, created_at, updated_at"#,
        id,
        display_name,
    )
    .fetch_optional(db)
    .await
}

pub async fn update_role(
    db: impl PgExecutor<'_>,
    id: Uuid,
    role: Role,
) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"UPDATE users
        SET role = $2, updated_at = now()
        WHERE id = $1
        RETURNING id, email::text AS "email!", display_name, role AS "role: Role", email_verified_at, created_at, updated_at"#,
        id,
        role as Role,
    )
    .fetch_optional(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(r#"DELETE FROM users WHERE id = $1 RETURNING id"#, id)
        .fetch_optional(db)
        .await
}

pub async fn list(
    db: impl PgExecutor<'_>,
    role: Option<Role>,
    search: Option<&str>,
    cursor: Option<Uuid>,
    limit: i64,
) -> sqlx::Result<Vec<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT id, email::text AS "email!", display_name, role AS "role: Role", email_verified_at, created_at, updated_at
        FROM users
        WHERE ($1::user_role IS NULL OR role = $1)
          AND ($2::text IS NULL OR email::text ILIKE $2 OR display_name ILIKE $2)
          AND ($3::uuid IS NULL OR id < $3)
        ORDER BY id DESC
        LIMIT $4"#,
        role as Option<Role>,
        search,
        cursor,
        limit,
    )
    .fetch_all(db)
    .await
}

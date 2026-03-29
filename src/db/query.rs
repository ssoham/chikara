use crate::db::schema::{Category, Subcategory};
use crate::db::schema::SessionLog;
 
// /log kr ci-r 30
// /log cn textbook 20
pub async fn add_session(pool: &sqlx::PgPool,
    language_code: &str,
    category: Category,
    subcategory: Subcategory,
    duration_minutes: Option<i32>,
    content: Option<&str>,
    created_at: Option<time::OffsetDateTime>) -> anyhow::Result<()> {
    
    let timestamp = created_at.unwrap_or_else(time::OffsetDateTime::now_utc);

    sqlx::query_as!(
        SessionLog,
        r#"
        INSERT INTO session_log (language_code, category, subcategory, duration_minutes, content, created_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, 
            language_code, 
            category AS "category: Category", 
            subcategory AS "subcategory!: Subcategory", 
            duration_minutes, 
            content, 
            metadata, 
            created_at as "created_at: time::OffsetDateTime"
        "#,
        language_code,
        category as Category,
        subcategory as Subcategory,
        duration_minutes,
        content,
        timestamp
    )
    .fetch_one(pool)
    .await?;

    Ok(())
}

pub async fn get_sessions_by_language(pool: &sqlx::PgPool, language_code: &str, limit: Option<i32>) -> anyhow::Result<Vec<SessionLog>> {
    let sessions = sqlx::query_as!(
        SessionLog,
        r#"
        SELECT id, language_code, category AS "category: Category", subcategory AS "subcategory!: Subcategory", duration_minutes, content, metadata, created_at FROM session_log 
        WHERE language_code = $1 ORDER BY created_at DESC
        LIMIT COALESCE($2, 100)
        "#,
        language_code,
        limit
    )
    .fetch_all(pool)
    .await?;

    Ok(sessions)
}

pub async fn get_sessions(pool: &sqlx::PgPool, limit: Option<i32>) -> anyhow::Result<Vec<SessionLog>> {
    let sessions = sqlx::query_as!(
        SessionLog,
        r#"
        SELECT id, language_code, category AS "category: Category", subcategory AS "subcategory!: Subcategory", duration_minutes, content, metadata, created_at FROM session_log 
        ORDER BY created_at DESC
        LIMIT COALESCE($1, 100)
        "#,
        limit
    )
    .fetch_all(pool)
    .await?;

    Ok(sessions)
}

// /milestone kr poopy
pub async fn add_milestone(pool: &sqlx::PgPool, language_code: &str, content: &str) -> anyhow::Result<()> {
    sqlx::query_as!(
        SessionLog,
        r#"
        INSERT INTO session_log (language_code, category, subcategory, content)
        VALUES ($1, 'milestone', 'other', $2)
        RETURNING id, language_code, category AS "category: Category", subcategory AS "subcategory!: Subcategory", duration_minutes, content, metadata, created_at
        "#,
        language_code,
        content
    )
    .fetch_one(pool)
    .await?;

    Ok(())
}

pub async fn add_log_grade(pool: &sqlx::PgPool, language_code: &str, content: &str, metadata: Option<sqlx::types::JsonValue>) -> anyhow::Result<()> {
    sqlx::query_as!(
        SessionLog,
        r#"
        INSERT INTO session_log (language_code, category, subcategory, content, metadata)
        VALUES ($1, 'output', 'writing', $2, $3)
        RETURNING id, language_code, category AS "category: Category", subcategory AS "subcategory!: Subcategory", duration_minutes, content, metadata, created_at
        "#,
        language_code,
        content,
        metadata
    )
    .fetch_one(pool)
    .await?;

    Ok(())
}


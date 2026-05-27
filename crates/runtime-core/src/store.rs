use crate::messages::{Proposal, Task};
use anyhow::Result;
use sqlx::{sqlite::SqlitePoolOptions, Row, SqlitePool};
use uuid::Uuid;

#[derive(Clone)]
pub struct RuntimeStore {
    pool: SqlitePool,
}

impl RuntimeStore {
    pub async fn connect(database_url: &str) -> Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(if is_in_memory_database_url(database_url) {
                1
            } else {
                5
            })
            .connect(database_url)
            .await?;

        Ok(Self { pool })
    }

    pub async fn initialize(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                status_json TEXT NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS proposals (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                target_area TEXT NOT NULL,
                risk_level TEXT NOT NULL,
                requires_user_approval INTEGER NOT NULL,
                evidence TEXT NOT NULL,
                created_at TEXT NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn insert_task(&self, task: &Task) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO tasks (id, kind, status_json, payload, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            "#,
        )
        .bind(task.id.to_string())
        .bind(&task.kind)
        .bind(serde_json::to_string(&task.status)?)
        .bind(serde_json::to_string(&task.payload)?)
        .bind(task.created_at.to_rfc3339())
        .bind(task.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_task(&self, id: Uuid) -> Result<Option<Task>> {
        let row = sqlx::query(
            r#"
            SELECT id, kind, status_json, payload, created_at, updated_at
            FROM tasks
            WHERE id = ?1
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let created_at = chrono::DateTime::parse_from_rfc3339(
            row.get::<String, _>("created_at").as_str(),
        )?
        .with_timezone(&chrono::Utc);
        let updated_at = chrono::DateTime::parse_from_rfc3339(
            row.get::<String, _>("updated_at").as_str(),
        )?
        .with_timezone(&chrono::Utc);

        Ok(Some(Task {
            id: Uuid::parse_str(row.get::<String, _>("id").as_str())?,
            kind: row.get("kind"),
            status: serde_json::from_str(row.get::<String, _>("status_json").as_str())?,
            payload: serde_json::from_str(row.get::<String, _>("payload").as_str())?,
            created_at,
            updated_at,
        }))
    }

    pub async fn insert_proposal(&self, proposal: &Proposal) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO proposals (id, title, target_area, risk_level, requires_user_approval, evidence, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
        )
        .bind(proposal.id.to_string())
        .bind(&proposal.title)
        .bind(&proposal.target_area)
        .bind(serde_json::to_string(&proposal.risk_level)?)
        .bind(i64::from(proposal.requires_user_approval))
        .bind(serde_json::to_string(&proposal.evidence)?)
        .bind(proposal.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_proposal(&self, id: Uuid) -> Result<Option<Proposal>> {
        let row = sqlx::query(
            r#"
            SELECT id, title, target_area, risk_level, requires_user_approval, evidence, created_at
            FROM proposals
            WHERE id = ?1
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(Proposal {
            id: Uuid::parse_str(row.get::<String, _>("id").as_str())?,
            title: row.get("title"),
            target_area: row.get("target_area"),
            risk_level: serde_json::from_str(row.get::<String, _>("risk_level").as_str())?,
            requires_user_approval: row.get::<i64, _>("requires_user_approval") != 0,
            evidence: serde_json::from_str(row.get::<String, _>("evidence").as_str())?,
            created_at: chrono::DateTime::parse_from_rfc3339(
                row.get::<String, _>("created_at").as_str(),
            )?
            .with_timezone(&chrono::Utc),
        }))
    }
}

fn is_in_memory_database_url(database_url: &str) -> bool {
    database_url == "sqlite::memory:" || database_url.starts_with("sqlite::memory:?")
}

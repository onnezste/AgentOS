use crate::messages::{Proposal, ProposalStatus, Task, TaskStatus};
use anyhow::{anyhow, Result};
use chrono::Utc;
use serde_json::Value;
use sqlx::{sqlite::SqlitePoolOptions, Row, SqlitePool};
use uuid::Uuid;

#[derive(Clone)]
pub struct RuntimeStore {
    pool: SqlitePool,
}

impl RuntimeStore {
    pub async fn connect(database_url: &str) -> Result<Self> {
        if let Some(parent) = sqlite_parent_dir(database_url) {
            std::fs::create_dir_all(parent)?;
        }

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
                status TEXT NOT NULL DEFAULT 'pending',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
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

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        self.ensure_proposal_status_column().await?;
        Ok(())
    }

    pub async fn enqueue_task(&self, task: &Task) -> Result<()> {
        self.insert_task(task).await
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

    pub async fn claim_next_task(&self) -> Result<Option<Task>> {
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query(
            r#"
            SELECT id, kind, status_json, payload, created_at, updated_at
            FROM tasks
            WHERE status_json = '"queued"'
            ORDER BY created_at ASC
            LIMIT 1
            "#,
        )
        .fetch_optional(&mut *tx)
        .await?;

        let Some(row) = row else {
            tx.rollback().await?;
            return Ok(None);
        };

        let task = row_to_task(row)?;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            r#"
            UPDATE tasks
            SET status_json = ?1, updated_at = ?2
            WHERE id = ?3
            "#,
        )
        .bind(serde_json::to_string(&TaskStatus::Running)?)
        .bind(&now)
        .bind(task.id.to_string())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(Some(Task {
            status: TaskStatus::Running,
            updated_at: chrono::DateTime::parse_from_rfc3339(&now)?.with_timezone(&Utc),
            ..task
        }))
    }

    pub async fn complete_task(
        &self,
        id: Uuid,
        status: TaskStatus,
        result: Option<Value>,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            r#"
            UPDATE tasks
            SET status_json = ?1, updated_at = ?2
            WHERE id = ?3
            "#,
        )
        .bind(serde_json::to_string(&status)?)
        .bind(&now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        if let Some(result) = result {
            self.insert_event(
                "task.completed",
                serde_json::json!({
                    "task_id": id,
                    "status": status,
                    "result": result,
                }),
            )
            .await?;
        }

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

        row.map(row_to_task).transpose()
    }

    pub async fn list_tasks(&self, limit: i64) -> Result<Vec<Task>> {
        let rows = sqlx::query(
            r#"
            SELECT id, kind, status_json, payload, created_at, updated_at
            FROM tasks
            ORDER BY created_at DESC
            LIMIT ?1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(row_to_task).collect()
    }

    pub async fn insert_proposal(&self, proposal: &Proposal) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO proposals (
                id, title, target_area, risk_level, requires_user_approval,
                evidence, status, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
        )
        .bind(proposal.id.to_string())
        .bind(&proposal.title)
        .bind(&proposal.target_area)
        .bind(serde_json::to_string(&proposal.risk_level)?)
        .bind(i64::from(proposal.requires_user_approval))
        .bind(serde_json::to_string(&proposal.evidence)?)
        .bind(proposal_status_to_str(proposal.status))
        .bind(proposal.created_at.to_rfc3339())
        .bind(proposal.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_proposal_status(&self, id: Uuid, status: ProposalStatus) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let rows = sqlx::query(
            r#"
            UPDATE proposals
            SET status = ?1, updated_at = ?2
            WHERE id = ?3
            "#,
        )
        .bind(proposal_status_to_str(status))
        .bind(&now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?
        .rows_affected();

        if rows == 0 {
            return Err(anyhow!("proposal not found: {id}"));
        }

        self.insert_event(
            "proposal.status_changed",
            serde_json::json!({ "proposal_id": id, "status": status }),
        )
        .await?;

        Ok(())
    }

    pub async fn merge_proposal_evidence(&self, id: Uuid, patch: Value) -> Result<()> {
        let mut proposal = self
            .get_proposal(id)
            .await?
            .ok_or_else(|| anyhow!("proposal not found: {id}"))?;

        if let (Some(existing), Some(extra)) =
            (proposal.evidence.as_object_mut(), patch.as_object())
        {
            for (key, value) in extra {
                existing.insert(key.clone(), value.clone());
            }
        } else {
            proposal.evidence = patch;
        }

        let now = Utc::now().to_rfc3339();
        sqlx::query(
            r#"
            UPDATE proposals
            SET evidence = ?1, updated_at = ?2
            WHERE id = ?3
            "#,
        )
        .bind(serde_json::to_string(&proposal.evidence)?)
        .bind(&now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_proposal(&self, id: Uuid) -> Result<Option<Proposal>> {
        let row = sqlx::query(
            r#"
            SELECT id, title, target_area, risk_level, requires_user_approval,
                   evidence, status, created_at, updated_at
            FROM proposals
            WHERE id = ?1
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(row_to_proposal).transpose()
    }

    pub async fn list_proposals(&self, limit: i64) -> Result<Vec<Proposal>> {
        let rows = sqlx::query(
            r#"
            SELECT id, title, target_area, risk_level, requires_user_approval,
                   evidence, status, created_at, updated_at
            FROM proposals
            ORDER BY created_at DESC
            LIMIT ?1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(row_to_proposal).collect()
    }

    pub async fn insert_event(&self, kind: &str, payload: Value) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO events (kind, payload)
            VALUES (?1, ?2)
            "#,
        )
        .bind(kind)
        .bind(serde_json::to_string(&payload)?)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn has_queued_task_kind(&self, kind: &str) -> Result<bool> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) as count
            FROM tasks
            WHERE kind = ?1 AND status_json = '"queued"'
            "#,
        )
        .bind(kind)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get::<i64, _>("count") > 0)
    }

    pub async fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let row = sqlx::query(
            r#"
            SELECT value FROM settings WHERE key = ?1
            "#,
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|row| row.get("value")))
    }

    pub async fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO settings (key, value)
            VALUES (?1, ?2)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value
            "#,
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

fn row_to_task(row: sqlx::sqlite::SqliteRow) -> Result<Task> {
    let created_at =
        chrono::DateTime::parse_from_rfc3339(row.get::<String, _>("created_at").as_str())?
            .with_timezone(&Utc);
    let updated_at =
        chrono::DateTime::parse_from_rfc3339(row.get::<String, _>("updated_at").as_str())?
            .with_timezone(&Utc);

    Ok(Task {
        id: Uuid::parse_str(row.get::<String, _>("id").as_str())?,
        kind: row.get("kind"),
        status: serde_json::from_str(row.get::<String, _>("status_json").as_str())?,
        payload: serde_json::from_str(row.get::<String, _>("payload").as_str())?,
        created_at,
        updated_at,
    })
}

fn row_to_proposal(row: sqlx::sqlite::SqliteRow) -> Result<Proposal> {
    Ok(Proposal {
        id: Uuid::parse_str(row.get::<String, _>("id").as_str())?,
        title: row.get("title"),
        target_area: row.get("target_area"),
        risk_level: serde_json::from_str(row.get::<String, _>("risk_level").as_str())?,
        requires_user_approval: row.get::<i64, _>("requires_user_approval") != 0,
        evidence: serde_json::from_str(row.get::<String, _>("evidence").as_str())?,
        status: proposal_status_from_str(row.get::<String, _>("status").as_str())?,
        created_at: chrono::DateTime::parse_from_rfc3339(
            row.get::<String, _>("created_at").as_str(),
        )?
        .with_timezone(&Utc),
        updated_at: chrono::DateTime::parse_from_rfc3339(
            row.get::<String, _>("updated_at").as_str(),
        )?
        .with_timezone(&Utc),
    })
}

impl RuntimeStore {
    async fn ensure_proposal_status_column(&self) -> Result<()> {
        let columns = sqlx::query("PRAGMA table_info(proposals)")
            .fetch_all(&self.pool)
            .await?;
        let has_status = columns
            .iter()
            .any(|row| row.get::<String, _>("name") == "status");
        if !has_status {
            sqlx::query("ALTER TABLE proposals ADD COLUMN status TEXT NOT NULL DEFAULT 'pending'")
                .execute(&self.pool)
                .await?;
        }

        let has_updated_at = columns
            .iter()
            .any(|row| row.get::<String, _>("name") == "updated_at");
        if !has_updated_at {
            sqlx::query(
                "ALTER TABLE proposals ADD COLUMN updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP",
            )
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }
}

fn proposal_status_to_str(status: ProposalStatus) -> &'static str {
    match status {
        ProposalStatus::Pending => "pending",
        ProposalStatus::Approved => "approved",
        ProposalStatus::Verifying => "verifying",
        ProposalStatus::Rejected => "rejected",
        ProposalStatus::Applied => "applied",
        ProposalStatus::Failed => "failed",
    }
}

fn proposal_status_from_str(raw: &str) -> Result<ProposalStatus> {
    match raw.trim_matches('"') {
        "pending" => Ok(ProposalStatus::Pending),
        "approved" => Ok(ProposalStatus::Approved),
        "verifying" => Ok(ProposalStatus::Verifying),
        "rejected" => Ok(ProposalStatus::Rejected),
        "applied" => Ok(ProposalStatus::Applied),
        "failed" => Ok(ProposalStatus::Failed),
        other => Err(anyhow!("unknown proposal status: {other}")),
    }
}

fn is_in_memory_database_url(database_url: &str) -> bool {
    database_url == "sqlite::memory:" || database_url.starts_with("sqlite::memory:?")
}

fn sqlite_parent_dir(database_url: &str) -> Option<std::path::PathBuf> {
    if is_in_memory_database_url(database_url) {
        return None;
    }

    let without_query = database_url.split('?').next().unwrap_or(database_url);
    let path = without_query
        .strip_prefix("sqlite://")
        .or_else(|| without_query.strip_prefix("sqlite:"))?;
    if path.starts_with(':') {
        return None;
    }

    std::path::Path::new(path).parent().map(|p| p.to_path_buf())
}

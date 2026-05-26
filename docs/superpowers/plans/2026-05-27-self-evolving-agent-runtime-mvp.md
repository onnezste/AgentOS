# Self-Evolving Agent Runtime MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the first runnable local MVP of the self-evolving agent runtime: Rust core, Python workers, SQLite state, proposal flow, isolated experiments, policy gates, and recovery restart path.

**Architecture:** Rust owns lifecycle, state, policy, messaging, and recovery. Python workers run as isolated child processes and communicate through JSON over stdin/stdout. The first self-evolution loop is intentionally narrow: detect a synthetic shortfall, generate a proposal, create an experiment, run tests/review, and apply only low-risk capability/config changes.

**Tech Stack:** Rust 2021, Tokio, Clap, Serde, SQLx SQLite, Tracing, Anyhow/Thiserror, Python 3.11+, pytest, TOML configs.

---

## Scope

This plan implements the first MVP slice from the approved design spec:

- `agentctl` CLI.
- Rust core skeleton.
- SQLite event store and task queue.
- Python worker supervisor.
- Model gateway configuration with OpenAI-compatible, DeepSeek, and Ollama providers.
- Tool gateway shell allowlist stub.
- Capability registry with manifests.
- Proposal and risk policy.
- Experiment manager using local experiment directories.
- Test and review worker protocol.
- Recovery launcher capable of restarting the active runtime.
- User context and proactive assistance storage with default low-risk signals.

This MVP does not implement broad real-world web search, Computer Use, browser history, calendar, messages, or autonomous Rust core mutation. It creates the structure that later proposals can extend.

## File Structure

- Create: `Cargo.toml`  
  Rust workspace root.
- Create: `crates/agentctl/Cargo.toml`  
  CLI binary crate.
- Create: `crates/agentctl/src/main.rs`  
  CLI entrypoint and command dispatch.
- Create: `crates/runtime-core/Cargo.toml`  
  Core library crate.
- Create: `crates/runtime-core/src/lib.rs`  
  Public module exports.
- Create: `crates/runtime-core/src/config.rs`  
  Runtime config loading and validation.
- Create: `crates/runtime-core/src/store.rs`  
  SQLite schema setup and repository helpers.
- Create: `crates/runtime-core/src/messages.rs`  
  Task/message/proposal/capability data contracts.
- Create: `crates/runtime-core/src/policy.rs`  
  Risk and approval decisions.
- Create: `crates/runtime-core/src/model_gateway.rs`  
  Model provider registry and routing metadata.
- Create: `crates/runtime-core/src/tool_gateway.rs`  
  Tool permission checks and shell allowlist.
- Create: `crates/runtime-core/src/capabilities.rs`  
  Capability manifest parser and registry.
- Create: `crates/runtime-core/src/supervisor.rs`  
  Python worker child process protocol.
- Create: `crates/runtime-core/src/evolution.rs`  
  Shortfall detection, proposal creation, and evolution state machine.
- Create: `crates/runtime-core/src/experiments.rs`  
  Experiment directory creation and report storage.
- Create: `crates/runtime-core/src/recovery.rs`  
  Recovery launcher metadata and restart decision logic.
- Create: `crates/runtime-core/src/user_context.rs`  
  Default local user context signal records.
- Create: `crates/runtime-core/src/proactive.rs`  
  Proactive suggestion scoring and channel selection.
- Create: `crates/runtime-core/tests/*.rs`  
  Rust integration tests.
- Create: `workers/common/worker_protocol.py`  
  Shared Python JSON protocol helpers.
- Create: `workers/research_agent/main.py`  
  Synthetic shortfall-to-proposal worker for MVP.
- Create: `workers/test_agent/main.py`  
  Runs configured commands for experiment validation.
- Create: `workers/review_agent/main.py`  
  Produces deterministic risk review reports.
- Create: `workers/README.md`  
  Worker protocol documentation.
- Create: `configs/models.toml`  
  Model provider config examples.
- Create: `configs/policy.toml`  
  Risk policy defaults.
- Create: `configs/proactive_assistance.toml`  
  Outreach defaults.
- Create: `capabilities/installed/research-agent.toml`  
  Example capability manifest.
- Create: `schemas/proposals/proposal.schema.json`  
  Proposal schema for worker outputs.
- Create: `tests/python/test_worker_protocol.py`  
  Python worker protocol tests.
- Create: `pyproject.toml`  
  Minimal pytest project config.

## Task 1: Rust Workspace and CLI Skeleton

**Files:**
- Create: `Cargo.toml`
- Create: `crates/agentctl/Cargo.toml`
- Create: `crates/agentctl/src/main.rs`
- Create: `crates/runtime-core/Cargo.toml`
- Create: `crates/runtime-core/src/lib.rs`
- Test: `crates/runtime-core/tests/smoke.rs`

- [ ] **Step 1: Write the workspace manifests**

Create `Cargo.toml`:

```toml
[workspace]
members = [
  "crates/agentctl",
  "crates/runtime-core"
]
resolver = "2"

[workspace.package]
edition = "2021"
license = "MIT"
```

Create `crates/runtime-core/Cargo.toml`:

```toml
[package]
name = "runtime-core"
version = "0.1.0"
edition.workspace = true
license.workspace = true

[dependencies]
anyhow = "1"
chrono = { version = "0.4", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.7", features = ["runtime-tokio", "sqlite", "chrono", "macros"] }
thiserror = "1"
tokio = { version = "1", features = ["macros", "process", "rt-multi-thread", "time", "io-util"] }
toml = "0.8"
tracing = "0.1"
uuid = { version = "1", features = ["v4", "serde"] }
```

Create `crates/agentctl/Cargo.toml`:

```toml
[package]
name = "agentctl"
version = "0.1.0"
edition.workspace = true
license.workspace = true

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
runtime-core = { path = "../runtime-core" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
tracing-subscriber = "0.3"
```

- [ ] **Step 2: Write the first failing smoke test**

Create `crates/runtime-core/tests/smoke.rs`:

```rust
use runtime_core::runtime_name;

#[test]
fn exposes_runtime_name() {
    assert_eq!(runtime_name(), "self-evolving-agent-runtime");
}
```

- [ ] **Step 3: Run the failing smoke test**

Run:

```bash
cargo test -p runtime-core exposes_runtime_name
```

Expected: FAIL because `runtime_name` is not defined.

- [ ] **Step 4: Implement the minimal core library**

Create `crates/runtime-core/src/lib.rs`:

```rust
pub mod capabilities;
pub mod config;
pub mod evolution;
pub mod experiments;
pub mod messages;
pub mod model_gateway;
pub mod policy;
pub mod proactive;
pub mod recovery;
pub mod store;
pub mod supervisor;
pub mod tool_gateway;
pub mod user_context;

pub fn runtime_name() -> &'static str {
    "self-evolving-agent-runtime"
}
```

Create each referenced module as a temporary compilable stub:

```rust
// Example for crates/runtime-core/src/config.rs.
pub struct ModuleReady;
```

Repeat the same `pub struct ModuleReady;` content for:

```text
capabilities.rs
evolution.rs
experiments.rs
messages.rs
model_gateway.rs
policy.rs
proactive.rs
recovery.rs
store.rs
supervisor.rs
tool_gateway.rs
user_context.rs
```

- [ ] **Step 5: Implement the CLI entrypoint**

Create `crates/agentctl/src/main.rs`:

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "agentctl")]
#[command(about = "Local self-evolving agent runtime controller")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Status,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    match cli.command {
        Command::Status => {
            println!("{}", runtime_core::runtime_name());
        }
    }
    Ok(())
}
```

- [ ] **Step 6: Run tests and CLI**

Run:

```bash
cargo test
cargo run -p agentctl -- status
```

Expected: tests pass; CLI prints `self-evolving-agent-runtime`.

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml crates
git commit -m "feat: scaffold runtime workspace"
```

## Task 2: Data Contracts

**Files:**
- Modify: `crates/runtime-core/src/messages.rs`
- Test: `crates/runtime-core/tests/messages_test.rs`

- [ ] **Step 1: Write failing serialization tests**

Create `crates/runtime-core/tests/messages_test.rs`:

```rust
use runtime_core::messages::{Proposal, RiskLevel, Task, TaskStatus};

#[test]
fn task_serializes_with_status() {
    let task = Task::new("research.shortfall", serde_json::json!({"reason": "test"}));
    let json = serde_json::to_value(&task).unwrap();
    assert_eq!(json["kind"], "research.shortfall");
    assert_eq!(json["status"], "queued");
}

#[test]
fn proposal_requires_approval_for_high_risk() {
    let proposal = Proposal::new(
        "Upgrade core restart path",
        "core",
        RiskLevel::High,
        serde_json::json!({"evidence": ["restart path missing"]}),
    );
    assert!(proposal.requires_user_approval);
}

#[test]
fn proposal_does_not_require_approval_for_low_risk() {
    let proposal = Proposal::new(
        "Tune prompt",
        "workers/research_agent",
        RiskLevel::Low,
        serde_json::json!({"evidence": ["low quality output"]}),
    );
    assert!(!proposal.requires_user_approval);
}
```

- [ ] **Step 2: Run failing tests**

Run:

```bash
cargo test -p runtime-core --test messages_test
```

Expected: FAIL because `Task`, `Proposal`, and risk enums are not implemented.

- [ ] **Step 3: Implement message contracts**

Replace `crates/runtime-core/src/messages.rs`:

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub kind: String,
    pub status: TaskStatus,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    pub fn new(kind: impl Into<String>, payload: Value) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            kind: kind.into(),
            status: TaskStatus::Queued,
            payload,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: Uuid,
    pub title: String,
    pub target_area: String,
    pub risk_level: RiskLevel,
    pub evidence: Value,
    pub requires_user_approval: bool,
    pub created_at: DateTime<Utc>,
}

impl Proposal {
    pub fn new(
        title: impl Into<String>,
        target_area: impl Into<String>,
        risk_level: RiskLevel,
        evidence: Value,
    ) -> Self {
        let requires_user_approval = matches!(risk_level, RiskLevel::High);
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            target_area: target_area.into(),
            risk_level,
            evidence,
            requires_user_approval,
            created_at: Utc::now(),
        }
    }
}
```

- [ ] **Step 4: Run tests**

Run:

```bash
cargo test -p runtime-core --test messages_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/messages.rs crates/runtime-core/tests/messages_test.rs
git commit -m "feat: add runtime message contracts"
```

## Task 3: SQLite Store and Queue

**Files:**
- Modify: `crates/runtime-core/src/store.rs`
- Test: `crates/runtime-core/tests/store_test.rs`

- [ ] **Step 1: Write failing store tests**

Create `crates/runtime-core/tests/store_test.rs`:

```rust
use runtime_core::messages::Task;
use runtime_core::store::RuntimeStore;

#[tokio::test]
async fn initializes_schema_and_persists_task() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let task = Task::new("research.shortfall", serde_json::json!({"reason": "failed task"}));
    store.insert_task(&task).await.unwrap();

    let loaded = store.get_task(task.id).await.unwrap().unwrap();
    assert_eq!(loaded.kind, "research.shortfall");
    assert_eq!(loaded.status, task.status);
}
```

- [ ] **Step 2: Run failing store tests**

Run:

```bash
cargo test -p runtime-core --test store_test
```

Expected: FAIL because `RuntimeStore` is not implemented.

- [ ] **Step 3: Implement SQLite store**

Replace `crates/runtime-core/src/store.rs`:

```rust
use crate::messages::Task;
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
            .max_connections(5)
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
                status TEXT NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS proposals (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                target_area TEXT NOT NULL,
                risk_level TEXT NOT NULL,
                requires_user_approval INTEGER NOT NULL,
                evidence TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn insert_task(&self, task: &Task) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO tasks (id, kind, status, payload, created_at, updated_at)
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
            SELECT id, kind, status, payload, created_at, updated_at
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

        let task = Task {
            id: Uuid::parse_str(row.get::<String, _>("id").as_str())?,
            kind: row.get("kind"),
            status: serde_json::from_str(row.get::<String, _>("status").as_str())?,
            payload: serde_json::from_str(row.get::<String, _>("payload").as_str())?,
            created_at: chrono::DateTime::parse_from_rfc3339(
                row.get::<String, _>("created_at").as_str(),
            )?
            .with_timezone(&chrono::Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(
                row.get::<String, _>("updated_at").as_str(),
            )?
            .with_timezone(&chrono::Utc),
        };
        Ok(Some(task))
    }
}
```

- [ ] **Step 4: Run store tests**

Run:

```bash
cargo test -p runtime-core --test store_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/store.rs crates/runtime-core/tests/store_test.rs
git commit -m "feat: add sqlite runtime store"
```

## Task 4: Policy Engine

**Files:**
- Modify: `crates/runtime-core/src/policy.rs`
- Test: `crates/runtime-core/tests/policy_test.rs`

- [ ] **Step 1: Write failing policy tests**

Create `crates/runtime-core/tests/policy_test.rs`:

```rust
use runtime_core::messages::RiskLevel;
use runtime_core::policy::{ApprovalDecision, PolicyEngine};

#[test]
fn low_risk_changes_can_auto_apply() {
    let policy = PolicyEngine::default();
    let decision = policy.decide("prompt", RiskLevel::Low);
    assert_eq!(decision, ApprovalDecision::AutoApply);
}

#[test]
fn core_changes_require_user_approval_even_when_marked_low() {
    let policy = PolicyEngine::default();
    let decision = policy.decide("core/runtime", RiskLevel::Low);
    assert_eq!(decision, ApprovalDecision::RequireUserApproval);
}

#[test]
fn high_risk_changes_require_user_approval() {
    let policy = PolicyEngine::default();
    let decision = policy.decide("workers/research_agent", RiskLevel::High);
    assert_eq!(decision, ApprovalDecision::RequireUserApproval);
}
```

- [ ] **Step 2: Run failing policy tests**

Run:

```bash
cargo test -p runtime-core --test policy_test
```

Expected: FAIL because policy types are missing.

- [ ] **Step 3: Implement policy engine**

Replace `crates/runtime-core/src/policy.rs`:

```rust
use crate::messages::RiskLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    AutoApply,
    RequireUserApproval,
}

#[derive(Debug, Default)]
pub struct PolicyEngine;

impl PolicyEngine {
    pub fn decide(&self, target_area: &str, risk_level: RiskLevel) -> ApprovalDecision {
        if matches!(risk_level, RiskLevel::High) {
            return ApprovalDecision::RequireUserApproval;
        }

        let high_risk_area = target_area.starts_with("core")
            || target_area.starts_with("recovery")
            || target_area.contains("policy")
            || target_area.contains("credentials")
            || target_area.contains("permissions");

        if high_risk_area {
            ApprovalDecision::RequireUserApproval
        } else {
            ApprovalDecision::AutoApply
        }
    }
}
```

- [ ] **Step 4: Run policy tests**

Run:

```bash
cargo test -p runtime-core --test policy_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/policy.rs crates/runtime-core/tests/policy_test.rs
git commit -m "feat: add upgrade policy engine"
```

## Task 5: Model Gateway Config

**Files:**
- Modify: `crates/runtime-core/src/model_gateway.rs`
- Create: `configs/models.toml`
- Test: `crates/runtime-core/tests/model_gateway_test.rs`

- [ ] **Step 1: Write failing model config tests**

Create `crates/runtime-core/tests/model_gateway_test.rs`:

```rust
use runtime_core::model_gateway::ModelGatewayConfig;

#[test]
fn parses_deepseek_as_openai_compatible_provider() {
    let config = r#"
        [providers.deepseek]
        kind = "openai_compatible"
        base_url = "https://api.deepseek.com"
        api_key_env = "DEEPSEEK_API_KEY"
        default_model = "deepseek-chat"

        [providers.ollama]
        kind = "ollama"
        base_url = "http://localhost:11434"
        default_model = "llama3.1"
    "#;

    let parsed: ModelGatewayConfig = toml::from_str(config).unwrap();
    assert_eq!(parsed.providers["deepseek"].kind, "openai_compatible");
    assert_eq!(parsed.providers["deepseek"].default_model, "deepseek-chat");
    assert_eq!(parsed.providers["ollama"].kind, "ollama");
}
```

- [ ] **Step 2: Run failing model tests**

Run:

```bash
cargo test -p runtime-core --test model_gateway_test
```

Expected: FAIL because model config types are missing.

- [ ] **Step 3: Implement model gateway config**

Replace `crates/runtime-core/src/model_gateway.rs`:

```rust
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelGatewayConfig {
    pub providers: BTreeMap<String, ModelProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProviderConfig {
    pub kind: String,
    pub base_url: String,
    pub default_model: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
}

impl ModelGatewayConfig {
    pub fn provider_names(&self) -> Vec<&str> {
        self.providers.keys().map(String::as_str).collect()
    }
}
```

Create `configs/models.toml`:

```toml
[providers.openai]
kind = "openai_compatible"
base_url = "https://api.openai.com/v1"
api_key_env = "OPENAI_API_KEY"
default_model = "gpt-4.1"

[providers.deepseek]
kind = "openai_compatible"
base_url = "https://api.deepseek.com"
api_key_env = "DEEPSEEK_API_KEY"
default_model = "deepseek-chat"

[providers.ollama]
kind = "ollama"
base_url = "http://localhost:11434"
default_model = "llama3.1"
```

- [ ] **Step 4: Run model tests**

Run:

```bash
cargo test -p runtime-core --test model_gateway_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/model_gateway.rs crates/runtime-core/tests/model_gateway_test.rs configs/models.toml
git commit -m "feat: add model gateway config"
```

## Task 6: Capability Registry

**Files:**
- Modify: `crates/runtime-core/src/capabilities.rs`
- Create: `capabilities/installed/research-agent.toml`
- Test: `crates/runtime-core/tests/capabilities_test.rs`

- [ ] **Step 1: Write failing manifest tests**

Create `crates/runtime-core/tests/capabilities_test.rs`:

```rust
use runtime_core::capabilities::CapabilityManifest;

#[test]
fn parses_worker_capability_manifest() {
    let manifest = r#"
        [capability]
        id = "agent.research"
        kind = "worker"
        version = "0.1.0"
        risk_level = "low"
        entrypoint = "workers/research_agent/main.py"

        [permissions]
        filesystem = ["proposals/**"]
        network = true
        shell = false
        models = ["deepseek", "ollama"]
    "#;

    let parsed: CapabilityManifest = toml::from_str(manifest).unwrap();
    assert_eq!(parsed.capability.id, "agent.research");
    assert_eq!(parsed.capability.kind, "worker");
    assert!(parsed.permissions.network);
    assert!(!parsed.permissions.shell);
}
```

- [ ] **Step 2: Run failing capability tests**

Run:

```bash
cargo test -p runtime-core --test capabilities_test
```

Expected: FAIL because capability manifest types are missing.

- [ ] **Step 3: Implement manifest parser**

Replace `crates/runtime-core/src/capabilities.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityManifest {
    pub capability: CapabilityDefinition,
    pub permissions: CapabilityPermissions,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityDefinition {
    pub id: String,
    pub kind: String,
    pub version: String,
    pub risk_level: String,
    pub entrypoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityPermissions {
    #[serde(default)]
    pub filesystem: Vec<String>,
    #[serde(default)]
    pub network: bool,
    #[serde(default)]
    pub shell: bool,
    #[serde(default)]
    pub models: Vec<String>,
}
```

Create `capabilities/installed/research-agent.toml`:

```toml
[capability]
id = "agent.research"
kind = "worker"
version = "0.1.0"
risk_level = "low"
entrypoint = "workers/research_agent/main.py"

[permissions]
filesystem = ["proposals/**", "state/**"]
network = true
shell = false
models = ["deepseek", "ollama"]
```

- [ ] **Step 4: Run capability tests**

Run:

```bash
cargo test -p runtime-core --test capabilities_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/capabilities.rs crates/runtime-core/tests/capabilities_test.rs capabilities/installed/research-agent.toml
git commit -m "feat: add capability manifest support"
```

## Task 7: Python Worker Protocol

**Files:**
- Create: `pyproject.toml`
- Create: `workers/common/worker_protocol.py`
- Create: `workers/research_agent/main.py`
- Create: `workers/test_agent/main.py`
- Create: `workers/review_agent/main.py`
- Create: `workers/README.md`
- Test: `tests/python/test_worker_protocol.py`

- [ ] **Step 1: Write failing Python protocol tests**

Create `pyproject.toml`:

```toml
[tool.pytest.ini_options]
testpaths = ["tests/python"]
pythonpath = ["."]
```

Create `tests/python/test_worker_protocol.py`:

```python
from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def test_worker_request_roundtrip():
    request = WorkerRequest(task_id="task-1", kind="research.shortfall", payload={"reason": "failure"})
    encoded = request.to_json_line()
    decoded = WorkerRequest.from_json_line(encoded)
    assert decoded.task_id == "task-1"
    assert decoded.kind == "research.shortfall"
    assert decoded.payload["reason"] == "failure"


def test_worker_response_success_json_line():
    response = WorkerResponse.ok(task_id="task-1", payload={"proposal": "created"})
    encoded = response.to_json_line()
    decoded = WorkerResponse.from_json_line(encoded)
    assert decoded.success is True
    assert decoded.payload["proposal"] == "created"
```

- [ ] **Step 2: Run failing Python tests**

Run:

```bash
python3 -m pytest tests/python/test_worker_protocol.py -q
```

Expected: FAIL because worker protocol module does not exist.

- [ ] **Step 3: Implement worker protocol**

Create `workers/common/worker_protocol.py`:

```python
from __future__ import annotations

from dataclasses import dataclass
import json
from typing import Any


@dataclass(frozen=True)
class WorkerRequest:
    task_id: str
    kind: str
    payload: dict[str, Any]

    @classmethod
    def from_json_line(cls, line: str) -> "WorkerRequest":
        data = json.loads(line)
        return cls(task_id=data["task_id"], kind=data["kind"], payload=data.get("payload", {}))

    def to_json_line(self) -> str:
        return json.dumps(
            {"task_id": self.task_id, "kind": self.kind, "payload": self.payload},
            separators=(",", ":"),
        ) + "\n"


@dataclass(frozen=True)
class WorkerResponse:
    task_id: str
    success: bool
    payload: dict[str, Any]
    error: str | None = None

    @classmethod
    def ok(cls, task_id: str, payload: dict[str, Any]) -> "WorkerResponse":
        return cls(task_id=task_id, success=True, payload=payload)

    @classmethod
    def fail(cls, task_id: str, error: str) -> "WorkerResponse":
        return cls(task_id=task_id, success=False, payload={}, error=error)

    @classmethod
    def from_json_line(cls, line: str) -> "WorkerResponse":
        data = json.loads(line)
        return cls(
            task_id=data["task_id"],
            success=data["success"],
            payload=data.get("payload", {}),
            error=data.get("error"),
        )

    def to_json_line(self) -> str:
        return json.dumps(
            {
                "task_id": self.task_id,
                "success": self.success,
                "payload": self.payload,
                "error": self.error,
            },
            separators=(",", ":"),
        ) + "\n"
```

Create `workers/research_agent/main.py`:

```python
from workers.common.worker_protocol import WorkerRequest, WorkerResponse
import sys


def handle(request: WorkerRequest) -> WorkerResponse:
    reason = request.payload.get("reason", "unspecified shortfall")
    proposal = {
        "title": f"Investigate shortfall: {reason}",
        "target_area": "workers/research_agent",
        "risk_level": "low",
        "evidence": {"reason": reason},
    }
    return WorkerResponse.ok(request.task_id, {"proposal": proposal})


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
```

Create `workers/test_agent/main.py`:

```python
from workers.common.worker_protocol import WorkerRequest, WorkerResponse
import subprocess
import sys


def handle(request: WorkerRequest) -> WorkerResponse:
    command = request.payload.get("command")
    if not isinstance(command, list) or not command:
        return WorkerResponse.fail(request.task_id, "payload.command must be a non-empty list")
    result = subprocess.run(command, text=True, capture_output=True, check=False)
    return WorkerResponse.ok(
        request.task_id,
        {"returncode": result.returncode, "stdout": result.stdout, "stderr": result.stderr},
    )


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
```

Create `workers/review_agent/main.py`:

```python
from workers.common.worker_protocol import WorkerRequest, WorkerResponse
import sys


HIGH_RISK_PREFIXES = ("core/", "crates/runtime-core/src/recovery", "configs/policy")


def handle(request: WorkerRequest) -> WorkerResponse:
    files = request.payload.get("files", [])
    high_risk = any(str(path).startswith(HIGH_RISK_PREFIXES) for path in files)
    return WorkerResponse.ok(
        request.task_id,
        {
            "risk": "high" if high_risk else "low",
            "requires_user_approval": high_risk,
            "findings": [],
        },
    )


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
```

Create `workers/README.md`:

```markdown
# Worker Protocol

Workers read one JSON line from stdin and write one JSON line to stdout.

Request:

```json
{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"failure"}}
```

Response:

```json
{"task_id":"task-1","success":true,"payload":{},"error":null}
```
```

- [ ] **Step 4: Run Python tests**

Run:

```bash
python3 -m pytest tests/python/test_worker_protocol.py -q
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add pyproject.toml workers tests/python
git commit -m "feat: add python worker protocol"
```

## Task 8: Rust Worker Supervisor

**Files:**
- Modify: `crates/runtime-core/src/supervisor.rs`
- Test: `crates/runtime-core/tests/supervisor_test.rs`

- [ ] **Step 1: Write failing supervisor test**

Create `crates/runtime-core/tests/supervisor_test.rs`:

```rust
use runtime_core::supervisor::{WorkerRequest, WorkerSupervisor};

#[tokio::test]
async fn runs_python_research_worker() {
    let supervisor = WorkerSupervisor::new("python3");
    let response = supervisor
        .run_once(
            "workers/research_agent/main.py",
            WorkerRequest {
                task_id: "task-1".to_string(),
                kind: "research.shortfall".to_string(),
                payload: serde_json::json!({"reason": "slow review"}),
            },
        )
        .await
        .unwrap();

    assert!(response.success);
    assert_eq!(response.payload["proposal"]["risk_level"], "low");
}
```

- [ ] **Step 2: Run failing supervisor test**

Run:

```bash
cargo test -p runtime-core --test supervisor_test
```

Expected: FAIL because `WorkerSupervisor` is not implemented.

- [ ] **Step 3: Implement worker supervisor**

Replace `crates/runtime-core/src/supervisor.rs`:

```rust
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerRequest {
    pub task_id: String,
    pub kind: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResponse {
    pub task_id: String,
    pub success: bool,
    pub payload: Value,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WorkerSupervisor {
    python_bin: String,
}

impl WorkerSupervisor {
    pub fn new(python_bin: impl Into<String>) -> Self {
        Self {
            python_bin: python_bin.into(),
        }
    }

    pub async fn run_once(&self, entrypoint: &str, request: WorkerRequest) -> Result<WorkerResponse> {
        let mut child = Command::new(&self.python_bin)
            .arg(entrypoint)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let mut stdin = child.stdin.take().ok_or_else(|| anyhow!("worker stdin unavailable"))?;
        let line = serde_json::to_vec(&request)?;
        stdin.write_all(&line).await?;
        stdin.write_all(b"\n").await?;
        drop(stdin);

        let output = child.wait_with_output().await?;
        if !output.status.success() {
            return Err(anyhow!(
                "worker exited with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let stdout = String::from_utf8(output.stdout)?;
        let first_line = stdout.lines().next().ok_or_else(|| anyhow!("worker returned no output"))?;
        Ok(serde_json::from_str(first_line)?)
    }
}
```

- [ ] **Step 4: Run supervisor test**

Run:

```bash
cargo test -p runtime-core --test supervisor_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/supervisor.rs crates/runtime-core/tests/supervisor_test.rs
git commit -m "feat: supervise python workers"
```

## Task 9: Proposal Storage and Evolution Loop

**Files:**
- Modify: `crates/runtime-core/src/store.rs`
- Modify: `crates/runtime-core/src/evolution.rs`
- Test: `crates/runtime-core/tests/evolution_test.rs`

- [ ] **Step 1: Write failing evolution test**

Create `crates/runtime-core/tests/evolution_test.rs`:

```rust
use runtime_core::evolution::EvolutionManager;
use runtime_core::messages::RiskLevel;
use runtime_core::store::RuntimeStore;
use runtime_core::supervisor::WorkerSupervisor;

#[tokio::test]
async fn creates_proposal_from_shortfall() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let supervisor = WorkerSupervisor::new("python3");
    let manager = EvolutionManager::new(store.clone(), supervisor);
    let proposal = manager
        .create_shortfall_proposal("slow review")
        .await
        .unwrap();

    assert_eq!(proposal.target_area, "workers/research_agent");
    assert_eq!(proposal.risk_level, RiskLevel::Low);

    let loaded = store.get_proposal(proposal.id).await.unwrap().unwrap();
    assert_eq!(loaded.title, proposal.title);
}
```

- [ ] **Step 2: Run failing evolution test**

Run:

```bash
cargo test -p runtime-core --test evolution_test
```

Expected: FAIL because proposal store and evolution manager are missing.

- [ ] **Step 3: Add proposal store methods**

Add to `crates/runtime-core/src/store.rs`:

```rust
use crate::messages::Proposal;

impl RuntimeStore {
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
```

If duplicate imports occur, merge the `use` lines at the top of `store.rs`.

- [ ] **Step 4: Implement evolution manager**

Replace `crates/runtime-core/src/evolution.rs`:

```rust
use crate::messages::{Proposal, RiskLevel};
use crate::store::RuntimeStore;
use crate::supervisor::{WorkerRequest, WorkerSupervisor};
use anyhow::{anyhow, Result};

#[derive(Clone)]
pub struct EvolutionManager {
    store: RuntimeStore,
    supervisor: WorkerSupervisor,
}

impl EvolutionManager {
    pub fn new(store: RuntimeStore, supervisor: WorkerSupervisor) -> Self {
        Self { store, supervisor }
    }

    pub async fn create_shortfall_proposal(&self, reason: &str) -> Result<Proposal> {
        let response = self
            .supervisor
            .run_once(
                "workers/research_agent/main.py",
                WorkerRequest {
                    task_id: "shortfall-proposal".to_string(),
                    kind: "research.shortfall".to_string(),
                    payload: serde_json::json!({ "reason": reason }),
                },
            )
            .await?;

        if !response.success {
            return Err(anyhow!(response.error.unwrap_or_else(|| "worker failed".to_string())));
        }

        let proposal_json = &response.payload["proposal"];
        let risk_level = match proposal_json["risk_level"].as_str().unwrap_or("high") {
            "low" => RiskLevel::Low,
            "medium" => RiskLevel::Medium,
            _ => RiskLevel::High,
        };
        let proposal = Proposal::new(
            proposal_json["title"].as_str().unwrap_or("Untitled proposal"),
            proposal_json["target_area"].as_str().unwrap_or("unknown"),
            risk_level,
            proposal_json["evidence"].clone(),
        );
        self.store.insert_proposal(&proposal).await?;
        Ok(proposal)
    }
}
```

- [ ] **Step 5: Run evolution test**

Run:

```bash
cargo test -p runtime-core --test evolution_test
```

Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/runtime-core/src/store.rs crates/runtime-core/src/evolution.rs crates/runtime-core/tests/evolution_test.rs
git commit -m "feat: create proposals from shortfalls"
```

## Task 10: Experiment Manager

**Files:**
- Modify: `crates/runtime-core/src/experiments.rs`
- Test: `crates/runtime-core/tests/experiments_test.rs`

- [ ] **Step 1: Write failing experiment test**

Create `crates/runtime-core/tests/experiments_test.rs`:

```rust
use runtime_core::experiments::ExperimentManager;

#[test]
fn creates_experiment_directory_with_report_file() {
    let temp = std::env::temp_dir().join(format!("agent-runtime-test-{}", uuid::Uuid::new_v4()));
    let manager = ExperimentManager::new(&temp);
    let experiment = manager.create("proposal-1").unwrap();

    assert!(experiment.path.exists());
    assert!(experiment.path.join("report.json").exists());

    std::fs::remove_dir_all(temp).unwrap();
}
```

- [ ] **Step 2: Run failing experiment test**

Run:

```bash
cargo test -p runtime-core --test experiments_test
```

Expected: FAIL because `ExperimentManager` is missing.

- [ ] **Step 3: Implement experiment manager**

Replace `crates/runtime-core/src/experiments.rs`:

```rust
use anyhow::Result;
use serde_json::json;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Experiment {
    pub id: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ExperimentManager {
    root: PathBuf,
}

impl ExperimentManager {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    pub fn create(&self, proposal_id: &str) -> Result<Experiment> {
        std::fs::create_dir_all(&self.root)?;
        let id = format!("exp-{}", Uuid::new_v4());
        let path = self.root.join(&id);
        std::fs::create_dir_all(&path)?;
        let report = json!({
            "id": id,
            "proposal_id": proposal_id,
            "status": "created"
        });
        std::fs::write(path.join("report.json"), serde_json::to_vec_pretty(&report)?)?;
        Ok(Experiment { id, path })
    }
}
```

- [ ] **Step 4: Run experiment test**

Run:

```bash
cargo test -p runtime-core --test experiments_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/experiments.rs crates/runtime-core/tests/experiments_test.rs
git commit -m "feat: add experiment manager"
```

## Task 11: Recovery Launcher Logic

**Files:**
- Modify: `crates/runtime-core/src/recovery.rs`
- Test: `crates/runtime-core/tests/recovery_test.rs`

- [ ] **Step 1: Write failing recovery tests**

Create `crates/runtime-core/tests/recovery_test.rs`:

```rust
use runtime_core::recovery::{RecoveryDecision, UpgradeHealth, UpgradeManifest};

#[test]
fn healthy_candidate_becomes_active() {
    let manifest = UpgradeManifest::new("0.1.0", "0.2.0", "releases/0.2.0/agent-runtime");
    let decision = manifest.decide_after_health(UpgradeHealth::Healthy);
    assert_eq!(decision, RecoveryDecision::PromoteCandidate);
}

#[test]
fn unhealthy_candidate_rolls_back() {
    let manifest = UpgradeManifest::new("0.1.0", "0.2.0", "releases/0.2.0/agent-runtime");
    let decision = manifest.decide_after_health(UpgradeHealth::Unhealthy);
    assert_eq!(decision, RecoveryDecision::RollbackToPrevious);
}
```

- [ ] **Step 2: Run failing recovery tests**

Run:

```bash
cargo test -p runtime-core --test recovery_test
```

Expected: FAIL because recovery types are missing.

- [ ] **Step 3: Implement recovery decision logic**

Replace `crates/runtime-core/src/recovery.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpgradeManifest {
    pub from_version: String,
    pub to_version: String,
    pub binary_path: String,
    pub rollback_version: String,
    pub requires_user_approval: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeHealth {
    Healthy,
    Unhealthy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryDecision {
    PromoteCandidate,
    RollbackToPrevious,
}

impl UpgradeManifest {
    pub fn new(
        from_version: impl Into<String>,
        to_version: impl Into<String>,
        binary_path: impl Into<String>,
    ) -> Self {
        let from_version = from_version.into();
        Self {
            rollback_version: from_version.clone(),
            from_version,
            to_version: to_version.into(),
            binary_path: binary_path.into(),
            requires_user_approval: true,
        }
    }

    pub fn decide_after_health(&self, health: UpgradeHealth) -> RecoveryDecision {
        match health {
            UpgradeHealth::Healthy => RecoveryDecision::PromoteCandidate,
            UpgradeHealth::Unhealthy => RecoveryDecision::RollbackToPrevious,
        }
    }
}
```

- [ ] **Step 4: Run recovery tests**

Run:

```bash
cargo test -p runtime-core --test recovery_test
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/runtime-core/src/recovery.rs crates/runtime-core/tests/recovery_test.rs
git commit -m "feat: add recovery upgrade decisions"
```

## Task 12: User Context and Proactive Assistance

**Files:**
- Modify: `crates/runtime-core/src/user_context.rs`
- Modify: `crates/runtime-core/src/proactive.rs`
- Test: `crates/runtime-core/tests/proactive_test.rs`

- [ ] **Step 1: Write failing proactive tests**

Create `crates/runtime-core/tests/proactive_test.rs`:

```rust
use runtime_core::proactive::{OutreachChannel, ProactivePolicy, SuggestionScore};
use runtime_core::user_context::{SignalScope, UserSignal};

#[test]
fn default_signals_are_low_risk() {
    let signal = UserSignal::new(SignalScope::RuntimeTaskLog, "task failed twice");
    assert!(signal.enabled_by_default());
}

#[test]
fn sensitive_signals_are_not_enabled_by_default() {
    let signal = UserSignal::new(SignalScope::ScreenUnderstanding, "screen summary");
    assert!(!signal.enabled_by_default());
}

#[test]
fn high_value_low_privacy_suggestion_alerts_immediately() {
    let policy = ProactivePolicy::default();
    let channel = policy.choose_channel(SuggestionScore {
        helpfulness: 0.95,
        urgency: 0.9,
        confidence: 0.9,
        privacy_risk: 0.1,
        interruption_cost: 0.2,
    });
    assert_eq!(channel, OutreachChannel::ImmediateAlert);
}
```

- [ ] **Step 2: Run failing proactive tests**

Run:

```bash
cargo test -p runtime-core --test proactive_test
```

Expected: FAIL because user context and proactive policy types are missing.

- [ ] **Step 3: Implement user context signals**

Replace `crates/runtime-core/src/user_context.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalScope {
    RuntimeTaskLog,
    RuntimeConversation,
    WorkspaceFileChange,
    CliCommandResult,
    AgentOutcome,
    ActiveWindowTitle,
    ScreenUnderstanding,
    BrowserHistory,
    Clipboard,
    Calendar,
    Messages,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSignal {
    pub scope: SignalScope,
    pub summary: String,
}

impl UserSignal {
    pub fn new(scope: SignalScope, summary: impl Into<String>) -> Self {
        Self {
            scope,
            summary: summary.into(),
        }
    }

    pub fn enabled_by_default(&self) -> bool {
        matches!(
            self.scope,
            SignalScope::RuntimeTaskLog
                | SignalScope::RuntimeConversation
                | SignalScope::WorkspaceFileChange
                | SignalScope::CliCommandResult
                | SignalScope::AgentOutcome
        )
    }
}
```

- [ ] **Step 4: Implement proactive policy**

Replace `crates/runtime-core/src/proactive.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SuggestionScore {
    pub helpfulness: f32,
    pub urgency: f32,
    pub confidence: f32,
    pub privacy_risk: f32,
    pub interruption_cost: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutreachChannel {
    Inbox,
    Digest,
    ImmediateAlert,
    RequestPermission,
}

#[derive(Debug, Clone)]
pub struct ProactivePolicy {
    pub immediate_alert_min_score: f32,
    pub high_privacy_risk: f32,
}

impl Default for ProactivePolicy {
    fn default() -> Self {
        Self {
            immediate_alert_min_score: 0.85,
            high_privacy_risk: 0.65,
        }
    }
}

impl ProactivePolicy {
    pub fn choose_channel(&self, score: SuggestionScore) -> OutreachChannel {
        if score.privacy_risk >= self.high_privacy_risk {
            return OutreachChannel::RequestPermission;
        }

        let value = (score.helpfulness + score.urgency + score.confidence) / 3.0
            - (score.interruption_cost * 0.25);

        if value >= self.immediate_alert_min_score {
            OutreachChannel::ImmediateAlert
        } else if value >= 0.5 {
            OutreachChannel::Digest
        } else {
            OutreachChannel::Inbox
        }
    }
}
```

- [ ] **Step 5: Run proactive tests**

Run:

```bash
cargo test -p runtime-core --test proactive_test
```

Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/runtime-core/src/user_context.rs crates/runtime-core/src/proactive.rs crates/runtime-core/tests/proactive_test.rs
git commit -m "feat: add proactive assistance policy"
```

## Task 13: CLI Commands for Proposals and Modes

**Files:**
- Modify: `crates/agentctl/src/main.rs`
- Create: `configs/policy.toml`
- Create: `configs/proactive_assistance.toml`
- Test: manual CLI commands

- [ ] **Step 1: Extend CLI command enum**

Replace `crates/agentctl/src/main.rs`:

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "agentctl")]
#[command(about = "Local self-evolving agent runtime controller")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Status,
    Proposals {
        #[command(subcommand)]
        command: ProposalCommand,
    },
    Mode {
        #[command(subcommand)]
        command: ModeCommand,
    },
}

#[derive(Debug, Subcommand)]
enum ProposalCommand {
    List,
    Show { id: String },
    Approve { id: String },
    Reject { id: String },
}

#[derive(Debug, Subcommand)]
enum ModeCommand {
    Research { mode: String },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    match cli.command {
        Command::Status => {
            println!("{}", runtime_core::runtime_name());
        }
        Command::Proposals { command } => match command {
            ProposalCommand::List => println!("proposal listing will use the runtime store"),
            ProposalCommand::Show { id } => println!("show proposal {id}"),
            ProposalCommand::Approve { id } => println!("approve proposal {id}"),
            ProposalCommand::Reject { id } => println!("reject proposal {id}"),
        },
        Command::Mode { command } => match command {
            ModeCommand::Research { mode } => println!("research mode set request: {mode}"),
        },
    }
    Ok(())
}
```

- [ ] **Step 2: Add config defaults**

Create `configs/policy.toml`:

```toml
[risk]
auto_apply_low_risk = true
require_approval_for_core = true
require_approval_for_recovery = true
require_approval_for_permission_expansion = true
```

Create `configs/proactive_assistance.toml`:

```toml
[proactive_assistance]
default_channel = "inbox"
digest_schedule = "daily"
immediate_alert_min_score = 0.85
quiet_hours = ["23:00-08:00"]

[proactive_assistance.signals]
workspace_activity = true
runtime_task_logs = true
runtime_conversation = true
active_window_title = false
screen_understanding = false
browser_history = false
clipboard = false
calendar = false
messages = false
```

- [ ] **Step 3: Run CLI checks**

Run:

```bash
cargo run -p agentctl -- status
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- mode research task-driven
```

Expected:

```text
self-evolving-agent-runtime
proposal listing will use the runtime store
research mode set request: task-driven
```

- [ ] **Step 4: Commit**

```bash
git add crates/agentctl/src/main.rs configs/policy.toml configs/proactive_assistance.toml
git commit -m "feat: add initial agentctl commands"
```

## Task 14: End-to-End MVP Verification

**Files:**
- Create: `docs/mvp-verification.md`

- [ ] **Step 1: Run full Rust test suite**

Run:

```bash
cargo test
```

Expected: all Rust tests pass.

- [ ] **Step 2: Run full Python test suite**

Run:

```bash
python3 -m pytest -q
```

Expected: all Python tests pass.

- [ ] **Step 3: Run worker manually**

Run:

```bash
printf '{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"manual check"}}\n' | python3 workers/research_agent/main.py
```

Expected output includes:

```json
"success":true
```

and:

```json
"risk_level":"low"
```

- [ ] **Step 4: Run CLI manually**

Run:

```bash
cargo run -p agentctl -- status
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- mode research scheduled
```

Expected:

```text
self-evolving-agent-runtime
proposal listing will use the runtime store
research mode set request: scheduled
```

- [ ] **Step 5: Write verification doc**

Create `docs/mvp-verification.md`:

```markdown
# MVP Verification

This file records the verification commands for the first self-evolving agent runtime MVP.

## Rust

```bash
cargo test
```

Expected: all Rust tests pass.

## Python

```bash
python3 -m pytest -q
```

Expected: all Python tests pass.

## Research Worker

```bash
printf '{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"manual check"}}\n' | python3 workers/research_agent/main.py
```

Expected: JSON response with `success: true` and a low-risk proposal payload.

## CLI

```bash
cargo run -p agentctl -- status
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- mode research scheduled
```

Expected: runtime name, proposal list acknowledgement, and research mode acknowledgement.
```

- [ ] **Step 6: Commit**

```bash
git add docs/mvp-verification.md
git commit -m "docs: add mvp verification checklist"
```

## Plan Self-Review

Spec coverage:

- Long-running local Rust core: covered by Tasks 1, 3, 8, 11, 13.
- Python workers: covered by Tasks 7 and 8.
- SQLite event/state/proposal storage: covered by Tasks 3 and 9.
- Model gateway with DeepSeek/Ollama/OpenAI-compatible: covered by Task 5.
- Capability extensibility: covered by Task 6.
- Policy gates: covered by Task 4.
- Evolution loop: covered by Tasks 7, 8, 9, 10, and 14.
- Recovery restart path: covered by Task 11.
- User context and proactive assistance: covered by Task 12.
- CLI interaction: covered by Task 13.
- Verification: covered by Task 14.

Intentional MVP gaps:

- Real web research is represented by worker protocol and synthetic shortfall proposal generation. A future proposal will add web search.
- Real core binary restart is represented by deterministic Recovery Launcher decision logic. The next slice can build the foreground launcher binary.
- Real autonomous code patch application is not enabled until the policy, experiment, review, and rollback path is reliable.

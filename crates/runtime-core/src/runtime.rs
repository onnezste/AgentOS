use crate::autonomous::AutonomousEvolution;
use crate::config::RuntimeConfig;
use crate::evolution::EvolutionManager;
use crate::experiments::ExperimentManager;
use crate::messages::{ProposalStatus, Task, TaskStatus};
use crate::patch_generator::{read_gap_from_evidence, read_web_support, PatchGenerator};
use crate::policy::{ApprovalDecision, PolicyEngine};
use crate::proactive::ProactivePolicy;
use crate::proactive_engine::ProactiveEngine;
use crate::rollback::{apply_patches_from_experiment, rollback_proposal};
use crate::store::RuntimeStore;
use crate::supervisor::WorkerSupervisor;
use crate::tool_gateway::ToolGateway;
use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tokio::time::{sleep, Duration};
use tracing::{info, warn};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessOutcome {
    Idle,
    Processed {
        task_id: Uuid,
        kind: String,
        status: TaskStatus,
    },
}

pub struct Runtime {
    config: RuntimeConfig,
    store: RuntimeStore,
    evolution: EvolutionManager,
    experiments: ExperimentManager,
    policy: PolicyEngine,
    tool_gateway: ToolGateway,
    autonomous: AutonomousEvolution,
    proactive: ProactiveEngine,
}

impl Runtime {
    pub async fn bootstrap(config: RuntimeConfig) -> Result<Self> {
        let store = RuntimeStore::connect(&config.database_url).await?;
        store.initialize().await?;

        let supervisor = WorkerSupervisor::new(config.python_bin.clone());
        let evolution = EvolutionManager::new(store.clone(), supervisor.clone());
        let experiments = ExperimentManager::new(&config.experiments_dir);
        let policy = PolicyEngine::new(config.policy.clone());
        let tool_gateway = ToolGateway::new(config.shell_allowlist.clone());
        let proactive = ProactiveEngine::new(
            &config.data_dir,
            ProactivePolicy::from_config(&config.proactive),
        );
        let autonomous = AutonomousEvolution::new(
            config.autonomous.clone(),
            &config.models,
            Some(ProactiveEngine::new(
                &config.data_dir,
                ProactivePolicy::from_config(&config.proactive),
            )),
        );

        Ok(Self {
            config,
            store,
            evolution,
            experiments,
            policy,
            tool_gateway,
            autonomous,
            proactive,
        })
    }

    pub fn store(&self) -> &RuntimeStore {
        &self.store
    }

    pub fn config(&self) -> &RuntimeConfig {
        &self.config
    }

    pub async fn enqueue(&self, task: Task) -> Result<Uuid> {
        let id = task.id;
        self.store.enqueue_task(&task).await?;
        Ok(id)
    }

    pub async fn maybe_schedule_autonomous_cycle(&self) -> Result<()> {
        if !self.config.autonomous.enabled {
            return Ok(());
        }

        if self.autonomous.should_schedule_cycle(&self.store).await? {
            let task = Task::new("autonomous.cycle", json!({ "trigger": "scheduler" }));
            self.store.enqueue_task(&task).await?;
            info!("scheduled autonomous.cycle task");
        }

        Ok(())
    }

    pub async fn bootstrap_autonomous_on_start(&self) -> Result<()> {
        if self.config.autonomous.enabled && self.config.autonomous.audit_on_start {
            if !self.store.has_queued_task_kind("autonomous.cycle").await? {
                let task = Task::new("autonomous.cycle", json!({ "trigger": "startup" }));
                self.store.enqueue_task(&task).await?;
                info!("queued autonomous.cycle on startup");
            }
        }
        Ok(())
    }

    pub async fn process_once(&self) -> Result<ProcessOutcome> {
        let Some(task) = self.store.claim_next_task().await? else {
            self.maybe_schedule_autonomous_cycle().await?;
            return Ok(ProcessOutcome::Idle);
        };

        let result = self.handle_task(&task).await;
        let (status, payload) = match &result {
            Ok(value) => (TaskStatus::Succeeded, Some(value.clone())),
            Err(error) => {
                warn!(task_id = %task.id, kind = %task.kind, error = %error, "task failed");
                let _ = self.proactive.on_task_failed(&task, &error.to_string());
                (
                    TaskStatus::Failed,
                    Some(json!({ "error": error.to_string() })),
                )
            }
        };

        self.store
            .complete_task(task.id, status, payload)
            .await?;

        Ok(ProcessOutcome::Processed {
            task_id: task.id,
            kind: task.kind,
            status,
        })
    }

    pub async fn run_foreground(&self) -> Result<()> {
        info!(
            poll_interval_secs = self.config.poll_interval_secs,
            autonomous = self.config.autonomous.enabled,
            "runtime loop started"
        );

        self.bootstrap_autonomous_on_start().await?;

        loop {
            match self.process_once().await? {
                ProcessOutcome::Idle => {
                    sleep(Duration::from_secs(self.config.poll_interval_secs)).await;
                }
                ProcessOutcome::Processed {
                    task_id,
                    kind,
                    status,
                } => {
                    info!(%task_id, %kind, ?status, "processed task");
                }
            }
        }
    }

    async fn handle_task(&self, task: &Task) -> Result<Value> {
        match task.kind.as_str() {
            "autonomous.cycle" => self.handle_autonomous_cycle(task).await,
            "research.shortfall" => self.handle_research_shortfall(task).await,
            "experiment.create" => self.handle_experiment_create(task).await,
            "experiment.patch" => self.handle_experiment_patch(task).await,
            "experiment.test" => self.handle_experiment_test(task).await,
            "experiment.review" => self.handle_experiment_review(task).await,
            "proposal.apply" => self.handle_proposal_apply(task).await,
            "proposal.verify" => self.handle_proposal_verify(task).await,
            other => Err(anyhow!("unsupported task kind: {other}")),
        }
    }

    async fn handle_autonomous_cycle(&self, task: &Task) -> Result<Value> {
        info!(trigger = ?task.payload.get("trigger"), "running autonomous self-audit cycle");
        self.autonomous
            .run_cycle(&self.config.root, &self.store)
            .await
    }

    async fn handle_research_shortfall(&self, task: &Task) -> Result<Value> {
        let proposal = self.evolution.create_shortfall_proposal(task).await?;
        self.enqueue_follow_up_tasks(proposal.id).await?;

        Ok(json!({
            "proposal_id": proposal.id,
            "title": proposal.title,
            "status": proposal.status,
            "autonomous": task.payload.get("autonomous").unwrap_or(&Value::Bool(false)),
        }))
    }

    async fn handle_experiment_create(&self, task: &Task) -> Result<Value> {
        let proposal_id = required_uuid(&task.payload, "proposal_id")?;
        let experiment = self
            .experiments
            .create(&proposal_id.to_string())
            .with_context(|| "create experiment directory")?;

        self.store
            .merge_proposal_evidence(
                proposal_id,
                json!({
                    "experiment_id": experiment.id,
                    "experiment_path": experiment.path,
                }),
            )
            .await?;

        let patch_task = Task::new(
            "experiment.patch",
            json!({
                "proposal_id": proposal_id,
                "experiment_id": experiment.id,
            }),
        );
        self.store.enqueue_task(&patch_task).await?;

        Ok(json!({
            "experiment_id": experiment.id,
            "experiment_path": experiment.path,
        }))
    }

    async fn handle_experiment_patch(&self, task: &Task) -> Result<Value> {
        let proposal_id = required_uuid(&task.payload, "proposal_id")?;
        let experiment_id = required_string(&task.payload, "experiment_id")?;
        let experiment_path = self.config.experiments_dir.join(&experiment_id);

        let proposal = self
            .store
            .get_proposal(proposal_id)
            .await?
            .ok_or_else(|| anyhow!("proposal not found"))?;

        let gap = read_gap_from_evidence(&proposal.evidence, &proposal.target_area);
        let web_support = read_web_support(&proposal.evidence);

        let patch_result = if self.autonomous.use_model_for_patches() {
            let gateway = self
                .autonomous
                .model_gateway()
                .ok_or_else(|| anyhow!("model gateway unavailable"))?
                .clone();
            let provider = self
                .autonomous
                .model_provider()
                .ok_or_else(|| anyhow!("model provider unavailable"))?
                .to_string();
            let generator = PatchGenerator::new(gateway, provider);
            let result = generator
                .generate(
                    &self.config.root,
                    &experiment_path,
                    &gap,
                    &proposal.title,
                    &proposal.evidence,
                    &web_support,
                )
                .await?;
            json!({
                "created_files": result.created_files,
                "summary": result.summary,
                "generator": "llm",
            })
        } else {
            let response = self
                .evolution
                .supervisor()
                .run_once(
                    "workers/coding_agent/main.py",
                    crate::supervisor::WorkerRequest {
                        task_id: task.id.to_string(),
                        kind: "experiment.patch".to_string(),
                        payload: json!({
                            "proposal_id": proposal_id,
                            "experiment_path": experiment_path,
                            "title": proposal.title,
                            "target_area": proposal.target_area,
                            "evidence": proposal.evidence,
                        }),
                    },
                )
                .await?;

            if !response.success {
                return Err(anyhow!(
                    "coding agent failed: {}",
                    response.error.unwrap_or_else(|| "unknown".into())
                ));
            }
            response.payload
        };

        self.experiments.update_report(
            &crate::experiments::Experiment {
                id: experiment_id.clone(),
                path: experiment_path.clone(),
            },
            json!({
                "status": "patched",
                "patch_result": patch_result,
            }),
        )?;

        let test_task = Task::new(
            "experiment.test",
            json!({
                "proposal_id": proposal_id,
                "experiment_id": experiment_id,
            }),
        );
        self.store.enqueue_task(&test_task).await?;

        Ok(patch_result)
    }

    async fn handle_experiment_test(&self, task: &Task) -> Result<Value> {
        let proposal_id = required_uuid(&task.payload, "proposal_id")?;
        let experiment_id = required_string(&task.payload, "experiment_id")?;
        let experiment_path = self.config.experiments_dir.join(&experiment_id);
        if !experiment_path.exists() {
            return Err(anyhow!(
                "experiment path not found: {}",
                experiment_path.display()
            ));
        }

        let commands = default_test_commands(&self.config.root);
        for command in &commands {
            self.tool_gateway.check_shell(command)?;
        }

        let mut results = Vec::new();
        for command in commands {
            let response = self
                .evolution
                .supervisor()
                .run_once(
                    "workers/test_agent/main.py",
                    crate::supervisor::WorkerRequest {
                        task_id: task.id.to_string(),
                        kind: "experiment.test".to_string(),
                        payload: json!({ "command": command }),
                    },
                )
                .await?;

            if !response.success {
                return Err(anyhow!(
                    "test worker failed: {}",
                    response.error.unwrap_or_else(|| "unknown".into())
                ));
            }

            let returncode = response.payload.get("returncode").and_then(Value::as_i64);
            results.push(response.payload);
            if returncode != Some(0) {
                self.store
                    .update_proposal_status(proposal_id, ProposalStatus::Failed)
                    .await?;
                return Err(anyhow!("test command failed: {:?}", command));
            }
        }

        let experiment = crate::experiments::Experiment {
            id: experiment_id.clone(),
            path: experiment_path,
        };
        self.experiments.update_report(
            &experiment,
            json!({
                "status": "tested",
                "test_results": results,
            }),
        )?;

        let review_task = Task::new(
            "experiment.review",
            json!({
                "proposal_id": proposal_id,
                "experiment_id": experiment_id,
                "files": collect_review_files(proposal_id, &self.store).await?,
            }),
        );
        self.store.enqueue_task(&review_task).await?;

        Ok(json!({ "test_results": results }))
    }

    async fn handle_experiment_review(&self, task: &Task) -> Result<Value> {
        let proposal_id = required_uuid(&task.payload, "proposal_id")?;
        let files = task
            .payload
            .get("files")
            .cloned()
            .unwrap_or_else(|| json!([]));

        let response = self
            .evolution
            .supervisor()
            .run_once(
                "workers/review_agent/main.py",
                crate::supervisor::WorkerRequest {
                    task_id: task.id.to_string(),
                    kind: "experiment.review".to_string(),
                    payload: json!({ "files": files }),
                },
            )
            .await?;

        if !response.success {
            return Err(anyhow!(
                "review worker failed: {}",
                response.error.unwrap_or_else(|| "unknown".into())
            ));
        }

        self.store
            .merge_proposal_evidence(proposal_id, json!({ "review": response.payload }))
            .await?;

        let proposal = self
            .store
            .get_proposal(proposal_id)
            .await?
            .ok_or_else(|| anyhow!("proposal not found"))?;

        let decision = self
            .policy
            .decide(proposal.target_area.as_str(), proposal.risk_level);
        if decision == ApprovalDecision::AutoApply && !proposal.requires_user_approval {
            self.store
                .update_proposal_status(proposal_id, ProposalStatus::Approved)
                .await?;

            let apply_task = Task::new("proposal.apply", json!({ "proposal_id": proposal_id }));
            self.store.enqueue_task(&apply_task).await?;
        }

        Ok(response.payload)
    }

    async fn handle_proposal_apply(&self, task: &Task) -> Result<Value> {
        let proposal_id = required_uuid(&task.payload, "proposal_id")?;
        let proposal = self
            .store
            .get_proposal(proposal_id)
            .await?
            .ok_or_else(|| anyhow!("proposal not found"))?;

        if proposal.status != ProposalStatus::Approved {
            return Err(anyhow!("proposal must be approved before apply"));
        }

        let decision = self
            .policy
            .decide(proposal.target_area.as_str(), proposal.risk_level);
        if decision == ApprovalDecision::RequireUserApproval {
            return Err(anyhow!("proposal requires user approval"));
        }

        let (applied_files, backup) = apply_patches_from_experiment(&self.config.root, &proposal)?;

        self.store
            .merge_proposal_evidence(
                proposal_id,
                json!({
                    "backup_dir": backup.backup_dir,
                    "applied_files": applied_files,
                }),
            )
            .await?;

        self.store
            .update_proposal_status(proposal_id, ProposalStatus::Verifying)
            .await?;

        let verify_task = Task::new("proposal.verify", json!({ "proposal_id": proposal_id }));
        self.store.enqueue_task(&verify_task).await?;

        Ok(json!({
            "proposal_id": proposal_id,
            "applied_files": applied_files,
            "status": "verifying",
        }))
    }

    async fn handle_proposal_verify(&self, task: &Task) -> Result<Value> {
        let proposal_id = required_uuid(&task.payload, "proposal_id")?;
        let proposal = self
            .store
            .get_proposal(proposal_id)
            .await?
            .ok_or_else(|| anyhow!("proposal not found"))?;

        if proposal.status != ProposalStatus::Verifying {
            return Err(anyhow!("proposal is not awaiting verification"));
        }

        let applied_files = proposal
            .evidence
            .get("applied_files")
            .and_then(|value| value.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let commands = default_test_commands(&self.config.root);
        for command in &commands {
            self.tool_gateway.check_shell(command)?;
        }

        for command in &commands {
            let response = self
                .evolution
                .supervisor()
                .run_once(
                    "workers/test_agent/main.py",
                    crate::supervisor::WorkerRequest {
                        task_id: task.id.to_string(),
                        kind: "proposal.verify".to_string(),
                        payload: json!({ "command": command }),
                    },
                )
                .await?;

            if !response.success {
                return self
                    .rollback_after_verify_failure(proposal_id, &applied_files, "test worker failed")
                    .await;
            }

            if response.payload.get("returncode").and_then(Value::as_i64) != Some(0) {
                return self
                    .rollback_after_verify_failure(
                        proposal_id,
                        &applied_files,
                        &format!("verification command failed: {command:?}"),
                    )
                    .await;
            }
        }

        self.store
            .update_proposal_status(proposal_id, ProposalStatus::Applied)
            .await?;

        let applied_dir = self.config.data_dir.join("applied");
        std::fs::create_dir_all(&applied_dir)?;
        std::fs::write(
            applied_dir.join(format!("{proposal_id}.json")),
            serde_json::to_vec_pretty(&json!({
                "proposal_id": proposal_id,
                "title": proposal.title,
                "target_area": proposal.target_area,
                "applied_at": Utc::now(),
                "applied_files": applied_files,
                "verified": true,
            }))?,
        )?;

        Ok(json!({
            "proposal_id": proposal_id,
            "verified": true,
            "applied_files": applied_files,
        }))
    }

    async fn rollback_after_verify_failure(
        &self,
        proposal_id: Uuid,
        applied_files: &[String],
        reason: &str,
    ) -> Result<Value> {
        if self.config.autonomous.auto_rollback_on_verify_fail {
            let restored = rollback_proposal(
                &self.config.root,
                &proposal_id.to_string(),
                applied_files,
            )?;
            self.store
                .update_proposal_status(proposal_id, ProposalStatus::Failed)
                .await?;
            let _ = self
                .proactive
                .on_proposal_rolled_back(proposal_id, reason);
            return Err(anyhow!(
                "verification failed, rolled back {} files: {reason}",
                restored.len()
            ));
        }

        self.store
            .update_proposal_status(proposal_id, ProposalStatus::Failed)
            .await?;
        Err(anyhow!("verification failed: {reason}"))
    }

    async fn enqueue_follow_up_tasks(&self, proposal_id: Uuid) -> Result<()> {
        let task = Task::new("experiment.create", json!({ "proposal_id": proposal_id }));
        self.store.enqueue_task(&task).await?;
        Ok(())
    }
}

async fn collect_review_files(proposal_id: Uuid, store: &RuntimeStore) -> Result<Value> {
    let proposal = store
        .get_proposal(proposal_id)
        .await?
        .ok_or_else(|| anyhow!("proposal not found"))?;
    let mut files = vec![proposal.target_area.clone()];

    if let Some(path) = proposal.evidence.get("experiment_path").and_then(Value::as_str) {
        let patches = PathBuf::from(path).join("patches");
        if patches.exists() {
            for entry in std::fs::read_dir(patches)? {
                let entry = entry?;
                if entry.file_type()?.is_file() {
                    files.push(entry.path().display().to_string());
                }
            }
        }
    }

    Ok(json!(files))
}

fn required_uuid(payload: &Value, field: &str) -> Result<Uuid> {
    payload
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("payload.{field} must be a string"))
        .and_then(|value| Uuid::parse_str(value).map_err(|error| anyhow!("invalid uuid: {error}")))
}

fn required_string(payload: &Value, field: &str) -> Result<String> {
    payload
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| anyhow!("payload.{field} must be a string"))
}

fn default_test_commands(root: &Path) -> Vec<Vec<String>> {
    vec![
        vec!["cargo".into(), "test".into(), "-q".into()],
        vec!["python3".into(), "-m".into(), "pytest".into(), "-q".into()],
    ]
    .into_iter()
    .map(|mut command| {
        if command[0] == "cargo" {
            command.push("--manifest-path".into());
            command.push(root.join("Cargo.toml").display().to_string());
        }
        command
    })
    .collect()
}

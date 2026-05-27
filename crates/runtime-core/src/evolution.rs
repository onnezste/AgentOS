use crate::messages::{Proposal, RiskLevel, Task};
use crate::store::RuntimeStore;
use crate::supervisor::{WorkerRequest, WorkerSupervisor};
use anyhow::{anyhow, Result};
use serde_json::Value;

#[derive(Clone)]
pub struct EvolutionManager {
    store: RuntimeStore,
    supervisor: WorkerSupervisor,
}

impl EvolutionManager {
    pub fn new(store: RuntimeStore, supervisor: WorkerSupervisor) -> Self {
        Self { store, supervisor }
    }

    pub fn supervisor(&self) -> &WorkerSupervisor {
        &self.supervisor
    }

    pub async fn create_shortfall_proposal(&self, task: &Task) -> Result<Proposal> {
        let response = self
            .supervisor
            .run_once(
                "workers/research_agent/main.py",
                WorkerRequest {
                    task_id: task.id.to_string(),
                    kind: "research.shortfall".to_string(),
                    payload: task.payload.clone(),
                },
            )
            .await?;

        if !response.success {
            return Err(anyhow!(response
                .error
                .unwrap_or_else(|| "research worker failed".to_string())));
        }

        let proposal_json = &response.payload["proposal"];
        let risk_level = match proposal_json["risk_level"].as_str().unwrap_or("high") {
            "low" => RiskLevel::Low,
            "medium" => RiskLevel::Medium,
            _ => RiskLevel::High,
        };

        let target_area = task
            .payload
            .get("target_area")
            .and_then(Value::as_str)
            .or_else(|| proposal_json["target_area"].as_str())
            .unwrap_or("unknown");

        let mut evidence = proposal_json["evidence"].clone();
        if let Some(obj) = evidence.as_object_mut() {
            if task.payload.get("autonomous").and_then(Value::as_bool) == Some(true) {
                obj.insert("autonomous".into(), Value::Bool(true));
            }
            if let Some(gap_id) = task.payload.get("gap_id") {
                obj.insert("gap_id".into(), gap_id.clone());
            }
            if let Some(web_support) = task.payload.get("web_support") {
                obj.insert("web_support".into(), web_support.clone());
            }
            if let Some(audit) = task.payload.get("audit") {
                obj.insert("audit".into(), audit.clone());
            }
            obj.insert("target_area".into(), Value::String(target_area.to_string()));
        }

        let proposal = Proposal::new(
            proposal_json["title"]
                .as_str()
                .unwrap_or("Untitled proposal"),
            target_area,
            risk_level,
            evidence,
        );
        self.store.insert_proposal(&proposal).await?;
        Ok(proposal)
    }
}

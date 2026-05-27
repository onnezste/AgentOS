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
            return Err(anyhow!(
                response
                    .error
                    .unwrap_or_else(|| "research worker failed".to_string())
            ));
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

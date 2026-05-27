use runtime_core::evolution::EvolutionManager;
use runtime_core::messages::{RiskLevel, Task};
use runtime_core::store::RuntimeStore;
use runtime_core::supervisor::WorkerSupervisor;
use serde_json::json;

#[tokio::test]
async fn creates_proposal_from_shortfall() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let supervisor = WorkerSupervisor::new("python3");
    let manager = EvolutionManager::new(store.clone(), supervisor);
    let task = Task::new("research.shortfall", json!({ "reason": "slow review" }));
    let proposal = manager.create_shortfall_proposal(&task).await.unwrap();

    assert_eq!(proposal.target_area, "workers/research_agent");
    assert_eq!(proposal.risk_level, RiskLevel::Low);

    let loaded = store.get_proposal(proposal.id).await.unwrap().unwrap();
    assert_eq!(loaded.title, proposal.title);
}

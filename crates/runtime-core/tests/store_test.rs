use runtime_core::messages::{ProposalStatus, Task, TaskStatus};
use runtime_core::store::RuntimeStore;
use serde_json::json;

#[tokio::test]
async fn initializes_schema_and_persists_task() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let task = Task::new("research.shortfall", json!({ "reason": "failed task" }));
    store.insert_task(&task).await.unwrap();

    let loaded = store.get_task(task.id).await.unwrap().unwrap();
    assert_eq!(loaded.kind, "research.shortfall");
    assert_eq!(loaded.status, task.status);
}

#[tokio::test]
async fn claims_and_completes_tasks_in_order() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let first = Task::new("research.shortfall", json!({ "reason": "first" }));
    let second = Task::new("research.shortfall", json!({ "reason": "second" }));
    store.enqueue_task(&first).await.unwrap();
    store.enqueue_task(&second).await.unwrap();

    let claimed = store.claim_next_task().await.unwrap().unwrap();
    assert_eq!(claimed.id, first.id);
    assert_eq!(claimed.status, TaskStatus::Running);

    store
        .complete_task(claimed.id, TaskStatus::Succeeded, None)
        .await
        .unwrap();

    let next = store.claim_next_task().await.unwrap().unwrap();
    assert_eq!(next.id, second.id);
}

#[tokio::test]
async fn updates_proposal_status() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let proposal = runtime_core::messages::Proposal::new(
        "Test",
        "workers/research_agent",
        runtime_core::messages::RiskLevel::Low,
        json!({ "reason": "test" }),
    );
    store.insert_proposal(&proposal).await.unwrap();

    store
        .update_proposal_status(proposal.id, ProposalStatus::Approved)
        .await
        .unwrap();

    let loaded = store.get_proposal(proposal.id).await.unwrap().unwrap();
    assert_eq!(loaded.status, ProposalStatus::Approved);
}

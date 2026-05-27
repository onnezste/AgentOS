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

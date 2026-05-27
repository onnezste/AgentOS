use runtime_core::config::RuntimeConfig;
use runtime_core::messages::Task;
use runtime_core::runtime::{ProcessOutcome, Runtime};
use serde_json::json;
use std::path::PathBuf;

fn temp_data_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agent-runtime-{name}-{}", uuid::Uuid::new_v4()))
}

#[tokio::test]
async fn processes_shortfall_task_end_to_end() {
    let root = runtime_core::find_project_root();
    let data_dir = temp_data_dir("runtime");
    let config = RuntimeConfig::load(&root)
        .unwrap()
        .with_data_dir(data_dir.clone());
    let runtime = Runtime::bootstrap(config).await.unwrap();
    let task = Task::new(
        "research.shortfall",
        json!({ "reason": "integration test" }),
    );
    runtime.enqueue(task).await.unwrap();

    let mut processed = 0;
    for _ in 0..12 {
        match runtime.process_once().await.unwrap() {
            ProcessOutcome::Idle => break,
            ProcessOutcome::Processed { .. } => processed += 1,
        }
    }

    assert!(processed >= 1);

    let proposals = runtime.store().list_proposals(10).await.unwrap();
    assert!(!proposals.is_empty());

    let _ = std::fs::remove_dir_all(data_dir);
}

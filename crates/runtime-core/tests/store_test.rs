use runtime_core::messages::Task;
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

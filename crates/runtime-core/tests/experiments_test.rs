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

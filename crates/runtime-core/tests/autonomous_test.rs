use runtime_core::autonomous::AutonomousEvolution;
use runtime_core::config::AutonomousConfig;
use runtime_core::store::RuntimeStore;

#[tokio::test]
async fn schedules_cycle_when_never_run() {
    let store = RuntimeStore::connect("sqlite::memory:").await.unwrap();
    store.initialize().await.unwrap();

    let autonomous = AutonomousEvolution::new(
        AutonomousConfig {
            enabled: true,
            audit_on_start: true,
            audit_interval_secs: 3600,
            web_search_enabled: false,
            search_queries: vec![],
            max_gaps_per_cycle: 1,
            use_model_for_analysis: false,
            use_model_for_patches: false,
            github_search_enabled: false,
            auto_rollback_on_verify_fail: true,
            model_provider: None,
        },
        &Default::default(),
        None,
    );

    assert!(autonomous.should_schedule_cycle(&store).await.unwrap());
}

use runtime_core::config::RuntimeConfig;

#[test]
fn loads_runtime_config_from_project_root() {
    let root = runtime_core::find_project_root();
    let config = RuntimeConfig::load(&root).unwrap();
    assert_eq!(config.python_bin, "python3");
    assert!(config.database_url.contains("state/runtime.db"));
}

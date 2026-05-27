use runtime_core::capabilities::CapabilityManifest;

#[test]
fn parses_worker_capability_manifest() {
    let manifest = r#"
        [capability]
        id = "agent.research"
        kind = "worker"
        version = "0.1.0"
        risk_level = "low"
        entrypoint = "workers/research_agent/main.py"

        [permissions]
        filesystem = ["proposals/**"]
        network = true
        shell = false
        models = ["deepseek", "ollama"]
    "#;

    let parsed: CapabilityManifest = toml::from_str(manifest).unwrap();
    assert_eq!(parsed.capability.id, "agent.research");
    assert_eq!(parsed.capability.kind, "worker");
    assert!(parsed.permissions.network);
    assert!(!parsed.permissions.shell);
}

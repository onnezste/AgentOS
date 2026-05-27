use runtime_core::capability_registry::CapabilityRegistry;
use runtime_core::tool_gateway::{ToolGateway, ToolPermission};

#[test]
fn loads_capability_manifests_from_dir() {
    let root = runtime_core::find_project_root();
    let registry = CapabilityRegistry::load_from_dir(root.join("capabilities/installed")).unwrap();
    assert!(registry.get("agent.research").is_some());
}

#[test]
fn shell_allowlist_blocks_unknown_commands() {
    let gateway = ToolGateway::new(vec!["cargo".into(), "python3".into()]);
    assert!(gateway
        .check_shell(&["cargo".into(), "test".into()])
        .is_ok());
    assert!(gateway
        .check_shell(&["rm".into(), "-rf".into(), "/".into()])
        .is_err());
    assert!(gateway
        .check_permission(ToolPermission::ComputerUse, "click")
        .is_err());
}

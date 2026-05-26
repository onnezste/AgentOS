use runtime_core::runtime_name;

#[test]
fn exposes_runtime_name() {
    assert_eq!(runtime_name(), "self-evolving-agent-runtime");
}

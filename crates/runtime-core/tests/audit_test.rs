use runtime_core::audit::SelfAuditor;

#[test]
fn self_audit_finds_known_gaps() {
    let root = runtime_core::find_project_root();
    let report = SelfAuditor::new(&root).audit().unwrap();
    assert!(report.modules_scanned > 0);
    assert!(!report.gaps.is_empty());
}

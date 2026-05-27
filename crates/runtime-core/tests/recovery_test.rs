use runtime_core::recovery::{RecoveryDecision, UpgradeHealth, UpgradeManifest};

#[test]
fn healthy_candidate_becomes_active() {
    let manifest = UpgradeManifest::new("0.1.0", "0.2.0", "releases/0.2.0/agent-runtime");
    let decision = manifest.decide_after_health(UpgradeHealth::Healthy);
    assert_eq!(decision, RecoveryDecision::PromoteCandidate);
}

#[test]
fn unhealthy_candidate_rolls_back() {
    let manifest = UpgradeManifest::new("0.1.0", "0.2.0", "releases/0.2.0/agent-runtime");
    let decision = manifest.decide_after_health(UpgradeHealth::Unhealthy);
    assert_eq!(decision, RecoveryDecision::RollbackToPrevious);
}

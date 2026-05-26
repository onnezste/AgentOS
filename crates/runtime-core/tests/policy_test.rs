use runtime_core::messages::RiskLevel;
use runtime_core::policy::{ApprovalDecision, PolicyEngine};

#[test]
fn low_risk_prompt_change_auto_applies() {
    let engine = PolicyEngine::default();

    let decision = engine.decide("prompt", RiskLevel::Low);

    assert_eq!(decision, ApprovalDecision::AutoApply);
}

#[test]
fn low_risk_core_runtime_change_requires_user_approval() {
    let engine = PolicyEngine::default();

    let decision = engine.decide("core/runtime", RiskLevel::Low);

    assert_eq!(decision, ApprovalDecision::RequireUserApproval);
}

#[test]
fn high_risk_research_worker_change_requires_user_approval() {
    let engine = PolicyEngine::default();

    let decision = engine.decide("workers/research_agent", RiskLevel::High);

    assert_eq!(decision, ApprovalDecision::RequireUserApproval);
}

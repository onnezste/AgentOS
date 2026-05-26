use runtime_core::messages::{Proposal, RiskLevel, Task};
use serde_json::json;

#[test]
fn task_new_serializes_kind_and_queued_status() {
    let task = Task::new("research.shortfall", json!({ "reason": "test" }));
    let value = serde_json::to_value(task).expect("task should serialize");

    assert_eq!(value["kind"], "research.shortfall");
    assert_eq!(value["status"], "queued");
}

#[test]
fn high_risk_proposal_requires_user_approval() {
    let proposal = Proposal::new(
        "Tighten shell policy",
        "tool_gateway",
        RiskLevel::High,
        json!({ "reason": "dangerous command expansion" }),
    );

    assert!(proposal.requires_user_approval);
}

#[test]
fn low_risk_proposal_does_not_require_user_approval() {
    let proposal = Proposal::new(
        "Adjust prompt wording",
        "research_agent",
        RiskLevel::Low,
        json!({ "reason": "copy-only change" }),
    );

    assert!(!proposal.requires_user_approval);
}

#[test]
fn low_risk_core_runtime_proposal_requires_user_approval() {
    let proposal = Proposal::new(
        "Tune runtime loop",
        "core/runtime",
        RiskLevel::Low,
        json!({ "reason": "runtime behavior change" }),
    );

    assert!(proposal.requires_user_approval);
}
